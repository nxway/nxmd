// Disposable Windows-only probe. The host HWND pumps throughout modal work.
#include <windows.h>
#include <shobjidl.h>
#include <wrl/client.h>
#include <psapi.h>
#include <algorithm>
#include <atomic>
#include <cstdio>
#include <cwctype>
#include <filesystem>
#include <set>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>
using Microsoft::WRL::ComPtr;
using std::wstring;
static HWND owner;
static std::atomic<bool> done;
static int errors;
using Query = LONG(NTAPI*)(HANDLE, ULONG, void*, ULONG, ULONG*);
using Set = LONG(NTAPI*)(HANDLE, ULONG, void*, ULONG);
static auto query = reinterpret_cast<Query>(GetProcAddress(GetModuleHandleW(L"ntdll"),"NtQueryInformationProcess"));
struct Entry { HANDLE value; ULONG_PTR refs, pointers; ULONG access,type,attrs,reserved; };
struct Snapshot { ULONG_PTR count,reserved; Entry entries[1]; };
struct Trace { HANDLE handle,pid,tid; ULONG type; void* stack[16]; };
struct Traces { HANDLE handle; ULONG count; Trace entries[1]; };
static HANDLE sample;
static std::set<ULONG_PTR> prior;
static void check(HRESULT h) {
    if (FAILED(h)) { printf("HRESULT %08lx\n",h); throw std::runtime_error("COM operation failed"); }
}
static void stacks(ULONG_PTR value) {
    std::vector<char> buf(1<<20);
    auto* t=reinterpret_cast<Traces*>(buf.data()); t->handle=reinterpret_cast<HANDLE>(value);
    ULONG used=0; auto status=query(GetCurrentProcess(),32,t,(ULONG)buf.size(),&used);
    printf("trace %zx %08lx %lu\n",value,status,t->count);
    if(status<0) return;
    for(ULONG i=0;i<t->count && offsetof(Traces,entries)+(i+1)*sizeof(Trace)<=buf.size();++i) {
        const auto& e=t->entries[i]; printf("stack handle=%zx type=%lu tid=%zu",value,e.type,(size_t)e.tid);
        for(void* ip:e.stack) {
            if(!ip) break;
            HMODULE mod=nullptr; wchar_t path[MAX_PATH]={};
            if(GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,(LPCWSTR)ip,&mod)
                && GetModuleFileNameW(mod,path,MAX_PATH)) {
                const wchar_t* name=wcsrchr(path,L'\\');
                printf(" %ls+%zx",name?name+1:path,(size_t)ip-(size_t)mod);
            } else printf(" %p",ip);
        }
        puts("");
    }
}
static void census(const char* label,int iteration) {
    std::vector<char> bytes(1<<20); ULONG used=0;
    auto status=query(GetCurrentProcess(),51,bytes.data(),(ULONG)bytes.size(),&used);
    if(status<0)throw std::runtime_error("process handle census unavailable");
    auto* s=reinterpret_cast<Snapshot*>(bytes.data()); ULONG type=0;
    for(size_t i=0;i<s->count;++i)if(s->entries[i].value==sample)type=s->entries[i].type;
    if(!type)throw std::runtime_error("file type calibration failed");
    std::set<ULONG_PTR> current;
    for(size_t i=0;i<s->count;++i){
        auto h=s->entries[i].value;
        if(s->entries[i].type!=type || GetFileType(h)!=FILE_TYPE_DISK)continue;
        wchar_t buf[4096]; auto n=GetFinalPathNameByHandleW(h,buf,4096,FILE_NAME_NORMALIZED);
        if(n==0||n>=4096)continue;
        wstring path(buf,n);std::transform(path.begin(),path.end(),path.begin(),::towlower);
        if(path.find(L"\\winsxs\\")==wstring::npos||path.find(L"microsoft.windows.common-controls_")==wstring::npos)continue;
        current.insert((ULONG_PTR)h);
        if(!prior.count((ULONG_PTR)h)){printf("open %s %d %p %ls\n",label,iteration,h,path.c_str());stacks((ULONG_PTR)h);}
    }
    for(auto h:prior)if(!current.count(h)){printf("retired %s %d %zx\n",label,iteration,h);stacks(h);}
    prior=std::move(current);
    DWORD total;GetProcessHandleCount(GetCurrentProcess(),&total);
    printf("sample %s %d matching=%zu total=%lu pid=%lu tid=%lu\n",label,iteration,prior.size(),total,GetCurrentProcessId(),GetCurrentThreadId());
    fflush(stdout);
}
static void dialog(const wstring& action,const wstring& path,int i) {
    if(action==L"init")return;
    ComPtr<IFileOpenDialog> dlg;check(CoCreateInstance(CLSID_FileOpenDialog,nullptr,CLSCTX_ALL,IID_PPV_ARGS(&dlg)));
    if(action==L"create")return;
    check(dlg->SetOptions(FOS_FILEMUSTEXIST|FOS_PICKFOLDERS));check(dlg->SetOkButtonLabel(L"Open Vault"));
    ComPtr<IShellItem> dir;check(SHCreateItemFromParsingName(path.c_str(),nullptr,IID_PPV_ARGS(&dir)));
    check(dlg->SetFolder(dir.Get()));dir.Reset();
    wstring title=L"F4 diagnostic "+std::to_wstring(GetCurrentProcessId())+L"-"+std::to_wstring(i);
    check(dlg->SetTitle(title.c_str()));
    bool cancel=action==L"cancel"||(action==L"mixed" && i%2==0);
    std::atomic<bool> finished=false;
    std::thread driver([&]{
        for(int n=0;n<200 && !finished;++n){
            HWND h=FindWindowW(L"#32770",title.c_str()); DWORD pid=0;GetWindowThreadProcessId(h,&pid);
            if(h && pid==GetCurrentProcessId() && IsWindowVisible(h)){
                auto id=cancel?IDCANCEL:IDOK;auto button=GetDlgItem(h,id);
                if(button && IsWindowEnabled(button)){
                    Sleep(180);PostMessageW(h,WM_COMMAND,MAKEWPARAM(id,BN_CLICKED),(LPARAM)button);
                    Sleep(200);continue;
                }
            }
            Sleep(50);
        }
        if(!finished){puts("ERROR dialog action not acknowledged");fflush(stdout);ExitProcess(3);}
    });
    HRESULT hr=dlg->Show(owner);finished=true;driver.join();
    printf("dialog %d worker=%lu action=%s hr=%08lx requested=%ls",i,GetCurrentThreadId(),cancel?"cancel":"accept",hr,path.c_str());
    if(cancel){puts("");if(hr!=HRESULT_FROM_WIN32(ERROR_CANCELLED))throw std::runtime_error("cancel outcome");}
    else{
        check(hr);ComPtr<IShellItemArray> items;check(dlg->GetResults(&items));DWORD count=0;check(items->GetCount(&count));
        if(count!=1)throw std::runtime_error("path count");
        ComPtr<IShellItem> item;check(items->GetItemAt(0,&item));PWSTR p=nullptr;check(item->GetDisplayName(SIGDN_FILESYSPATH,&p));
        wstring returned(p);CoTaskMemFree(p);printf(" selected=%ls\n",returned.c_str());
        if(!std::filesystem::equivalent(path,returned))throw std::runtime_error("wrong path");
    }
}
struct Sta { Sta(){check(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED));} ~Sta(){CoUninitialize();} };
int wmain(int argc,wchar_t**argv){
    if(argc!=4)return 2;
    wstring mode=argv[1],action=argv[2];auto root=std::filesystem::absolute(argv[3]);
    std::filesystem::create_directories(root/L"A");std::filesystem::create_directories(root/L"B");
    sample=CreateFileW(root.c_str(),FILE_READ_ATTRIBUTES,FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_BACKUP_SEMANTICS,nullptr);
    auto set=reinterpret_cast<Set>(GetProcAddress(GetModuleHandleW(L"ntdll"),"NtSetInformationProcess"));
    ULONG info[2]={0,65536};auto trace=set(GetCurrentProcess(),32,info,sizeof(info));
    if(trace<0)trace=set(GetCurrentProcess(),32,info,sizeof(ULONG));
    printf("tracing=%08lx mode=%ls action=%ls\n",trace,mode.c_str(),action.c_str());check(OleInitialize(nullptr));
    owner=CreateWindowExW(0,L"STATIC",L"F4 diagnostic parent",WS_OVERLAPPEDWINDOW|WS_VISIBLE,100,100,800,550,nullptr,nullptr,GetModuleHandleW(nullptr),nullptr);
    if(!owner)return 2;
    auto body=[&](int i){dialog(action,(root/(i%2?L"A":L"B")).wstring(),i);};
    auto guarded=[&](auto work){try{work();}catch(const std::exception& e){printf("ERROR %s\n",e.what());++errors;}};
    std::thread coordinator([&]{
        guarded([&]{
            census("start",0);
            if(mode==L"persistent"){
                Sta apartment;
                for(int i=1;i<=16&&!errors;++i){body(i);census("after-release",i);}
            }else{
                for(int i=1;i<=16&&!errors;++i){
                    auto one=[&]{guarded([&]{Sta apartment;body(i);});};
                    if(mode==L"fresh"){std::thread t(one);t.join();}else one();
                    census("after-uninit",i);
                }
            }
            census("worker-uninit",16);
        });
        done=true; PostMessage(owner,WM_NULL,0,0);
    });
    while(!done){
        MSG msg;int n=GetMessageW(&msg,nullptr,0,0);if(n<=0)break;TranslateMessage(&msg);DispatchMessageW(&msg);
    }
    coordinator.join(); census("worker-joined",16);
    for(int i=0;i<30;++i){MSG msg;while(PeekMessageW(&msg,nullptr,0,0,PM_REMOVE)){TranslateMessage(&msg);DispatchMessageW(&msg);}Sleep(100);}
    census("settled",16);DestroyWindow(owner);OleUninitialize();census("host-uninit",16);
    CloseHandle(sample);return errors?1:0;
}

// Standalone diagnostic. A native STA with a real modal owner, no application code.
#include <windows.h>
#include <shobjidl.h>
#include <shlobj.h>
#include <wrl/client.h>
#include <string>
#include <cstdio>
#include <stdexcept>
using Microsoft::WRL::ComPtr;

static FILE* logFile;
static void check(HRESULT hr) {
    if (FAILED(hr)) {
        fprintf(logFile, "failure\t0x%08lx\n", static_cast<unsigned long>(hr));
        fflush(logFile);
        throw std::runtime_error("native call failed");
    }
}
static void snapshot(const char* phase) {
    FILETIME now;
    GetSystemTimePreciseAsFileTime(&now);
    fprintf(logFile, "%s\t%llu", phase, (static_cast<ULONGLONG>(now.dwHighDateTime)<<32) | now.dwLowDateTime);
    HKEY key = nullptr;
    auto r=RegOpenKeyExW(HKEY_CURRENT_USER,
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Internet Settings\\ZoneMap",0,KEY_QUERY_VALUE,&key);
    check(HRESULT_FROM_WIN32(r));
    bool valid = true;
    const wchar_t* names[] = {L"ProxyBypass",L"IntranetName",L"UNCAsIntranet",L"AutoDetect"};
    for (auto name : names) {
        DWORD value=0, type=0, size=sizeof(value);
        auto status = RegQueryValueExW(key,name,nullptr,&type,reinterpret_cast<BYTE*>(&value),&size);
        fprintf(logFile, "\t%ld:%lu:%lu:0x%08lX",status,type,size,value);
        if (status!=0 || type!=REG_DWORD || size!=4) valid=false;
    }
    RegCloseKey(key);
    fputc('\n',logFile);
    fflush(logFile);
    if(!valid) throw std::runtime_error("incomplete DWORD");
}

static void probe(HWND owner,const std::wstring& mode,const std::wstring& start,const std::wstring& expected) {
    const bool save=mode!=L"open";
    const std::wstring suggestion=L"NXMD-theme.json";
    ComPtr<IFileDialog> dialog;
    snapshot("beforeCOM");
    check(CoCreateInstance(save ? CLSID_FileSaveDialog : CLSID_FileOpenDialog, nullptr,
                           CLSCTX_ALL, IID_PPV_ARGS(&dialog)));
    snapshot("afterCOM");
    if (save) {
        std::wstring name=suggestion;
        if(mode==L"pidl"){
            PIDLIST_ABSOLUTE list=nullptr;
            snapshot("beforeParse");
            check(SHParseDisplayName(start.c_str(),nullptr,&list,0,nullptr));
            snapshot("afterParse");
            ComPtr<IShellItem> dir;
            HRESULT hr=SHCreateItemFromIDList(list,IID_PPV_ARGS(&dir));
            CoTaskMemFree(list);
            check(hr);
            snapshot("beforeFolder");
            check(dialog->SetFolder(dir.Get()));
            snapshot("afterFolder");
        }else if(mode==L"absolute"){
            name=start+L"\\"+suggestion;
        }else{
            throw std::runtime_error("mode");
        }
        snapshot("beforeName");
        check(dialog->SetFileName(name.c_str()));
        snapshot("afterName");
        COMDLG_FILTERSPEC filter={L"All files",L"*.*"};
        check(dialog->SetFileTypes(1,&filter));
    }else{
        snapshot("beforeOptions");
        check(dialog->SetOptions(FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR));
        snapshot("afterOptions");
        check(dialog->SetOkButtonLabel(L"Import theme"));
    }
    snapshot("beforeShow");
    check(dialog->Show(owner));
    snapshot("afterShow");
    if (!IsWindowEnabled(owner)) throw std::runtime_error("disabled owner");
    ComPtr<IShellItem> item;
    check(dialog->GetResult(&item));
    PWSTR res=nullptr;
    check(item->GetDisplayName(SIGDN_FILESYSPATH,&res));
    const bool exact=expected==res;
    CoTaskMemFree(res);
    snapshot("afterResult");
    if(!exact) throw std::runtime_error("wrong path");
    fprintf(logFile,"exactPath\t1\n");
    fflush(logFile);
}
int wmain(int argc, wchar_t** argv){
    if(argc!=5 || _wfopen_s(&logFile,argv[4],L"wb")!=0) return 2;
    if(FAILED(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED)))return 3;
    int code=0;
    HWND w=CreateWindowExW(0,L"STATIC",L"Picker control",WS_VISIBLE|WS_OVERLAPPEDWINDOW,
                 20,20,800,550,nullptr,nullptr,GetModuleHandleW(nullptr),nullptr);
    if(!w) return 4;
    SetForegroundWindow(w);
    fprintf(logFile,"owner\t%llu\n",static_cast<unsigned long long>(reinterpret_cast<UINT_PTR>(w)));
    try {
        probe(w,argv[1],argv[2],argv[3]);
        snapshot("released");
    } catch (const std::exception& e) {
        fprintf(logFile,"error\t%s\n",e.what()); code=5;
    }
    DestroyWindow(w);
    CoUninitialize();
    fclose(logFile);
    return code;
}

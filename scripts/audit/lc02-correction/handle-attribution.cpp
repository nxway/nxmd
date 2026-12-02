// Disposable external observer. Payloads and target handles are never modified.
// Enable Windows process handle tracing solely for this dedicated census.
#include <windows.h>
#include <psapi.h>
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <vector>
#include <string>
#include <algorithm>
struct Entry { HANDLE value; ULONG_PTR refs, pointers; ULONG access,type,attrs,reserved; };
struct Snapshot { ULONG_PTR count,reserved; Entry entries[1]; };
struct Trace { HANDLE handle,pid,tid; ULONG type; void* stack[16]; };
struct Traces { HANDLE handle; ULONG count; Trace entries[1]; };
using Query = LONG(NTAPI*)(HANDLE,ULONG,void*,ULONG,ULONG*);
using Set = LONG(NTAPI*)(HANDLE,ULONG,void*,ULONG);
struct Module { uintptr_t start,end; std::wstring name; };
// Type/name reads use copies in the observer process. Never close a target handle.
struct NativeString { USHORT bytes,capacity; wchar_t* data; };
using ObjectQuery = LONG(NTAPI*)(HANDLE,ULONG,void*,ULONG,ULONG*);
static std::wstring object_string(HANDLE h,ULONG kind) {
 static auto ask=reinterpret_cast<ObjectQuery>(GetProcAddress(GetModuleHandleW(L"ntdll"),"NtQueryObject"));
 std::vector<char> buf(8192);ULONG used=0;
 if(ask(h,kind,buf.data(),(ULONG)buf.size(),&used)<0)return {};
 auto x=reinterpret_cast<const NativeString*>(buf.data());
 if(!x->data||x->bytes>buf.size())return {};
 return std::wstring(x->data,x->bytes/sizeof(wchar_t));
}
static void identify(HANDLE target,HANDLE value) {
 HANDLE copy=nullptr;
 if(!DuplicateHandle(target,value,GetCurrentProcess(),&copy,0,FALSE,DUPLICATE_SAME_ACCESS))return;
 auto type=object_string(copy,2);std::wstring name;
 if(type==L"Key"||type==L"Directory"||type==L"Section")name=object_string(copy,1);
 if(type==L"File"&&GetFileType(copy)==FILE_TYPE_DISK){
  wchar_t buf[4096];auto n=GetFinalPathNameByHandleW(copy,buf,4096,FILE_NAME_NORMALIZED);
  if(n&&n<4096)name.assign(buf,n);
 }
 if(type==L"Section"){
  struct Basic { void* base; ULONG flags; LARGE_INTEGER size; } basic{};
  using SectionQuery = LONG(NTAPI*)(HANDLE,ULONG,void*,SIZE_T,SIZE_T*);
  auto ask=reinterpret_cast<SectionQuery>(GetProcAddress(GetModuleHandleW(L"ntdll"),"NtQuerySection"));
  SIZE_T used=0;auto hr=ask(copy,0,&basic,sizeof basic,&used);
  if(hr>=0)name+=L" size="+std::to_wstring(basic.size.QuadPart)+L" flags="+std::to_wstring(basic.flags);
  // One read-only observer view to identify a file-backed mapping.
  if(void* view=MapViewOfFile(copy,FILE_MAP_READ,0,0,1)){
   wchar_t path[4096];auto n=GetMappedFileNameW(GetCurrentProcess(),view,path,4096);
   if(n&&n<4096)name+=L" file="+std::wstring(path,n);
   UnmapViewOfFile(view);
  }
 }
 if(type==L"Thread"){
  wchar_t* desc=nullptr;if(SUCCEEDED(GetThreadDescription(copy,&desc))&&desc){name=desc;LocalFree(desc);}
 }
 printf("OBJECT %zx %ls | %ls\n",(size_t)value,type.c_str(),name.c_str());
 CloseHandle(copy);
}
int wmain(int argc,wchar_t**argv) {
 if(argc!=3)return 2;
 DWORD pid=wcstoul(argv[1],nullptr,10);bool setup=std::wstring(argv[2])==L"enable";
 bool names=std::wstring(argv[2])==L"names-and-stacks";
 HANDLE target=OpenProcess(PROCESS_QUERY_INFORMATION|PROCESS_VM_READ|(names?PROCESS_DUP_HANDLE:0)|(setup?PROCESS_SET_INFORMATION:0),FALSE,pid);
 if(!target){printf("OpenProcess error=%lu\n",GetLastError());return 2;}
 auto ntdll=GetModuleHandleW(L"ntdll");
 if(setup){
  auto set=reinterpret_cast<Set>(GetProcAddress(ntdll,"NtSetInformationProcess"));
  ULONG config[2]={0,65536};LONG st=set(target,32,config,sizeof config);
  if(st<0)st=set(target,32,config,sizeof(ULONG));
  printf("enable %lx pid=%lu\n",st,pid);CloseHandle(target);return st<0?1:0;
 }
 auto query=reinterpret_cast<Query>(GetProcAddress(ntdll,"NtQueryInformationProcess"));
 std::vector<HMODULE> list(2048);DWORD size;
 if(!EnumProcessModulesEx(target,list.data(),(DWORD)(list.size()*sizeof(HMODULE)),&size,LIST_MODULES_ALL)||size>list.size()*sizeof(HMODULE))return 3;
 std::vector<Module> mods;
 for(size_t i=0;i<size/sizeof(HMODULE);++i){
  MODULEINFO m{};wchar_t name[MAX_PATH]{};
  if(GetModuleInformation(target,list[i],&m,sizeof m)&&GetModuleBaseNameW(target,list[i],name,MAX_PATH))
   mods.push_back({(uintptr_t)m.lpBaseOfDll,(uintptr_t)m.lpBaseOfDll+m.SizeOfImage,name});
 }
 std::vector<char> table(1<<20),buffer(1<<18);ULONG used;
 if(query(target,51,table.data(),(ULONG)table.size(),&used)<0)return 4;
 auto s=reinterpret_cast<Snapshot*>(table.data());
 for(size_t i=0;i<s->count;++i){
  auto e=s->entries[i];if(names)identify(target,e.value);auto t=reinterpret_cast<Traces*>(buffer.data());t->handle=e.value;t->count=0;
  auto st=query(target,32,t,(ULONG)buffer.size(),&used);
  printf("%zx %lu %lx ",(size_t)e.value,e.type,st);
  if(st>=0){for(ULONG j=0;j<t->count&&offsetof(Traces,entries)+(j+1)*sizeof(Trace)<=buffer.size();++j){
    const auto& tr=t->entries[j];if(tr.type!=1||tr.handle!=e.value)continue; // most recent open for this value
    printf("tid=%zu",(size_t)tr.tid);
    for(auto ip:tr.stack){if(!ip)break;auto v=(uintptr_t)ip;
     auto m=std::find_if(mods.begin(),mods.end(),[&](const Module& x){return x.start<=v&&v<x.end;});
     if(m!=mods.end())printf(" %ls+%zx",m->name.c_str(),v-m->start);
    }break;
  }}puts("");
 }
 CloseHandle(target);return 0;
}

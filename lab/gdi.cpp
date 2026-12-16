// Diagnostic helper only. Count objects in the selected process, never read
// another process's memory. This optional x64 shared table layout is undocumented.
#define NOMINMAX
#include <windows.h>
#include <shobjidl.h>
#include <wrl/client.h>
#include <cstdio>
#include <vector>
#include <string>
#include <cstdint>
#include <algorithm>
#include <intrin.h>
#include <thread>
#include <atomic>
using Microsoft::WRL::ComPtr;
struct Cell {UINT64 unused; WORD pid,ref,upper,type; UINT64 ignored;};
static_assert(sizeof(Cell)==24);
static const Cell* table(){
 auto p=*reinterpret_cast<const Cell**>(__readgsqword(0x60)+0xf8);
 MEMORY_BASIC_INFORMATION b{};
 if(!p||VirtualQuery(p,&b,sizeof(b))!=sizeof(b)||b.State!=MEM_COMMIT||
     DWORD_PTR(p)+65536*sizeof(Cell)>DWORD_PTR(b.BaseAddress)+b.RegionSize||
     (b.Protect&(PAGE_NOACCESS|PAGE_GUARD)))return nullptr;
 return p;
}
static unsigned long long stamp(){
 FILETIME t;GetSystemTimePreciseAsFileTime(&t);
 return ((UINT64)t.dwHighDateTime<<32)|t.dwLowDateTime;
}
extern "C" __declspec(dllexport) int scan(DWORD pid,DWORD* ids,int count){
 const auto cells=table();
 if(!cells||!(pid&65535))return -1;
 int n=0;
 for(unsigned i=1;i<65536;i++){
  const auto& c=cells[i];
  if(c.pid!=WORD(pid))continue;
  if(n>=count)return -2;
  ids[n++]=i|(DWORD(c.upper)<<16);
 }
 return n;
}
static DWORD total(){return GetGuiResources(GetCurrentProcess(),GR_GDIOBJECTS);}
#ifdef CONTROL
static FILE* logFile;
static void capture(int slot,const char* stage) {
 DWORD ids[4096]; DWORD a=total();int n=scan(GetCurrentProcessId(),ids,4096);DWORD b=total();
 fprintf(logFile,"%llu,%d,%s,%lu,%lu,%d",stamp(),slot,stage,a,b,n);
 for(int i=0;i<n;++i){
  auto h=(HGDIOBJ)(UINT_PTR)ids[i];
  DWORD type=GetObjectType(h);
  fprintf(logFile,",%08lx:%lu",ids[i],type);
  if(type==OBJ_BITMAP){BITMAP bi{};if(GetObjectW(h,sizeof(bi),&bi)==sizeof(bi))fprintf(logFile,":%ldx%ldx%u",bi.bmWidth,bi.bmHeight,bi.bmBitsPixel);}
  if(type==OBJ_BRUSH){LOGBRUSH br{};if(GetObjectW(h,sizeof(br),&br)==sizeof(br))fprintf(logFile,":style%u",br.lbStyle);}
 }
 fputc('\n',logFile);fflush(logFile);
}
static void calibration(){
 auto dc=CreateCompatibleDC(nullptr);
 auto bm=CreateBitmap(18,9,1,1,nullptr);
 auto brush=CreateSolidBrush(RGB(33,22,44));auto region=CreateRectRgn(1,2,3,4);
 auto pen=CreatePen(PS_SOLID,1,RGB(80,60,55));
 auto font=CreateFontW(12,0,0,0,0,FALSE,FALSE,FALSE,DEFAULT_CHARSET,0,0,0,0,L"Arial");
 auto pal=CreateHalftonePalette(dc);
 GdiFlush();
 FILE* f=fopen("classes.csv","w");
 for(HGDIOBJ h : std::vector<HGDIOBJ>{dc,bm,brush,region,pen,font,pal}){
  DWORD id=DWORD(UINT_PTR(h)); auto c=table();
  bool found=c&&h&&c[id&65535].pid==WORD(GetCurrentProcessId())&&c[id&65535].upper==WORD(id>>16);
  fprintf(f,"%08lx,%lu,%u,%d\n",id,GetObjectType(h),(id>>16)&127,found);
 }
 fclose(f);
 capture(-1,"known");
 DeleteDC(dc);
 for(HGDIOBJ h : std::vector<HGDIOBJ>{bm,brush,region,pen,font,pal})if(h)DeleteObject(h);
 GdiFlush();capture(-1,"removed");
}
static HWND owner;
static HANDLE ready;
static void check(HRESULT hr){if(FAILED(hr)){fprintf(logFile,"error,%08lx\n",hr);fflush(logFile);ExitProcess(3);}}
static void apartment(){
 check(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED));
 for(int i=0;i<12;i++){
  while(true){
   DWORD rc=MsgWaitForMultipleObjectsEx(1,&ready,15000,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
   if(rc==WAIT_OBJECT_0)break;
   if(rc!=WAIT_OBJECT_0+1)ExitProcess(4);
   MSG msg{};while(PeekMessage(&msg,nullptr,0,0,PM_REMOVE)){TranslateMessage(&msg);DispatchMessage(&msg);}
  }
  capture(i,"before");
  {
   ComPtr<IFileOpenDialog> p;
   check(CoCreateInstance(CLSID_FileOpenDialog,nullptr,CLSCTX_ALL,IID_PPV_ARGS(&p)));
   check(p->SetOptions(FOS_FILEMUSTEXIST|FOS_PICKFOLDERS|FOS_DONTADDTORECENT));
   check(p->SetOkButtonLabel(L"Open vault"));
   capture(i,"configured");
   if(i>=4){
    HRESULT hr=p->Show(owner);
    if(hr!=HRESULT_FROM_WIN32(ERROR_CANCELLED)){fprintf(logFile,"unexpected,%08lx\n",hr);fflush(logFile);ExitProcess(5);}
    capture(i,"returned");
   }
  }
  capture(i,"released");
 }
 CoUninitialize();capture(12,"uninitialized");
 PostMessage(owner,WM_APP+2,0,0);
}
static LRESULT CALLBACK handler(HWND w,UINT m,WPARAM a,LPARAM b){
 if(m==WM_APP+1){SetEvent(ready);return 0;}
 if(m==WM_APP+2){SetTimer(w,1,10000,nullptr);return 0;}
 if(m==WM_TIMER&&a==1){capture(12,"idle");PostQuitMessage(0);return 0;}
 return DefWindowProc(w,m,a,b);
}
int WINAPI WinMain(HINSTANCE instance,HINSTANCE,LPSTR,int){
 SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
 logFile=fopen("probe.csv","w");
 if(!logFile)return 7;
 WNDCLASSW c{};c.lpfnWndProc=handler;c.hInstance=instance;c.lpszClassName=L"NXMDGdiDiagnostic";
 if(!RegisterClassW(&c))return 1;
 ready=CreateEventW(nullptr,FALSE,FALSE,nullptr);
 owner=CreateWindowW(c.lpszClassName,L"Folder control",WS_OVERLAPPEDWINDOW|WS_VISIBLE,100,100,700,460,nullptr,nullptr,instance,nullptr);
 if(!owner||!ready)return 2;
 calibration();
 std::thread t(apartment);
 MSG msg;
 while(GetMessage(&msg,nullptr,0,0)>0){TranslateMessage(&msg);DispatchMessage(&msg);}
 t.join();capture(12,"joined");
 DestroyWindow(owner);CloseHandle(ready);fclose(logFile);return 0;
}
#endif

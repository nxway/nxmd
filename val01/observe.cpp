// Diagnostic process only. No drawing or input on the application's HWND.
#define NOMINMAX
#include <windows.h>
#include <d3d11.h>
#include <dxgi1_2.h>
#include <dwmapi.h>
#include <wrl/client.h>
#include <cstdio>
#include <atomic>
#include <algorithm>
using Microsoft::WRL::ComPtr;
static HWND window;
static HANDLE worker;
static std::atomic<int> stage{0};
static LONGLONG qpc(){LARGE_INTEGER t;QueryPerformanceCounter(&t);return t.QuadPart;}
static FILE* marks;
struct Desktop {
 ComPtr<ID3D11Device> dev;
 ComPtr<ID3D11DeviceContext> ctx;
 ComPtr<IDXGIOutputDuplication> dup;
 ComPtr<ID3D11Texture2D> staging;
 HRESULT open(){
  HRESULT hr=D3D11CreateDevice(nullptr,D3D_DRIVER_TYPE_HARDWARE,nullptr,0,nullptr,0,D3D11_SDK_VERSION,&dev,nullptr,&ctx);
  if(FAILED(hr))return hr;
  ComPtr<IDXGIDevice> dx; ComPtr<IDXGIAdapter> adapter; ComPtr<IDXGIOutput> out; ComPtr<IDXGIOutput1> output;
  if(FAILED(hr=dev.As(&dx)) || FAILED(hr=dx->GetAdapter(&adapter)) ||
     FAILED(hr=adapter->EnumOutputs(0,&out)) || FAILED(hr=out.As(&output))) return hr;
  DXGI_OUTPUT_DESC d{};out->GetDesc(&d);
  if(d.DesktopCoordinates.left || d.DesktopCoordinates.top)return E_FAIL;
  return output->DuplicateOutput(dev.Get(),&dup);
 }
};
static void sample(FILE* log,const char* method,LONGLONG start,LONGLONG present,int accumulated,
                   const BYTE* p,int pitch,int w,int h,POINT o,int s){
 const LONGLONG end=qpc();
 if(o.x<0||o.y<0||o.x+834>w||o.y+589>h)return;
 int white=0,rails=0;
 for(int y=0;y<589;y++){
  auto r=(const DWORD*)(p+(y+o.y)*pitch)+o.x;
  int len=0;
  for(int x=0;x<834;x++){
   auto c=r[x]&0xffffff;
   if(y<507&&c==0xffffff)white++;
   if(x>=275&&y>=65){
    if(c==0x575757||c==0xd15d63||c==0xc02f36){if(++len==110){rails++;break;}}
    else len=0;
   }
  }
 }
 fprintf(log,"%s,%lld,%lld,%lld,%d,%d,%d,%d\n",method,start,end,present,accumulated,s,white,rails);
 // Retain every partial white frame plus transition references. One 834x589 BGRA client crop per file.
 static int saved=0,lastD=-1,lastG=-1;
 int& prev=method[0]=='d'?lastD:lastG;
 if(saved<40&&(white>10000||prev!=rails)){
  char name[180];sprintf_s(name,"trace/%s-%lld.bgra",method,end);
  FILE* f=fopen(name,"wb");
  if(f){for(int y=0;y<589;y++)fwrite(p+(y+o.y)*pitch+o.x*4,4,834,f);fclose(f);saved++;}
 }
 prev=rails;
}
static DWORD WINAPI observe(void*){
 FILE* log=fopen("trace/frames.csv","w"),*geo=fopen("trace/state.csv","w"),*status=fopen("trace/status.txt","w");
 fprintf(log,"method,start,end,present,accumulated,stage,white,rail_rows\n");
 fprintf(geo,"time,stage,left,top,right,bottom,x,y,clientW,clientH,front,hung,dwm_hr,dwm_frame,dwm_qpc\n");
 Desktop d; HRESULT hr=d.open();fprintf(status,"DuplicateOutput %08lx\n",hr);fflush(status);
 HDC dc=GetDC(window),mem=CreateCompatibleDC(dc);
 BITMAPINFO b{};auto& i=b.bmiHeader;i.biSize=sizeof(i);i.biWidth=834;i.biHeight=-589;i.biPlanes=1;i.biBitCount=32;i.biCompression=BI_RGB;
 void* data=nullptr;HBITMAP bmp=CreateDIBSection(dc,&b,DIB_RGB_COLORS,&data,nullptr,0);
 auto old=SelectObject(mem,bmp);
 LARGE_INTEGER f;QueryPerformanceFrequency(&f);auto deadline=qpc()+f.QuadPart*90;
 for(int s;(s=stage.load())>=0&&qpc()<deadline;){
  if(!s){Sleep(10);continue;}
  RECT r{},c{};POINT o{};GetWindowRect(window,&r);GetClientRect(window,&c);ClientToScreen(window,&o);
  DWM_TIMING_INFO t{};t.cbSize=sizeof(t);auto dw=DwmGetCompositionTimingInfo(nullptr,&t);
  fprintf(geo,"%lld,%d,%ld,%ld,%ld,%ld,%ld,%ld,%ld,%ld,%d,%d,%08lx,%llu,%lld\n",qpc(),s,r.left,r.top,r.right,r.bottom,o.x,o.y,c.right,c.bottom,GetForegroundWindow()==window,IsHungAppWindow(window),dw,t.cFrame,t.qpcFrameDisplayed);
  auto start=qpc();
  if(data&&BitBlt(mem,0,0,834,589,dc,0,0,SRCCOPY)){
   GdiFlush();sample(log,"client",start,0,0,(BYTE*)data,834*4,834,589,{0,0},s);
  }
  if(d.dup){
   ComPtr<IDXGIResource> res;DXGI_OUTDUPL_FRAME_INFO info{};start=qpc();
   hr=d.dup->AcquireNextFrame(6,&info,&res);
   if(SUCCEEDED(hr)){
    ComPtr<ID3D11Texture2D> src;hr=res.As(&src);
    if(SUCCEEDED(hr)&&info.LastPresentTime.QuadPart){
     D3D11_TEXTURE2D_DESC desc{};src->GetDesc(&desc);
     if(!d.staging){
      desc.Usage=D3D11_USAGE_STAGING;desc.BindFlags=desc.MiscFlags=0;desc.CPUAccessFlags=D3D11_CPU_ACCESS_READ;
      hr=d.dev->CreateTexture2D(&desc,nullptr,&d.staging);
     }
     if(SUCCEEDED(hr)){
      d.ctx->CopyResource(d.staging.Get(),src.Get());
      D3D11_MAPPED_SUBRESOURCE map{};hr=d.ctx->Map(d.staging.Get(),0,D3D11_MAP_READ,0,&map);
      if(SUCCEEDED(hr)){
       sample(log,"dup",start,info.LastPresentTime.QuadPart,info.AccumulatedFrames,(BYTE*)map.pData,map.RowPitch,desc.Width,desc.Height,o,s);
       d.ctx->Unmap(d.staging.Get(),0);
      }
     }
    }
    d.dup->ReleaseFrame();
   }
   if(FAILED(hr)&&hr!=DXGI_ERROR_WAIT_TIMEOUT){fprintf(status,"duplication error %08lx\n",hr);d.dup.Reset();}
  }
  Sleep(7);
 }
 SelectObject(mem,old);DeleteObject(bmp);DeleteDC(mem);ReleaseDC(window,dc);
 fclose(log);fclose(geo);fclose(status);return 0;
}
extern "C" __declspec(dllexport) void Begin(HWND w){
 window=w;DWORD pid=0;GetWindowThreadProcessId(w,&pid);
 LARGE_INTEGER f;QueryPerformanceFrequency(&f);
 marks=fopen("trace/timeline.csv","w");
 fprintf(marks,"qpc,event\n%lld,frequency-%lld-pid-%lu-hwnd-%p-dpi-%u\n",qpc(),f.QuadPart,pid,w,GetDpiForWindow(w));
 worker=CreateThread(nullptr,0,observe,nullptr,0,nullptr);
}
extern "C" __declspec(dllexport) void Mark(int n){
 if(!marks)return;
 if(n>=100)stage=n;
 fprintf(marks,"%lld,%d\n",qpc(),n);
}
extern "C" __declspec(dllexport) void Finish(){
 if(!marks)return;
 stage=-1;WaitForSingleObject(worker,3000);CloseHandle(worker);fclose(marks);marks=nullptr;
}

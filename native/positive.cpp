// Separate calibration process. No access to app memory.
#include <windows.h>
#include <dxgi1_4.h>
#include <d3d11.h>
#include <dwmapi.h>
#include <cstdio>
#pragma comment(lib,"dxgi.lib")
#pragma comment(lib,"user32.lib")
#pragma comment(lib,"d3d11.lib")
#pragma comment(lib,"dwmapi.lib")
void sample(IDXGIAdapter3* a, char const* id) {
    for(int i=0;i<2;++i){
        DXGI_QUERY_VIDEO_MEMORY_INFO m{};
        auto hr=a->QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP(i),&m);
        printf("%s %d: query %08x bytes %llu budget %llu\n",id,i,(unsigned)hr,m.CurrentUsage,m.Budget);
    }
    fflush(stdout);
}
int main(){
    DWM_TIMING_INFO t{}; t.cbSize=sizeof t;
    auto r=DwmGetCompositionTimingInfo(nullptr,&t);
    printf("DWM %08x %u/%u Hz\n",(unsigned)r,t.rateRefresh.uiNumerator,t.rateRefresh.uiDenominator);
    DEVMODE d{};d.dmSize=sizeof d;
    if(EnumDisplaySettings(nullptr,ENUM_CURRENT_SETTINGS,&d))printf("Display %lu Hz %lux%lu\n",d.dmDisplayFrequency,d.dmPelsWidth,d.dmPelsHeight);
    IDXGIFactory1* f=nullptr;
    if(SUCCEEDED(CreateDXGIFactory1(IID_PPV_ARGS(&f)))){
        IDXGIAdapter1 *m;
        for(UINT n=0;f->EnumAdapters1(n,&m)==S_OK;n++){
            DXGI_ADAPTER_DESC1 desc{}; m->GetDesc1(&desc);
            printf("%u %ls LUID %08x %08x dedicated %llu shared %llu flags %u\n",n,desc.Description,desc.AdapterLuid.HighPart,desc.AdapterLuid.LowPart,(unsigned long long)desc.DedicatedVideoMemory,(unsigned long long)desc.SharedSystemMemory,desc.Flags);
            m->Release();
        }
        f->Release();
    }
    ID3D11Device* dev=nullptr;
    ID3D11DeviceContext* c=nullptr;
    HRESULT h=D3D11CreateDevice(nullptr,D3D_DRIVER_TYPE_WARP,nullptr,0,nullptr,0,D3D11_SDK_VERSION,&dev,nullptr,&c);
    printf("WARP test hr %08x PID %u\n",(unsigned)h,GetCurrentProcessId());
    if(FAILED(h))return 1;
    IDXGIDevice* gd=nullptr;IDXGIAdapter* base=nullptr;IDXGIAdapter3* a=nullptr;
    if(FAILED(dev->QueryInterface(IID_PPV_ARGS(&gd))) || FAILED(gd->GetAdapter(&base)) || FAILED(base->QueryInterface(IID_PPV_ARGS(&a))))return 2;
    DXGI_ADAPTER_DESC z{};a->GetDesc(&z);
    printf("Test on %ls LUID %08x %08x\n",z.Description,z.AdapterLuid.HighPart,z.AdapterLuid.LowPart);
    sample(a,"before");Sleep(4800);
    D3D11_TEXTURE2D_DESC desc{};
    desc.Width=desc.Height=2048;desc.MipLevels=desc.ArraySize=desc.SampleDesc.Count=1;desc.Format=DXGI_FORMAT_R8G8B8A8_UNORM;desc.BindFlags=D3D11_BIND_RENDER_TARGET;
    ID3D11Texture2D *img[4]; ID3D11RenderTargetView *view[4];
    for(int j=0;j<4;j++) if(FAILED(dev->CreateTexture2D(&desc,nullptr,&img[j])) || FAILED(dev->CreateRenderTargetView(img[j],nullptr,&view[j])))return 3;
    auto start=GetTickCount64();
    while(GetTickCount64()-start<12400){
        for(int j=0;j<4;j++) {
            float col[]={float(GetTickCount64()%95)/100,0.2f,0.3f,1};
            c->ClearRenderTargetView(view[j],col);
        }
        c->Flush();
        Sleep(120);
    }
    sample(a,"live");
    for(int j=0;j<4;j++){view[j]->Release();img[j]->Release();}
    c->Flush();Sleep(3000);sample(a,"after");
    a->Release();base->Release();gd->Release();dev->Release();c->Release();
    return 0;
}

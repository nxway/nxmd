using System;
using System.Runtime.InteropServices;
using System.ComponentModel;

public static class OpaqueCover {
    [StructLayout(LayoutKind.Sequential)] struct Wc {
        public uint style;
        public IntPtr procedure;
        public int classExtra,windowExtra;
        public IntPtr instance,icon,cursor,background,menu,name;
    }
    [StructLayout(LayoutKind.Sequential)] struct Point {public int x,y;}
    [DllImport("kernel32",CharSet=CharSet.Unicode)] static extern IntPtr GetModuleHandle(string name);
    [DllImport("kernel32",ExactSpelling=true)] static extern IntPtr GetProcAddress(IntPtr m,string symbol);
    [DllImport("user32",SetLastError=true)] static extern ushort RegisterClassW(ref Wc c);
    [DllImport("user32",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr CreateWindowExW(uint ex,string name,string text,uint style,int x,int y,int w,int h,IntPtr parent,IntPtr menu,IntPtr instance,IntPtr param);
    [DllImport("user32")] static extern bool UpdateWindow(IntPtr hwnd);
    [DllImport("user32")] public static extern bool DestroyWindow(IntPtr hwnd);
    [DllImport("user32")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32")] static extern IntPtr WindowFromPoint(Point p);
    [DllImport("user32")] static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32")] static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
    [DllImport("gdi32")] static extern IntPtr GetStockObject(int which);
    [DllImport("gdi32")] static extern uint GetPixel(IntPtr dc,int x,int y);
    [DllImport("dwmapi")] static extern int DwmGetWindowAttribute(IntPtr h,int id,out int result,int size);
    [DllImport("user32",SetLastError=true)] static extern bool SetLayeredWindowAttributes(IntPtr h,uint key,byte alpha,uint flags);
    const string Name="NxOpaqueProof";
    static ushort registration;
    public static IntPtr Open(int x,int y,int width,int height,bool transparent=false) {
        IntPtr instance=GetModuleHandle(null);
        if(registration==0){
            var klass=new Wc {procedure=GetProcAddress(GetModuleHandle("user32.dll"),"DefWindowProcW"),instance=instance,background=GetStockObject(4),name=Marshal.StringToHGlobalUni(Name)};
            try {
                if(klass.procedure==IntPtr.Zero || klass.background==IntPtr.Zero) throw new Exception("incomplete cover");
                registration=RegisterClassW(ref klass);
                if(registration==0) throw new Win32Exception();
            } finally {Marshal.FreeHGlobal(klass.name);}
        }
        // Topmost plain popup using the stock opaque black brush. No layering.
        IntPtr h=CreateWindowExW(transparent?0x80008u:8u,Name,"",0x90000000,x,y,width,height,IntPtr.Zero,IntPtr.Zero,instance,IntPtr.Zero);
        if(h==IntPtr.Zero)throw new Win32Exception();
        if(transparent && !SetLayeredWindowAttributes(h,0,96,2)){
            int err=Marshal.GetLastWin32Error();DestroyWindow(h);throw new Win32Exception(err);
        }
        UpdateWindow(h);
        return h;
    }
    public static int Cloak(IntPtr h) {
        int n;
        return DwmGetWindowAttribute(h,14,out n,sizeof(int))==0 ? n : -1;
    }
    public static int Sample(IntPtr target,int x,int y,int width,int height,bool black) {
        int pass=0;
        var dc=GetDC(IntPtr.Zero);
        if(dc==IntPtr.Zero)throw new Exception("Missing screen DC");
        try {
            for(int j=0;j<3;j++)for(int i=0;i<3;i++){
                var p=new Point{x=x+1+(width-3)*i/2,y=y+1+(height-3)*j/2};
                if(WindowFromPoint(p)==target && (!black || GetPixel(dc,p.x,p.y)==0))pass++;
            }
        }finally{ ReleaseDC(IntPtr.Zero,dc);}
        return pass;
    }
}

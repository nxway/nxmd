using System;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Collections.Generic;
using Microsoft.Win32;

public static class S5Observation {
    [StructLayout(LayoutKind.Sequential)] public struct Point {public int x,y;}
    [StructLayout(LayoutKind.Sequential)] public struct Rect {public int l,t,r,b;}
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w,int how);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w,int x,int y,int width,int height,bool repaint);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref Point p);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,int data,UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr extra);
    [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr h,uint kind);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    delegate bool Callback(IntPtr window,IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(Callback callback,IntPtr data);

    public static bool OnlyWorkspace(IntPtr workspace,uint pid) {
        bool observed=false, other=false;
        if(!EnumWindows((window,data)=>{
            uint owner;
            GetWindowThreadProcessId(window,out owner);
            if(owner==pid && IsWindowVisible(window)) {
                if(window==workspace) observed=true;
                else other=true;
            }
            return true;
        },IntPtr.Zero)) throw new Exception("Window enumeration failed");
        return observed && !other && GetForegroundWindow()==workspace;
    }

    [DllImport("advapi32.dll",CharSet=CharSet.Unicode)]
    static extern int RegQueryValueEx(IntPtr key,string name,IntPtr reserved,out uint kind,
                                      [Out] byte[] bytes,ref uint length);
    [DllImport("advapi32.dll",CharSet=CharSet.Unicode)]
    static extern int RegQueryInfoKey(IntPtr key,IntPtr c,IntPtr cc,IntPtr r,IntPtr subkeys,IntPtr maxsubkey,
                    IntPtr maxclass,IntPtr values,IntPtr maxname,IntPtr maxvalue,IntPtr security,out long modified);

    // QUERY ONLY. Do not initialize absent keys or normalize types or values.
    public static object ObserveZone() {
        using(var key=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap",false)) {
            var values=new Dictionary<string,object>();
            long modified=0;
            if(key!=null && RegQueryInfoKey(key.Handle.DangerousGetHandle(),IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,
                IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,out modified)!=0)
                throw new Exception("ZoneMap timestamp unavailable");
            foreach(string name in new[]{"ProxyBypass","IntranetName","UNCAsIntranet","AutoDetect"}) {
                values[name]=null;
                if(key==null) continue;
                uint kind,length=0;
                int error=RegQueryValueEx(key.Handle.DangerousGetHandle(),name,IntPtr.Zero,out kind,null,ref length);
                if(error==2) continue;
                if(error!=0 || length>1048576) throw new Exception("ZoneMap query failed");
                var bytes=new byte[length];
                uint confirm;
                if(RegQueryValueEx(key.Handle.DangerousGetHandle(),name,IntPtr.Zero,out confirm,bytes,ref length)!=0 ||
                   confirm!=kind || length!=bytes.Length) throw new Exception("ZoneMap unstable query");
                values[name]=new {kind,length,sha256=Convert.ToHexString(SHA256.HashData(bytes))};
            }
            return new {present=key!=null,modified=modified.ToString(),values};
        }
    }
}

using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Mon {
    [DllImport("advapi32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    static extern uint ControlTraceW(ulong h,string name,[In,Out] byte[] properties,uint kind);
    // EVENT_TRACE_PROPERTIES on x64, with room for the two output names.
    // Called only for a logger this driver successfully started.
    public static uint[] Finish(string name){
        if(IntPtr.Size!=8)throw new PlatformNotSupportedException();
        byte[] p=new byte[65536];
        BitConverter.GetBytes(p.Length).CopyTo(p,0);
        uint rc=ControlTraceW(0,name,p,1);
        return new uint[]{rc,BitConverter.ToUInt32(p,88),BitConverter.ToUInt32(p,92),
                          BitConverter.ToUInt32(p,96),BitConverter.ToUInt32(p,100)};
    }
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, [Out] int[] rect);
    public static int Height(IntPtr h){var a=new int[4];if(!GetClientRect(h,a))throw new Exception();return a[3];}
}
public static class B08Text {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,StringBuilder p);
 delegate bool Visitor(IntPtr h, IntPtr u);
 [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Visitor cb, IntPtr arg);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder name,int n);
 public static IntPtr Button(IntPtr dialog, string label){
    var match=IntPtr.Zero;
    EnumChildWindows(dialog,(h,u)=>{
        var kind=new StringBuilder(128);
        GetClassName(h,kind,kind.Capacity);
        if(string.Equals(kind.ToString(),"Button",StringComparison.OrdinalIgnoreCase) && Caption(h).Replace("&","")==label){match=h;return false;}
        return true;
    },IntPtr.Zero);
    return match;
 }
 public static string Caption(IntPtr h){var b=new StringBuilder(512);if(h!=IntPtr.Zero) SendMessage(h,13,(IntPtr)512,b);return b.ToString();}
}

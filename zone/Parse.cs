using System;
using System.Runtime.InteropServices;
using System.IO;
public static class FolderParsing {
    [DllImport("shell32.dll",CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern int SHCreateItemFromParsingName(string path, IntPtr context, ref Guid iid, out IntPtr item);
    public static int Run(string path) {
        if(!Directory.Exists(path) || path.StartsWith(@"\\")) throw new ArgumentException();
        var id = new Guid("43826d1e-e718-42ee-bc55-a1e261c37bfe");
        IntPtr result;
        int hr=SHCreateItemFromParsingName(path,IntPtr.Zero,ref id,out result);
        if(hr<0)Marshal.ThrowExceptionForHR(hr);
        if(result==IntPtr.Zero) throw new InvalidOperationException();
        Marshal.Release(result);
        return hr;
    }
}

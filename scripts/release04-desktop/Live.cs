using System;
using System.IO;
using System.Text;
using System.Runtime.InteropServices;
public static class Live {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr handle);
    // Presence is a progress signal only. Final validation uses PID, operation,
    // successful result and exact path in the full export after capture ends.
    public static bool Seen(string path, string[] markers) {
        using (var f = File.Open(path,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete)) {
            long length = f.Length;
            if (length > 1024L*1024*1024) throw new InvalidDataException("Backing file exceeded 1 GiB");
            var buffer = new byte[1024*1024+1024];
            var found = new bool[markers.Length];
            int hits=0, carry=0;
            while (f.Position < length) {
                int n=f.Read(buffer,carry,(int)Math.Min(length-f.Position,1024*1024));
                if (n==0) break;
                n+=carry;
                string chunk=Encoding.ASCII.GetString(buffer,0,n);
                for (int i=0;i<markers.Length;i++) {
                    if (found[i]) continue;
                    string wide=Encoding.ASCII.GetString(Encoding.Unicode.GetBytes(markers[i]));
                    if (chunk.IndexOf(markers[i],StringComparison.Ordinal)>=0 ||
                        chunk.IndexOf(wide,StringComparison.Ordinal)>=0) {
                        found[i]=true;
                        if (++hits==markers.Length) return true;
                    }
                }
                carry=Math.Min(n,1024);
                Buffer.BlockCopy(buffer,n-carry,buffer,0,carry);
            }
            return false;
        }
    }
}

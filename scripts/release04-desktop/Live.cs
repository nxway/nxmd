using System;
using System.IO;
using System.Text;
using System.Runtime.InteropServices;
public static class Live {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr handle);
    // Validate the observed PML v9 x64 index before using the event count.
    // Unknown formats never fall back to counting just the exported records.
    public static uint EventCount(string path) {
        using (var file = new BinaryReader(File.OpenRead(path))) {
            var stream=file.BaseStream;
            if (stream.Length < 936 || stream.Length > 1024L*1024*1024 ||
                file.ReadUInt32()!=0x5F4C4D50 || file.ReadUInt32()!=9 || file.ReadUInt32()!=1)
                throw new InvalidDataException("Expected a complete x64 PML v9 file");
            stream.Position=0x234;
            uint n=file.ReadUInt32();
            stream.Position=0x240;
            long first=file.ReadInt64(), index=file.ReadInt64(), end=file.ReadInt64();
            if (n==0 || first!=936 || index<=first || end<=index || end>stream.Length ||
                end-index!=5L*n || n>(index-first)/84)
                throw new InvalidDataException("PML event count and index extent disagree");
            stream.Position=index;
            // Event order is not physical write order. Archived captures include
            // late-written records interleaved with earlier file offsets.
            var offsets=new uint[n];
            for (uint i=0;i<n;i++) {
                uint offset=file.ReadUInt32();
                int high=file.ReadByte();
                if (high!=0 || offset<first || offset>index-84)
                    throw new InvalidDataException("Invalid PML record offset");
                offsets[i]=offset;
            }
            Array.Sort(offsets);
            if (offsets[0]!=first) throw new InvalidDataException("Missing first PML record");
            for (int i=1;i<offsets.Length;i++)
                if (offsets[i]-offsets[i-1]<84)
                    throw new InvalidDataException("Overlapping PML records");
            return n;
        }
    }

    // Validate the same export consumed by Import-Csv. Count quoted records,
    // including escaped quotes and embedded newlines, independently of PowerShell.
    public static void CheckCsv(string path, uint expected) {
        using (var input=new StreamReader(path,new UTF8Encoding(false,true),false)) {
            string header=input.ReadLine();
            if (header==null || header.TrimStart('\uFEFF')!=
                "\"Time of Day\",\"Process Name\",\"PID\",\"Operation\",\"Path\",\"Result\",\"Detail\"")
                throw new InvalidDataException("Unsupported Procmon CSV columns or encoding");
            uint count=0;
            int fields=0, c;
            while ((c=input.Read())!=-1) {
                if (c!='"') throw new InvalidDataException("Expected quoted field");
                for (;;) {
                    c=input.Read();
                    if (c<0 || c==0) throw new InvalidDataException("Truncated or malformed CSV");
                    if (c!='"') continue;
                    if (input.Peek()!='"') break;
                    input.Read();
                }
                fields++;
                c=input.Read();
                if (c==',') {
                    if (fields>=7) throw new InvalidDataException("Unexpected CSV column");
                    continue;
                }
                if (c=='\r') c=input.Read();
                if ((c!='\n' && c!=-1) || fields!=7) throw new InvalidDataException("Invalid CSV row");
                count++;
                fields=0;
            }
            if (fields!=0 || count!=expected) throw new InvalidDataException("PML and CSV counts differ");
        }
    }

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

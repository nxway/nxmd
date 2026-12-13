using System;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

// Short-lived, PID-restricted registry event witness. No unrestricted fallback.
public sealed class ZoneWitness {
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    struct Properties {
        public uint Size,ProviderId;
        public ulong HistoricalContext,TimeStamp;
        public Guid Id;
        public uint Context,Flags;
        public uint BufferSize,Min,Max,FileLimit,Mode,Flush,Enable,Age;
        public uint Count,Free,Lost,Written,LogLost,RealtimeLost;
        public IntPtr Thread;
        public uint FileOffset,NameOffset;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst=256)] public string Name;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst=1024)] public string File;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Filter {
        public ulong Pointer;
        public uint Size, Type;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Parameters {
        public uint Version,Property,Flags;
        public Guid Source;
        public IntPtr Filters;
        public uint Count;
    }
    [DllImport("advapi32.dll",CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern uint StartTraceW(out ulong h,string name,ref Properties p);
    [DllImport("advapi32.dll",CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern uint ControlTraceW(ulong h,string name,ref Properties p,uint op);
    [DllImport("advapi32.dll",ExactSpelling=true)]
    static extern uint EnableTraceEx2(ulong h,ref Guid provider,uint code,byte level,ulong any,ulong all,
                                     uint timeout,ref Parameters p);
    [DllImport("advapi32.dll",ExactSpelling=true)]
    static extern int RegQueryInfoKeyW(SafeRegistryHandle key,IntPtr a,IntPtr b,IntPtr c,IntPtr d,IntPtr e,
        IntPtr f,IntPtr g,IntPtr h,IntPtr i,IntPtr j,out long last);
    public static long Last(SafeRegistryHandle key) {
        long t;
        var z=IntPtr.Zero;
        int code=RegQueryInfoKeyW(key,z,z,z,z,z,z,z,z,z,z,out t);
        if(code!=0) throw new Exception("RegQueryInfoKeyW "+code);
        return t;
    }
    Properties props;
    ulong trace;
    public static string Sizes() {
        return Marshal.SizeOf<Properties>()+"/"+Marshal.OffsetOf<Properties>("Name")+"/"+
            Marshal.SizeOf<Parameters>()+"/"+Marshal.SizeOf<Filter>();
    }
    public void Start(string file, int pid) {
        if (Sizes()!="2680/120/48/16" || pid<=0 || file.Length>1000) throw new Exception("ABI "+Sizes());
        props=new Properties {Size=(uint)Marshal.SizeOf<Properties>(),Flags=0x20000,Context=1,
            BufferSize=64,Min=8,Max=32,FileLimit=16,Mode=1,Flush=1,
            FileOffset=(uint)Marshal.OffsetOf<Properties>("File").ToInt32(), NameOffset=120,
            Name="NxmdZone-"+Guid.NewGuid().ToString("N"),File=file};
        uint code=StartTraceW(out trace,props.Name,ref props);
        if(code!=0){trace=0;throw new Exception("StartTrace "+code);}
        var block=Marshal.AllocHGlobal(48);
        try {
            var process=IntPtr.Add(block,32);
            var events=IntPtr.Add(block,36);
            Marshal.WriteInt32(process,pid);
            Marshal.Copy(new byte[]{1,0,4,0,1,0,2,0,5,0,13,0},0,events,12);
            Marshal.StructureToPtr(new Filter{Pointer=(ulong)process.ToInt64(),Size=4,Type=0x80000004},block,false);
            Marshal.StructureToPtr(new Filter{Pointer=(ulong)events.ToInt64(),Size=12,Type=0x80000200},IntPtr.Add(block,16),false);
            var opt=new Parameters{Version=2,Filters=block,Count=2};
            var provider=new Guid("70eb4f03-c1de-4f73-a051-33d13d5413bd");
            code=EnableTraceEx2(trace,ref provider,1,5,ulong.MaxValue,0,5000,ref opt);
            if(code!=0)throw new Exception("EnableTraceEx2 "+code);
        } finally { Marshal.FreeHGlobal(block); }
    }
    public uint[] Stop() {
        if(trace==0) return null;
        props.FileOffset=0;
        uint code=ControlTraceW(trace,null,ref props,1);
        trace=0;
        if(code!=0)throw new Exception("ControlTrace "+code);
        return new uint[]{props.Lost,props.LogLost,props.RealtimeLost,props.Written};
    }
}

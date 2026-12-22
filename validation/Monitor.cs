// Read-only monitor runs on a separate thread in pwsh, not in nxmd.
using System;
using System.IO;
using System.Globalization;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
public class IndependentMonitor {
    [StructLayout(LayoutKind.Sequential)] struct IOStats {
        public ulong r, w, other, rb, wb, otherb;
    }
    [StructLayout(LayoutKind.Sequential)] struct Memory {
        public uint cb, faults;
        public ulong peakWS, ws, q1,q2,q3,q4,commit,peakCommit, privateBytes, privateWS;
        public ulong sharedCommit;
    }
    [StructLayout(LayoutKind.Sequential)] struct Machine {
        public uint cb;
        public ulong committed,limit,peak,ram,available,cache,k1,k2,k3,page;
        public uint handles,processes,threads;
    }
    [DllImport("kernel32.dll")] static extern bool GetProcessIoCounters(IntPtr h, out IOStats s);
    [DllImport("psapi.dll")] static extern bool GetPerformanceInfo(ref Machine x,int size);
    [DllImport("psapi.dll")] static extern bool GetProcessMemoryInfo(IntPtr h,ref Memory z,uint size);
    [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr h,int which);
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
    public volatile string Phase="launch";
    public volatile string Error;
    public volatile bool Done;
    public long Epoch;
    public long Freq=Stopwatch.Frequency;
    public long OriginUtc;
    readonly Thread worker;
    public IndependentMonitor(int pid, string file, string exe){
        Epoch=Stopwatch.GetTimestamp();
        OriginUtc=DateTime.UtcNow.Ticks;
        worker=new Thread(()=> {
            Thread.CurrentThread.CurrentCulture=CultureInfo.InvariantCulture;
            try {
                using var p=Process.GetProcessById(pid);
                // Process.Start can return before the module list is populated.
                // Keep identity checks on both the owner and observer threads.
                var pending=Stopwatch.StartNew();
                var module=p.MainModule;
                while(module==null && pending.ElapsedMilliseconds<2000 && !p.HasExited) {
                    Thread.Sleep(10);
                    p.Refresh();
                    module=p.MainModule;
                }
                if(module==null)throw new Exception("Main image unavailable");
                if(!String.Equals(module.FileName,exe,StringComparison.OrdinalIgnoreCase))throw new Exception("Path mismatch");
                using var fp=new FileStream(file,FileMode.CreateNew,FileAccess.Write,FileShare.Read);
                using var sw=new StreamWriter(fp){AutoFlush=true};
                sw.WriteLine("ticks,phase,pid,foreground,private,ws,ws_peak,private_ws,cpu_ticks,handles,threads,user,gdi,read,write,readops,writeops,other,avail,commit_percent,sample_ms");
                IntPtr h=p.Handle;
                var gen=new Machine();gen.cb=(uint)Marshal.SizeOf<Machine>();
                while(!Done){
                    long begin=Stopwatch.GetTimestamp();
                    var label=Phase;
                    p.Refresh();
                    if(p.HasExited)break;
                    var m=new Memory();m.cb=(uint)Marshal.SizeOf<Memory>();
                    if(!GetPerformanceInfo(ref gen,(int)gen.cb))throw new Exception("host memory query");
                    long pws=-1;
                    if(GetProcessMemoryInfo(h,ref m,m.cb) && m.privateWS>0 && m.privateWS<=m.ws)pws=(long)m.privateWS;
                    GetWindowThreadProcessId(GetForegroundWindow(),out var foreground);
                    if(!GetProcessIoCounters(h,out var io)){
                        if(p.HasExited)break;
                        throw new Exception("IO counters");
                    }
                    var mt=gen.available*gen.page;
                    double commit=100.0*gen.committed/gen.limit;
                    object[] values;
                    try{
                        values=new object[]{begin,label,pid,foreground,p.PrivateMemorySize64,p.WorkingSet64,p.PeakWorkingSet64,pws,p.TotalProcessorTime.Ticks,p.HandleCount,p.Threads.Count,GetGuiResources(h,1),GetGuiResources(h,0),io.rb,io.wb,io.r,io.w,io.otherb,mt,commit,(Stopwatch.GetTimestamp()-begin)*1000.0/Freq};
                    }catch{if(p.HasExited)break;throw;}
                    sw.WriteLine(String.Join(",",values));
                    if(mt<1073741824 || commit>85 || new DriveInfo(Path.GetPathRoot(file)).AvailableFreeSpace<2147483648L) throw new Exception("bounded safety stop");
                    var elapsed=(Stopwatch.GetTimestamp()-begin)*1000.0/Freq;
                    Thread.Sleep(Math.Max(1,100-(int)elapsed));
                }
            }catch(Exception e){Error=e.ToString();}
        }){IsBackground=true};
        worker.Start();
    }
    public void Finish(){
        Done=true;
        if(!worker.Join(4000))throw new Exception("Sampler did not drain");
        if(Error!=null)throw new Exception(Error);
    }
}

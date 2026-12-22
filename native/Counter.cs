using System;
using System.IO;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Globalization;
using System.Collections.Generic;
public class PostCounter {
 [DllImport("kernel32")] static extern bool GetProcessIoCounters(IntPtr p,[Out] ulong[] io);
 [DllImport("user32")] static extern int GetGuiResources(IntPtr p,int t);
 [DllImport("user32")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32")] static extern bool IsIconic(IntPtr h);
 [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
 delegate bool Each(IntPtr h,IntPtr q);
 [DllImport("user32")] static extern bool EnumWindows(Each f,IntPtr q);
 [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 [DllImport("ntdll")] static extern int NtQuerySystemInformation(int code,IntPtr ptr,int len,out int written);
 public string state="startup";
 public volatile bool stop=false;
 public string err;
 public int samples;
 public int step;
 public PostCounter(int pid,string path,int interval) {
    step=interval;
    new Thread(()=>Run(pid,path)){IsBackground=true}.Start();
 }
 void Run(int pid,string path){
    Thread.CurrentThread.CurrentCulture=CultureInfo.InvariantCulture;
    IntPtr buf=Marshal.AllocHGlobal(8388608);
    try {
      using var p=Process.GetProcessById(pid);
      using var output=new StreamWriter(path,false);
      output.AutoFlush=true;
      output.WriteLine("utc,phase,pid,private,ws,peakws,virtual,privatews,peakcommit,threads,handles,user,gdi,cpu_ms,read_op,write_op,read_bytes,write_bytes,other_bytes,ctx_alive,windows,visible,foreground,minimized,observer_cpu_ms,cost_ms");
      using var me=Process.GetCurrentProcess();
      var time=Stopwatch.StartNew();
      while(!stop && !p.HasExited){
        long start=time.ElapsedMilliseconds;
        p.Refresh();
        var a=new ulong[6]; if(!GetProcessIoCounters(p.Handle,a))throw new Exception("io");
        long privateWs=-1,ctx=-1;
        // x64 SYSTEM_PROCESS_INFORMATION, followed by its 80-byte thread records.
        if(IntPtr.Size==8 && NtQuerySystemInformation(5,buf,8388608,out int n)==0){
          for(int i=0;i+256<=n;){
            if(Marshal.ReadInt64(buf,i+80)==pid){
              privateWs=Marshal.ReadInt64(buf,i+8);
              int count=Marshal.ReadInt32(buf,i+4);
              if(count>=0 && count<=2048 && i+256+count*80<=n){
                ctx=0;
                for(int j=0;j<count;j++){
                  int t=i+256+j*80;
                  if(Marshal.ReadInt64(buf,t+40)!=pid){ctx=-1;break;}
                  ctx+=(uint)Marshal.ReadInt32(buf,t+64);
                }
              }
              break;
            }
            int next=Marshal.ReadInt32(buf,i); if(next<256)break; i+=next;
          }
        }
        int windows=0,visible=0,mini=0;
        EnumWindows((h,u)=>{GetWindowThreadProcessId(h,out uint k); if(k==pid){windows++; if(IsWindowVisible(h)){visible++; if(IsIconic(h))mini++;}} return true;},IntPtr.Zero);
        GetWindowThreadProcessId(GetForegroundWindow(),out uint front);
        output.WriteLine(string.Join(",",DateTime.UtcNow.ToString("o"),state,pid,p.PrivateMemorySize64,p.WorkingSet64,p.PeakWorkingSet64,p.VirtualMemorySize64,privateWs,p.PeakPagedMemorySize64,p.Threads.Count,p.HandleCount,GetGuiResources(p.Handle,1),GetGuiResources(p.Handle,0),p.TotalProcessorTime.TotalMilliseconds,a[0],a[1],a[3],a[4],a[5],ctx,windows,visible,front==pid?1:0,mini,me.TotalProcessorTime.TotalMilliseconds,time.ElapsedMilliseconds-start));
        samples++;
        if(p.PrivateMemorySize64>2200000000L) {err="resource safety threshold";break;}
        Thread.Sleep(step);
      }
    } catch(Exception e){err=e.Message;} finally{Marshal.FreeHGlobal(buf);}
 }
}

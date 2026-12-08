using System;
using System.IO;
using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Threading;
public static class MemWatch {
 [StructLayout(LayoutKind.Sequential)] struct MBI { public IntPtr address, allocation; public uint protection; public ushort partition; public UIntPtr bytes; public uint state, protect, type; }
 [DllImport("kernel32.dll")] static extern UIntPtr VirtualQueryEx(IntPtr process,IntPtr address,out MBI info,UIntPtr size);
 static Thread thread;
 static volatile bool done;
 public static void Start(Process p,string path) {
  done=false;
  thread=new Thread(()=>{using(var w=new StreamWriter(path)){w.WriteLine("utc,tick,private,working,virtual,peak_working,handles,threads");
   while(!done && !p.HasExited){try{p.Refresh(); w.WriteLine(string.Join(",",DateTime.UtcNow.ToString("o"),Environment.TickCount64,p.PrivateMemorySize64,p.WorkingSet64,p.VirtualMemorySize64,p.PeakWorkingSet64,p.HandleCount,p.Threads.Count));}catch(InvalidOperationException){break;} Thread.Sleep(10);}
  }});thread.IsBackground=true;thread.Start();
 }
 public static void Finish(){done=true;if(thread!=null)thread.Join();}
 public static long[] Regions(Process p) {
  long addr=0; long[] totals=new long[4]; MBI m;
  using(var view=Process.GetProcessById(p.Id)){
   while(VirtualQueryEx(view.Handle,new IntPtr(addr),out m,(UIntPtr)Marshal.SizeOf(typeof(MBI))).ToUInt64()!=0){
    long n=(long)m.bytes.ToUInt64(); long next=m.address.ToInt64()+n; if(next<=addr)break;
    if(m.state==0x2000)totals[0]+=n;
    if(m.state==0x1000){if(m.type==0x20000)totals[1]+=n;else if(m.type==0x40000)totals[2]+=n;else if(m.type==0x1000000)totals[3]+=n;}
    addr=next;
   }
  }return totals;
 }
}

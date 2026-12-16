using System;
using System.IO;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Collections.Concurrent;
using System.Text;
using System.Linq;

public sealed class Resource : IDisposable {
 [DllImport(@"DLLPATH")] static extern int scan(uint pid,[Out] uint[] ids,int size);
 [DllImport("kernel32.dll")] static extern void GetSystemTimePreciseAsFileTime(out long utc);
 [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr hProcess,uint flags);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr w);
 readonly Process proc;
 readonly Process monitor=Process.GetCurrentProcess();
 readonly Thread worker;
 readonly string report;
 readonly ConcurrentQueue<string> queue=new ConcurrentQueue<string>();
 volatile bool stop;
 public static long Now(){ GetSystemTimePreciseAsFileTime(out var n);return n; }
 public Resource(int id,IntPtr hwnd,string path){
   proc=Process.GetProcessById(id);
   GetWindowThreadProcessId(hwnd,out uint process);
   if(proc.Id!=process||proc.HasExited||IntPtr.Size!=8)throw new IOException("wrong target");
   report=path;
   foreach(var x in Process.GetProcesses()){
     if(x.Id!=id && (x.Id&65535)==(id&65535))throw new IOException("ambiguous low PID");
     x.Dispose();
   }
   File.WriteAllText(path+".id",id+","+proc.StartTime.ToUniversalTime().ToString("O")+","+hwnd+","+GetDpiForWindow(hwnd)+","+monitor.Id+","+proc.MainModule.FileName);
   File.WriteAllText(path+".csv","begin,end,stage,gdi,again,user,handles,threads,private,observer_gdi,scan_count,ids\n");
   worker=new Thread(SampleLoop);worker.IsBackground=true;worker.Start();
 }
 void SampleLoop(){
   while(!stop){
     long t=Now();
     queue.Enqueue(t+","+GetGuiResources(proc.Handle,0)+","+GetGuiResources(proc.Handle,1));
     Thread.Sleep(10);
   }
 }
 public void Mark(string label){
   long start=Now();
   var g=GetGuiResources(proc.Handle,0);
   var ids=new uint[4096];
   int count=scan((uint)proc.Id,ids,ids.Length);
   var after=GetGuiResources(proc.Handle,0);
   var user=GetGuiResources(proc.Handle,1);
   long end=Now();
   proc.Refresh();
   if(g>2500||user>2500||proc.HasExited)throw new InvalidOperationException("target unavailable or GUI guard");
   string data=String.Join(" ",ids.Take(Math.Max(0,count)).Select(v=>v.ToString("x8")));
   File.AppendAllText(report+".csv",String.Join(",",start,end,label,g,after,user,proc.HandleCount,proc.Threads.Count,proc.PrivateMemorySize64,GetGuiResources(monitor.Handle,0),count,data)+"\n");
 }
 public void Dispose(){
  stop=true;worker.Join();File.WriteAllLines(report+".pulse",queue.ToArray());
  proc.Dispose();monitor.Dispose();
 }
}

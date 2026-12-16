using System;
using System.IO;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Collections.Concurrent;

// WM_NULL measures main HWND message dispatch independently of catalog and
// persistence. It is not presentation evidence. The keyboard control has its
// own first-write, second-write and screen oracles.
public sealed class SwitchClock : IDisposable {
 [DllImport("kernel32.dll")] static extern void GetSystemTimePreciseAsFileTime(out long utc);
 [DllImport("user32.dll",SetLastError=true)] static extern IntPtr SendMessageTimeout(IntPtr w,uint m,UIntPtr a,IntPtr p,uint flags,uint timeout,out UIntPtr result);
 [DllImport("user32.dll",SetLastError=true)] static extern uint SendInput(uint count, INPUT[] keys, int bytes);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr w);
 [StructLayout(LayoutKind.Explicit,Size=40)]
 struct INPUT {
    [FieldOffset(0)] public uint type;
    [FieldOffset(8)] public ushort virtualKey;
    [FieldOffset(12)] public uint flags;
 }
 readonly IntPtr h;
 readonly string report;
 readonly ConcurrentQueue<string> queue=new ConcurrentQueue<string>();
 readonly Thread th;
 readonly FileSystemWatcher watch;
 volatile bool stop;
 volatile bool failed;
 int count;
 public static long Now(){ GetSystemTimePreciseAsFileTime(out var n);return n; }
 public int Count{ get{if(failed)throw new IOException("Session directory observer failure");return Volatile.Read(ref count);} }
 public void Mark(string what) {queue.Enqueue(Now()+","+Stopwatch.GetTimestamp()+","+what);}
 public SwitchClock(IntPtr h,string session,string report){
    if(IntPtr.Size!=8)throw new InvalidOperationException();
    this.h=h;this.report=report;
    Mark("start,"+h.ToInt64()+","+Stopwatch.Frequency);
    watch=new FileSystemWatcher(Path.GetDirectoryName(session),Path.GetFileName(session));
    watch.NotifyFilter=NotifyFilters.FileName;
    watch.Renamed+=(s,e)=>{if(string.Equals(e.FullPath,session,StringComparison.OrdinalIgnoreCase)){
        Mark("published");Interlocked.Increment(ref count);
    }};
    watch.Error+=(s,e)=>failed=true;
    watch.EnableRaisingEvents=true;
    th=new Thread(Ping);th.IsBackground=true;th.Start();
 }
 void Ping(){
    while(!stop){
       var start=Now();var ticks=Stopwatch.GetTimestamp();
       bool ok=SendMessageTimeout(h,0,UIntPtr.Zero,IntPtr.Zero,1,125,out var result)!=IntPtr.Zero;
       int code=ok?0:Marshal.GetLastWin32Error();
       var end=Now();var finish=Stopwatch.GetTimestamp();
       queue.Enqueue(start+","+ticks+",pulse,"+end+","+finish+","+(ok?1:0)+","+code);
       Thread.Sleep(35);
    }
 }
 public void SendShortcut(){
    if(GetForegroundWindow()!=h || !IsWindowEnabled(h))throw new InvalidOperationException("No focus at shortcut");
    ushort[] v={0x11,0x10,0x4c,0x4c,0x10,0x11};
    var keys=Array.ConvertAll(v,x=>new INPUT{type=1,virtualKey=x});
    for(int i=3;i<6;i++)keys[i].flags=2;
    Mark("send");
    var inserted=SendInput(6,keys,40);
    Mark("queued,"+inserted);
    if(inserted!=6)throw new InvalidOperationException("Incomplete native keyboard packet");
 }
 public void Dispose(){
    stop=true;watch.Dispose();th.Join();
    Mark("end");
    File.WriteAllLines(report,queue.ToArray());
    if(failed)throw new IOException("Session directory observer failure");
 }
}

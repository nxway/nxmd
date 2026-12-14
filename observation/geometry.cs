// Native probes are external to NXMD. No session reads on geometry events.
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Threading;
using System.Collections.Concurrent;

public static class Wnd {
  [StructLayout(LayoutKind.Sequential)] public struct Rect {
    public int Left,Top,Right,Bottom;
    public int Width { get {return Right-Left;} }
    public int Height { get {return Bottom-Top;} }
  }
  [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)] public struct Monitor {
    public int Size;
    public Rect Screen, Work;
    public int Flags;
    [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string Name;
  }
  [StructLayout(LayoutKind.Sequential)] public struct State {
    public int Size,Flags,Show,MinX,MinY,MaxX,MaxY;
    public Rect Normal;
  }
  [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
  [DllImport("user32.dll")] public static extern int GetDpiForWindow(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern bool GetWindowPlacement(IntPtr hwnd,ref State placement);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd,out Rect rect);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr hwnd,int flag);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern bool GetMonitorInfo(IntPtr mon, ref Monitor data);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr hwnd,IntPtr after,int x,int y,int w,int h,uint flags);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr hwnd,uint msg,IntPtr wp, IntPtr lp,uint flags, uint timeout, out IntPtr val);

  public static Rect Bounds(IntPtr h){ Rect r; if(!GetWindowRect(h,out r))throw new Exception("No bounds");return r; }
  public static Monitor Display(IntPtr h){
    Monitor m=new Monitor(); m.Size=Marshal.SizeOf(m);
    if(!GetMonitorInfo(MonitorFromWindow(h,2),ref m)) throw new Exception("Missing monitor");
    return m;
  }
  public static State Placement(IntPtr h){
    State s=new State();s.Size=Marshal.SizeOf(s);
    if(!GetWindowPlacement(h,ref s))throw new Exception("No placement");
    return s;
  }
  public static double[] Move(IntPtr h,int x,int y,int w,int height){
    Stopwatch sw=Stopwatch.StartNew();
    if(!SetWindowPos(h,IntPtr.Zero,x,y,w,height,0x14))throw new Exception("Move failed");
    double ms=sw.Elapsed.TotalMilliseconds;
    IntPtr result;
    if(SendMessageTimeout(h,0,IntPtr.Zero,IntPtr.Zero,2,5000,out result)==IntPtr.Zero) throw new Exception("UI thread probe failed");
    return new double[]{ms,sw.Elapsed.TotalMilliseconds-ms};
  }
}

// Count successful publication by observed destination renames. No open handle
// to the destination during replacement. File identity and bytes checked separately.
public sealed class Renames: IDisposable {
  readonly FileSystemWatcher watch;
  public readonly Stopwatch Clock=Stopwatch.StartNew();
  readonly ConcurrentQueue<double> times=new ConcurrentQueue<double>();
  int failed;
  public Renames(string path) {
    watch=new FileSystemWatcher(Path.GetDirectoryName(path),Path.GetFileName(path));
    watch.NotifyFilter=NotifyFilters.FileName;
    watch.Renamed+=(s,e)=>{if(String.Equals(e.FullPath,path,StringComparison.OrdinalIgnoreCase)) times.Enqueue(Clock.Elapsed.TotalMilliseconds);};
    watch.Error+=(s,e)=>Interlocked.Exchange(ref failed,1);
    watch.EnableRaisingEvents=true;
  }
  public double[] Read(){
    if(Volatile.Read(ref failed)!=0) throw new IOException("Session observer lost events");
    return times.ToArray();
  }
  public void Dispose(){watch.Dispose();}
}

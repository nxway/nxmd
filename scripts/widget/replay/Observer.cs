using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Text;

public static class ReplayObserver {
    [DllImport("user32.dll")] static extern uint GetClipboardSequenceNumber();
    [DllImport("user32.dll")] static extern IntPtr GetClipboardOwner();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid, ref Gui info);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int l,t,r,b; }
    [StructLayout(LayoutKind.Sequential)] struct Gui {
        public uint size, flags; public IntPtr active,focus,capture,menu,move,caret; public Rect rect;
    }
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd,StringBuilder name,int limit);
    public static string FocusClass(IntPtr focus) {
        var s=new StringBuilder(256); GetClassName(focus,s,s.Capacity);return s.ToString();
    }
    public static long[] Window(IntPtr h) {
        uint pid;
        var tid=GetWindowThreadProcessId(h,out pid);
        var gui=new Gui { size=(uint)Marshal.SizeOf(typeof(Gui)) }; Rect rect;
        if(!GetGUIThreadInfo(tid,ref gui) || !GetClientRect(h,out rect))
            throw new InvalidOperationException("Window state unavailable");
        uint focusPid; GetWindowThreadProcessId(gui.focus,out focusPid);
        return new long[]{GetDpiForWindow(h),rect.r-rect.l,rect.b-rect.t,
            gui.active==h ? 1:0,gui.focus==h ? 1:0,gui.focus.ToInt64(),pid,focusPid};
    }
    public class Sample {
        public string kind {get;set;} public long begin {get;set;} public long end {get;set;}
        public uint seq {get;set;} public uint owner {get;set;}
    }
    static readonly object gate=new object();
    static readonly List<Sample> rows=new List<Sample>();
    static volatile bool running;
    static Thread worker;
    static readonly AutoResetEvent ready=new AutoResetEvent(false);
    public static long Frequency {get {return Stopwatch.Frequency;}}
    static void SampleNow(string kind) {
        var begin=Stopwatch.GetTimestamp();
        var seq=GetClipboardSequenceNumber();
        var end=Stopwatch.GetTimestamp();
        uint owner; GetWindowThreadProcessId(GetClipboardOwner(),out owner);
        lock(gate) { rows.Add(new Sample{kind=kind,begin=begin,end=end,seq=seq,owner=owner}); }
    }
    public static void Mark(string label) { SampleNow(label); }
    public static void Start() {
        lock(gate) rows.Clear();
        running=true;
        worker=new Thread(()=>{SampleNow("sample"); ready.Set(); while(running){Thread.Sleep(1);SampleNow("sample");}});
        worker.IsBackground=true;worker.Start();
        if(!ready.WaitOne(2000))throw new TimeoutException("Sequence sampler failed to start");
    }
    public static Sample[] Finish() {
        running=false;
        if(!worker.Join(2000))throw new TimeoutException("Sequence sampler failed to stop");
        lock(gate)return rows.ToArray();
    }
}

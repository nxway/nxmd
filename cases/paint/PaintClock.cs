// Compiled in the diagnostic host alongside the pinned SelectionQA implementation.
public sealed class PaintClock : IDisposable {
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
    [DllImport("user32.dll")] static extern IntPtr GetClipboardOwner();
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref Point p);
    public static long Now() { return Stopwatch.GetTimestamp(); }
    public static long Hz { get { return Stopwatch.Frequency; } }

    sealed class Sample {
        public Bitmap Image;
        public long Start, End, Foreground;
    }
    readonly List<Sample> frames = new List<Sample>();
    readonly List<string> changes = new List<string>();
    readonly Thread clock, camera;
    readonly IntPtr window;
    readonly Point origin;
    readonly int screenWidth, screenHeight;
    readonly Rectangle region;
    volatile bool stop;
    string clockError, cameraError;
    public PaintClock(IntPtr h, int width, int height, bool continuous) {
        window=h; screenWidth=width; screenHeight=height;
        var point=new Point();
        if (!ClientToScreen(h, ref point)) throw new InvalidOperationException("ClientToScreen failed");
        origin=point;
        region=Rectangle.Intersect(new Rectangle(0,0,width,height),new Rectangle(point.X+263,point.Y+52,575,438));
        if(region.Width==0 || region.Height==0) throw new InvalidOperationException("Selection region is offscreen");
        clock=new Thread(ReadClipboardSequence) { IsBackground=true };
        camera=continuous ? new Thread(ReadFrames) { IsBackground=true } : null;
        clock.Start();
        if(camera!=null) camera.Start();
    }
    void ReadClipboardSequence() {
        try {
            long deadline=Now()+Hz*24, previousStart=0;
            uint last=0;
            while(!stop && Now()<deadline) {
                long start=Now(); uint seq=GetClipboardSequenceNumber(); long end=Now();
                if(previousStart==0 || seq!=last) {
                    var owner=GetClipboardOwner(); uint pid; GetWindowThreadProcessId(owner,out pid);
                    changes.Add(previousStart+","+start+","+end+","+seq+","+owner.ToInt64()+","+pid);
                }
                last=seq; previousStart=start;
                Thread.Sleep(1);
            }
        } catch(Exception e) {clockError=e.ToString();}
    }
    void ReadFrames() {
        try {
            long deadline=Now()+3*Hz;
            while(!stop && frames.Count<144 && Now()<deadline) {
                var image=new Bitmap(region.Width,region.Height);
                try {
                    using(var g=Graphics.FromImage(image)) {
                        long f=GetForegroundWindow().ToInt64();
                        long start=Now();
                        g.CopyFromScreen(region.Location,Point.Empty,region.Size);
                        frames.Add(new Sample{Image=image,Start=start,End=Now(),Foreground=f});
                    }
                } catch {image.Dispose(); throw;}
                Thread.Sleep(10);
            }
        } catch(Exception e) {cameraError=e.ToString();}
    }
    public void Finish(string directory) {
        stop=true;
        clock.Join();
        if(camera!=null) camera.Join();
        File.WriteAllLines(Path.Combine(directory,"clipboard.csv"),new[]{"previous_start,start,end,seq,owner,owner_pid"}.Concat(changes));
        File.WriteAllText(Path.Combine(directory,"region.csv"),"x,y,width,height,client_x,client_y\n"+region.X+","+region.Y+","+region.Width+","+region.Height+","+origin.X+","+origin.Y);
        var lines=new List<string>{"index,start,end,foreground,bands,left,right,row,observation"};
        for(int i=0;i<frames.Count;i++) {
            var frame=frames[i]; string observation="pass"; int[] values={-1,-1,-1,0};
            using(var desktop=new Bitmap(screenWidth,screenHeight)) {
                using(var g=Graphics.FromImage(desktop)) g.DrawImageUnscaled(frame.Image,region.Location);
                try {values=SelectionQA.Bands(desktop,window,850,false);}
                catch(Exception e){observation=e.Message.Replace(',', ';');}
            }
            lines.Add(i+","+frame.Start+","+frame.End+","+frame.Foreground+","+values[3]+","+values[0]+","+values[1]+","+values[2]+","+observation);
            frame.Image.Save(Path.Combine(directory,"region-"+i.ToString("D3")+".png"),System.Drawing.Imaging.ImageFormat.Png);
        }
        File.WriteAllLines(Path.Combine(directory,"frames.csv"),lines);
        if(cameraError!=null || clockError!=null) throw new Exception("Observer failure: "+cameraError+" "+clockError);
    }
    public void Dispose() {
        stop=true; clock.Join(); if(camera!=null)camera.Join();
        foreach(var frame in frames) frame.Image.Dispose();
        frames.Clear();
    }
}

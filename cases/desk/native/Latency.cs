using System;
using System.Drawing;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Collections.Generic;
// Input-to-visible witness using fixed foreground client samples.
// No full-white or stalled trial can silently count as a presentation.
public sealed class ROI : IDisposable{
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  readonly IntPtr h;
  readonly Bitmap b;
  readonly Graphics g;
  readonly int x,y;
  readonly int[] pixels;
  public int white=0, captures=0, last;
  public ROI(IntPtr hwnd,int x,int y,int w,int ht){
     this.h=hwnd;this.x=x;this.y=y;b=new Bitmap(w,ht);g=Graphics.FromImage(b);pixels=new int[w*ht];
  }
  void Read(){
    if(GetForegroundWindow()!=h)throw new Exception("Foreground changed");
    g.CopyFromScreen(x,y,0,0,b.Size);
    var a=b.LockBits(new Rectangle(0,0,b.Width,b.Height),System.Drawing.Imaging.ImageLockMode.ReadOnly,System.Drawing.Imaging.PixelFormat.Format32bppArgb);
    try{Marshal.Copy(a.Scan0,pixels,0,pixels.Length);}finally{b.UnlockBits(a);}
    captures++;
    int n=0;
    for(int i=0;i<pixels.Length;i++){if((pixels[i]&0xffffff)==0xffffff)n++;}
    if(n==pixels.Length)white++;
  }
  public int[] Reference(){Read();return (int[])pixels.Clone();}
  public int Difference(int[] src){
    int n=0;
    for(int i=0;i<src.Length;i++) if(src[i]!=pixels[i]) n++;
    return n;
  }
  public int Until(int[] target,int tolerance,bool different=false){
    var t=Stopwatch.StartNew();
    int n=0;
    do{
       Read();n++;last=Difference(target);
       if(different ? last>tolerance : last<=tolerance)return n;
       Thread.Sleep(3);
    }while(t.ElapsedMilliseconds<2500);
    return -1;
  }
  public int SizeOfMatch(){Read();int n=0;foreach(int p in pixels) if((p&0xffffff)==0x784e19)n++;return n;}
  public void Save(string path){b.Save(path,System.Drawing.Imaging.ImageFormat.Png);}
  public void Dispose(){g.Dispose();b.Dispose();}
}

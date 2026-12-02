Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class PickerIdentity {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h,uint cmd);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out Rect r);
 [StructLayout(LayoutKind.Sequential)] struct Rect{public int left,top,right,bottom;}
 public delegate bool Each(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h,Each cb,IntPtr arg);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr n,StringBuilder text,uint flags,uint ms,out IntPtr result);
 public static string Body(IntPtr h){
   if(h==IntPtr.Zero)return "";
   var body=new StringBuilder();
   EnumChildWindows(h,(c,a)=>{var cls=new StringBuilder(64);GetClassName(c,cls,64);if(cls.ToString()=="Static"){
     var text=new StringBuilder(1024);SendMessageTimeout(c,13,(IntPtr)1024,text,2,100,out var copied);
     if(text.Length!=0)body.Append(text).Append(" ");}return true;},IntPtr.Zero);
   return body.ToString();
 }
 public static string Describe(IntPtr h) {
   if(h==IntPtr.Zero)return "none";
   var title=new StringBuilder(256);var cls=new StringBuilder(128);
   GetWindowText(h,title,256);GetClassName(h,cls,128);GetWindowRect(h,out var rect);var tid=GetWindowThreadProcessId(h,out var pid);
   return $"hwnd={h} pid={pid} tid={tid} owner={GetWindow(h,4)} class={cls} title={title} rect={rect.left},{rect.top},{rect.right},{rect.bottom}";
 }
}
'@

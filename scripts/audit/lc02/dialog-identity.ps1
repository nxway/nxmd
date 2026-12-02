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
 public static string Describe(IntPtr h) {
   if(h==IntPtr.Zero)return "none";
   var title=new StringBuilder(256);var cls=new StringBuilder(128);
   GetWindowText(h,title,256);GetClassName(h,cls,128);GetWindowRect(h,out var rect);var tid=GetWindowThreadProcessId(h,out var pid);
   return $"hwnd={h} pid={pid} tid={tid} owner={GetWindow(h,4)} class={cls} title={title} rect={rect.left},{rect.top},{rect.right},{rect.bottom}";
 }
}
'@

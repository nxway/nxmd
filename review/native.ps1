Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class B13Native {
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [StructLayout(LayoutKind.Sequential)] struct Info { public int size,flags; public IntPtr active,focus,capture,menu,move,caret;public int l,t,r,b; }
 [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid,ref Info info);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,IntPtr n,StringBuilder text,uint flags,uint ms,out IntPtr count);
 public static string FocusText(IntPtr dialog){
  uint p;var i=new Info();i.size=Marshal.SizeOf(i);if(!GetGUIThreadInfo(GetWindowThreadProcessId(dialog,out p),ref i)||i.focus==IntPtr.Zero)return "";
  var text=new StringBuilder(2048);IntPtr copied;SendMessageTimeout(i.focus,13,(IntPtr)text.Capacity,text,2,200,out copied);return text.ToString();
 }
 [StructLayout(LayoutKind.Sequential)] struct RECT {public int left,top,right,bottom;}
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,int which);
 [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(long pt);
 // Hosted 96 DPI picker, Folder edit centred just above Open vault.
 // Qualify the hit inside the dialog and require a second independent readback.
 public static void Folder(IntPtr dialog, IntPtr button) {
   RECT r;
   if(GetForegroundWindow()!=dialog || !GetWindowRect(button,out r))throw new InvalidOperationException("picker focus");
   int x=r.left+16,y=r.top-16;
   if(GetAncestor(WindowFromPoint(((long)y<<32)|(uint)x),2)!=dialog || !SetCursorPos(x,y))throw new InvalidOperationException("Folder hit");
   mouse_event(2,0,0,0,UIntPtr.Zero);
   mouse_event(4,0,0,0,UIntPtr.Zero);
 }

 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr hProcess, uint uiFlags);
}
'@

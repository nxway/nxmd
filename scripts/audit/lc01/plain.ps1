$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PlainWin {
 public delegate bool Each(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(Each cb,IntPtr arg);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,System.Text.StringBuilder text,int count);
 public static IntPtr Find(int pid,string title){
  IntPtr result=IntPtr.Zero;
  EnumWindows((h,arg)=>{
   GetWindowThreadProcessId(h,out var owner);if(owner!=pid)return true;
   var text=new System.Text.StringBuilder(256);GetWindowText(h,text,text.Capacity);
   if(text.ToString()!=title)return true;
   result=h;return false;
  },IntPtr.Zero);
  return result;
 }
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
}
'@
function Window([string]$title){
 return [PlainWin]::Find($app.Id,$title)
}
function Until([scriptblock]$test){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{if(&$test){return};Start-Sleep -Milliseconds 50}while($clock.Elapsed.TotalSeconds -lt 15 -and !$app.HasExited)
 throw "Standalone GPUI window control timed out: $test; parent=$parent trial=$n"
}
$env:F4_LC_REQUEST=Join-Path $PWD 'diagnostic/create-child'
$app=Start-Process ./diagnostic/plain.exe -PassThru
try{
 Until {(Window 'LC parent') -ne 0}
 $parent=Window 'LC parent'
 foreach($n in 1..21){
  [IO.File]::WriteAllText($env:F4_LC_REQUEST,[string]$n)
  Until {(Window 'LC child') -ne 0}
  $child=Window 'LC child'
  Start-Sleep -Milliseconds 250
  [void][PlainWin]::PostMessage($child,0x10,0,0)
  Until {![PlainWin]::IsWindow($child)}
  if($n -in 1,5,9,13,17,21){
   Start-Sleep -Seconds 5
   $app.Refresh()
   [pscustomobject]@{cycle=$n;parent=$parent.ToInt64();child=$child.ToInt64();private=$app.PrivateMemorySize64;working=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count} | Export-Csv evidence/plain.csv -Append -NoTypeInformation
  }
 }
}finally{if(!$app.HasExited){[void]$app.CloseMainWindow();[void]$app.WaitForExit(5000)}}

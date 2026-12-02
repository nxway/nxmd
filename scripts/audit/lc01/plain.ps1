$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PlainWin {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
}
'@
function Window([string]$title){
 $h=[PlainWin]::FindWindow($null,$title)
 [uint32]$owner=0
 [void][PlainWin]::GetWindowThreadProcessId($h,[ref]$owner)
 if($owner -eq $app.Id){return $h}
 return [IntPtr]::Zero
}
function Until([scriptblock]$test){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{if(&$test){return};Start-Sleep -Milliseconds 50}while($clock.Elapsed.TotalSeconds -lt 15 -and !$app.HasExited)
 throw 'Standalone GPUI window control timed out'
}
$app=Start-Process ./diagnostic/plain.exe -PassThru
try{
 Until {(Window 'LC parent') -ne 0}
 $parent=Window 'LC parent'
 foreach($n in 1..21){
  # Native click at client (40,40) on the full-window surface.
  foreach($m in 0x200,0x201,0x202){[void][PlainWin]::PostMessage($parent,$m,[int]($m -eq 0x201),0x00280028)}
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

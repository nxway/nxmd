$ErrorActionPreference='Stop'
# Reuse the exact PID/title window enumerator from the negative control.
$helpers=(Get-Content "$PSScriptRoot/../lc01/plain.ps1" -Raw).Split([string[]]@('$env:F4_LC_REQUEST='),[StringSplitOptions]::None)[0]
. ([scriptblock]::Create($helpers))
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Modal {
 public delegate bool Each(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(Each fn,IntPtr arg);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,System.Text.StringBuilder s,int n);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h,uint cmd);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 public static IntPtr Find(int pid){
  IntPtr result=IntPtr.Zero;
  EnumWindows((h,a)=>{GetWindowThreadProcessId(h,out var p);var s=new System.Text.StringBuilder(64);GetClassName(h,s,64);
   if(p==pid&&IsWindowVisible(h)&&s.ToString()=="#32770"){result=h;return false;}return true;},IntPtr.Zero);return result;
 }
}
'@
$env:F4_LC_REQUEST=Join-Path $env:RUNNER_TEMP child-command
$env:F4_LC_TRACE=Join-Path $PWD evidence/ownership.txt
function Signal([string]$command){
 [IO.File]::WriteAllText(($env:F4_LC_REQUEST+'.new'),$command)
 [IO.File]::Move(($env:F4_LC_REQUEST+'.new'),$env:F4_LC_REQUEST)
 Until {!(Test-Path $env:F4_LC_REQUEST)}
}
$app=Start-Process target/release/examples/deferred.exe -PassThru
try{
 Until {(Window 'LC parent') -ne 0};$parent=Window 'LC parent'
 foreach($n in 1..8){
  Signal 'open';Until {(Window 'LC child') -ne 0};$child=Window 'LC child'
  if($n%2 -eq 0){
   [void][Modal]::SetForegroundWindow($child)
   Signal 'dialog';Until {[Modal]::Find($app.Id) -ne 0}
   $dlg=[Modal]::Find($app.Id);$dlgOwner=[Modal]::GetWindow($dlg,4)
   if($dlgOwner -ne $child){throw 'Native dialog has wrong owner'}
  }else{$dlg=[IntPtr]::Zero}
  Signal 'remove';Until {![PlainWin]::IsWindow($child) -and [Modal]::Find($app.Id) -eq 0}
  if(![PlainWin]::IsWindow($parent)){throw 'Sibling destroyed'}
  [pscustomobject]@{cycle=$n;parent=$parent.ToInt64();child=$child.ToInt64();dialog=$dlg.ToInt64()}|Export-Csv evidence/closures.csv -Append -NoTypeInformation
 }
}finally{if(!$app.HasExited){[void]$app.CloseMainWindow();[void]$app.WaitForExit(5000)}}

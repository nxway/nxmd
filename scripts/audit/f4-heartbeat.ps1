param([int]$TargetPid,[long]$Hwnd,[string]$Csv,[int]$Seconds=240,[int]$IntervalMs=50)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class F4Pulse {
 [DllImport("user32.dll",SetLastError=true)]
 public static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,UIntPtr w,IntPtr l,uint flags,uint timeout,out UIntPtr result);
}
'@
$p=Get-Process -Id $TargetPid
$out=[IO.StreamWriter]::new($Csv,$false)
try{
 $out.AutoFlush=$true;$out.WriteLine('utc,pid,tick,returned,elapsed_ms,win32')
 $time=[Diagnostics.Stopwatch]::StartNew()
 while($time.Elapsed.TotalSeconds -lt $Seconds -and !$p.HasExited){
   $start=[DateTime]::UtcNow.ToString('o');$tick=[Environment]::TickCount64
   $sw=[Diagnostics.Stopwatch]::StartNew();$result=[UIntPtr]::Zero
   $ret=[F4Pulse]::SendMessageTimeout([IntPtr]$Hwnd,0,[UIntPtr]::Zero,[IntPtr]::Zero,3,200,[ref]$result)
   $err=[Runtime.InteropServices.Marshal]::GetLastWin32Error()
   $out.WriteLine((@($start,$TargetPid,$tick,[long]$ret,$sw.ElapsedMilliseconds,$err) -join ','))
   Start-Sleep -Milliseconds $IntervalMs
 }
}finally{$out.Dispose();$p.Dispose()}

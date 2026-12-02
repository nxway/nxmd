param([int]$Replicate)
$ErrorActionPreference='Stop'
# Add observation only on a disposable runner. The three primary W2 launches
# use the frozen driver unchanged. Extend this attribution control to 100 cycles.
$tool=(Get-Command handle64.exe -ErrorAction SilentlyContinue).Source
if(!$tool){
 $tool=Join-Path $env:RUNNER_TEMP 'handle64.exe'
 Invoke-WebRequest 'https://live.sysinternals.com/handle64.exe' -OutFile $tool -TimeoutSec 30
}
$sig=Get-AuthenticodeSignature $tool
if($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation'){throw 'Signed Handle required'}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ThreadNames {
 [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint rights,bool inherit,int id);
 [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread,out IntPtr text);
 [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr h);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
 public static string Read(int id) {
  IntPtr thread=OpenThread(0x800,false,id);if(thread==IntPtr.Zero)return "";
  try{IntPtr text;if(GetThreadDescription(thread,out text)<0)return "";
   try{return Marshal.PtrToStringUni(text);}finally{LocalFree(text);}}
  finally{CloseHandle(thread);}
 }
}
'@
function Inventory([string]$tag){
 if($tag -ne 'warm' -and !$tag.StartsWith('block-')){return}
 & $tool -accepteula -nobanner -s -p $app.Id *> (Join-Path $results "handles-$tag.txt")
 if($LASTEXITCODE){throw 'Handle type census failed'}
 & $tool -accepteula -nobanner -a -p $app.Id *> (Join-Path $results "objects-$tag.txt")
 if($LASTEXITCODE){throw 'Named handle census failed'}
 $app.Refresh()
 $app.Threads|ForEach-Object {[pscustomobject]@{tid=$_.Id;name=[ThreadNames]::Read($_.Id)}} | Export-Csv (Join-Path $results "threads-$tag.csv") -NoTypeInformation
}
$driver=(Resolve-Path scripts/audit/f4-lifecycle.ps1).Path
$s=[IO.File]::ReadAllText($driver)
$old='else{5});$b++'
if(!$s.Contains($old)){throw 'Unknown frozen block loop'}
[IO.File]::WriteAllText($driver,$s.Replace($old,'else{10});$b++'))
$interaction=(Resolve-Path scripts/audit/f4-interaction.ps1).Path
$s=[IO.File]::ReadAllText($interaction)
$old=' if($windows -ne 1)'
if(!$s.Contains($old)){throw 'Missing matched-state checkpoint'}
[IO.File]::WriteAllText($interaction,$s.Replace($old," Inventory `$tag`n"+$old))
& $driver -Replicate $Replicate

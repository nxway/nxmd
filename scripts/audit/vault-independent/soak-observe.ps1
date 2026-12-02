param([string]$Tag,[int]$TargetPid,[string]$Catalog,[string]$Media,[string]$Manifest,[string]$Results)
$ErrorActionPreference='Stop'
$elapsed=[Diagnostics.Stopwatch]::StartNew()
$manifestData=Get-Content -Raw -LiteralPath $Manifest | ConvertFrom-Json -AsHashtable
$files=@(Get-ChildItem -LiteralPath $Catalog -File -Recurse)
$noteKeys=@($manifestData.Keys | Where-Object { $_.StartsWith('catalog/') })
if($files.Count -ne 1000 -or $noteKeys.Count -ne 1000){throw 'Soak catalog cardinality changed'}
# Hash from the observer, with no writes to the tested installation or vaults.
foreach($key in $noteKeys){
 $path=Join-Path $Catalog ([IO.Path]::GetFileName($key))
 if((Get-FileHash -LiteralPath $path).Hash -ine $manifestData[$key][1]){throw "Catalog bytes changed at $Tag : $path"}
}
$images=@(Get-ChildItem -LiteralPath $Media -Filter '*.png')
if($images.Count -ne 12){throw 'Media fixture cardinality changed'}
foreach($file in $images){
 if((Get-FileHash -LiteralPath $file.FullName).Hash -ine $manifestData["media/$($file.Name)"][1]){throw "Image bytes changed at $Tag"}
}
if((Get-FileHash -LiteralPath (Join-Path $Media '00.md')).Hash -ine $manifestData['media/all.md'][1]){throw 'Media source changed'}
& "$PSScriptRoot/../lc02-correction/census.exe" $TargetPid inventory | Set-Content (Join-Path $Results "objects-$Tag.txt")
if($LASTEXITCODE){throw "Object census failed at $Tag"}
$proc=Get-Process -Id $TargetPid
@{utc=[DateTime]::UtcNow.ToString('o');pid=$TargetPid;start=$proc.StartTime.ToUniversalTime().ToString('o');tag=$Tag;catalog=$Catalog;media=$Media;notes=$files.Count;images=$images.Count;handles=$proc.HandleCount;threads=$proc.Threads.Count;observer_ms=$elapsed.ElapsedMilliseconds} |
 ConvertTo-Json | Set-Content (Join-Path $Results "observation-$Tag.json")
if(!('AuditThreadDescription' -as [type])){
 Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AuditThreadDescription {
 [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint rights,bool inherit,int id);
 [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr handle,out IntPtr text);
 [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
 public static string Read(int id) {
  IntPtr thread=OpenThread(0x0800,false,id);
  if(thread==IntPtr.Zero)return null;
  try {
   IntPtr p;if(GetThreadDescription(thread,out p)<0 || p==IntPtr.Zero)return null;
   try{return Marshal.PtrToStringUni(p);}finally{LocalFree(p);}
  }finally{CloseHandle(thread);}
 }
}
'@
}
$proc.Threads | ForEach-Object {[pscustomobject]@{tid=$_.Id;name=[AuditThreadDescription]::Read($_.Id)}} | Export-Csv (Join-Path $Results "threads-$Tag.csv") -NoTypeInformation

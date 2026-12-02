param([ValidateSet('edit','review','cancel','tiny-vaults','large-vault')][string]$Case,[int]$Replicate)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$source=Get-Content "$PSScriptRoot/f4-lifecycle.ps1" -Raw
# Use the exact retained review gesture, from the frozen W2 driver.
$ast=[Management.Automation.Language.Parser]::ParseInput($source,[ref]$null,[ref]$null)
$review=$ast.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Review'},$true)
. ([scriptblock]::Create($review.Extent.Text))
$v=(New-Item -ItemType Directory (Join-Path $root 'lifecycle')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'stable owner')
[IO.File]::WriteAllText((Join-Path $v '01.md'),'transactional note')
$other=(New-Item -ItemType Directory (Join-Path $root 'other')).FullName
[IO.File]::WriteAllText((Join-Path $other '00.md'),'small second vault')
if($Case -eq 'large-vault'){$other=Join-Path (Fixture 10000) 'catalog'}
$recovered='durable review fixture'
if($Case -eq 'review'){
 $slot=(New-Item -ItemType Directory (Join-Path $profile 'recovery-v1/doc-f4') -Force).FullName
 [IO.File]::WriteAllBytes((Join-Path $slot 'lease'),[byte[]]@())
 $digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($recovered))).ToLowerInvariant()
 @{draft=@{version=1;vault=$v;note='00.md';generation=1;baseline=(Get-FileHash (Join-Path $v '00.md')).Hash.ToLowerInvariant();text=$recovered;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$digest} | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $slot 'draft.json') -Encoding utf8NoBOM
}
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class F4Map {
 [StructLayout(LayoutKind.Sequential)] public struct Mbi {
  public IntPtr Base,AllocationBase;public uint AllocationProtect;public ushort Partition;
  public UIntPtr Size;public uint State,Protect,Type;
 }
 public class Entry {public long Base,AllocationBase,Bytes;public uint Type,Protect;}
 [DllImport("kernel32.dll",SetLastError=true)] static extern UIntPtr VirtualQueryEx(IntPtr handle,IntPtr address,out Mbi info,UIntPtr length);
 public static List<Entry> Query(IntPtr handle) {
  var rows=new List<Entry>(); long start=0;
  while(VirtualQueryEx(handle,new IntPtr(start),out var m,(UIntPtr)Marshal.SizeOf<Mbi>())!=UIntPtr.Zero){
   long next=checked(m.Base.ToInt64()+(long)m.Size.ToUInt64());
   if(next<=start)throw new InvalidOperationException("Nonprogressing address query");
   if(m.State==0x1000)rows.Add(new Entry{Base=m.Base.ToInt64(),AllocationBase=m.AllocationBase.ToInt64(),Bytes=next-m.Base.ToInt64(),Type=m.Type,Protect=m.Protect});
   start=next;
  }
  return rows;
 }
}
'@
function Act {
 switch($Case){
 'edit' {Edit-Cycle $v 1 '01.md'}
 'review' {Review}
 'cancel' {Switch-Vault $v -cancel}
 default {Switch-Vault $other;Switch-Vault $v;Start-Sleep -Milliseconds 500;Click-Row 0 '00.md'}
 }
}
$tool=Get-Command handle64.exe -ErrorAction SilentlyContinue
function Map([string]$tag){
 $app.Refresh()
 [F4Map]::Query($app.Handle)|Export-Csv (Join-Path $results "memory-$tag.csv") -NoTypeInformation
 if($tool){& $tool.Source -accepteula -nobanner -s -p $app.Id *> (Join-Path $results "handles-$tag.txt")}
 Event 'map' @{tag=$tag;pid=$app.Id;private=$app.PrivateMemorySize64;handles=$app.HandleCount;tool=[bool]$tool}
}
try {
 Open-App $v @('00.md');Copy-All 'stable owner'
 $sam=Sample "attribution-$Case" 1600
 Act; Pause-Audit 120
 $drafts=[int]($Case -eq 'review');$baseline=Get-State $v @('00.md') 0 'warm' $drafts
 Map 'warm'
 $cycles=if($Case -eq 'edit'){10}else{4}
 foreach($b in 1..5){
  foreach($i in 1..$cycles){Act}
  if($b -eq 5){Pause-Audit 120}else{Pause-Audit 10}
  if((Get-State $v @('00.md') 0 "block-$b" $drafts) -cne $baseline){throw 'Diagnostic retained state mismatch'}
  Map "block-$b"
 }
 Close-App
 if(!$sam.WaitForExit(7000) -or $sam.ExitCode){throw 'Counter collector failed'}
 Start-RetainedSession $v @('00.md') 0 'final-restart' $drafts;Close-App
}finally {Capture-Lab}

param([ValidateSet('edit','review','disk','cancel','tiny-vaults','large-vault')][string]$Case,[int]$Replicate)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
function Review {
 Key '^+r'
 Wait-Until {
  $hw=[NativeSmoke]::GetForegroundWindow();[uint32]$owner=0
  [void][F4Window]::GetWindowThreadProcessId($hw,[ref]$owner)
  [F4Window]::Visible($app.Id) -ge 2 -and $hw -ne $primary -and $owner -eq $app.Id
 } 'review window distinct from pinned main'
 $aux=[NativeSmoke]::GetForegroundWindow()
 Copy-All $recovered
 [void][F4Window]::PostMessage($aux,0x10,0,0)
 Wait-Until {[F4Window]::Visible($app.Id) -eq 1} 'review close'
 [void][NativeSmoke]::SetForegroundWindow($primary)
}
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
 public delegate bool Each(IntPtr handle,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(Each each,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent,Each each,IntPtr arg);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd,System.Text.StringBuilder text,int capacity);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
 public class WindowInfo {public long Hwnd,Parent;public bool Visible;public string Class;}
 public static List<WindowInfo> Windows(uint pid) {
  var rows=new List<WindowInfo>();
  Action<IntPtr,long> add=(hw,parent)=>{
   var text=new System.Text.StringBuilder(256);GetClassName(hw,text,text.Capacity);
   rows.Add(new WindowInfo{Hwnd=hw.ToInt64(),Parent=parent,Class=text.ToString(),Visible=IsWindowVisible(hw)});
  };
  EnumWindows((hw,arg)=>{
   GetWindowThreadProcessId(hw,out var p);if(p!=pid)return true;
   add(hw,0);EnumChildWindows(hw,(child,ignored)=>{GetWindowThreadProcessId(child,out var c);if(c==pid)add(child,hw.ToInt64());return true;},IntPtr.Zero);
   return true;
  },IntPtr.Zero);
  return rows;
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
 if($Case -in 'review','cancel'){
  [void][NativeSmoke]::SetForegroundWindow($primary)
  Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $primary} 'primary window foreground'
  Click-Row 0 '00.md'
  Event 'modal-source-check' @{action=$Case;primary=$primary.ToInt64()}
  Copy-All 'stable owner'
  # Refresh() invalidates the process object's lazy HWND lookup. Resolve it
  # while the main window is the only one, before opening another HWND.
  if($app.MainWindowHandle -ne $primary){throw 'Primary HWND diverged before input'}
 }
 switch($Case){
 'disk' {
  # In the qualified hosted desktop the conflict strip is just above the status bar.
  $wa=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  $origin=[NativeSmoke]::ScreenPoint($primary,0,0)
  [NativeSmoke]::Click($primary,310-$origin[0],$wa.Bottom-38-$origin[1])
  Wait-Until {
   $aux=[NativeSmoke]::GetForegroundWindow()
   $title=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($aux,$title,256)
   [uint32]$owner=0;[void][F4Window]::GetWindowThreadProcessId($aux,[ref]$owner)
   $owner -eq $app.Id -and $title.ToString() -ceq 'nxmd — Disk version'
  } 'disk inspector on the workspace process'
  $aux=[NativeSmoke]::GetForegroundWindow()
  Event 'disk-window' @{primary=$primary.ToInt64();child=$aux.ToInt64()}
  [void][F4Window]::PostMessage($aux,0x10,0,0)
  Wait-Until {[F4Window]::Visible($app.Id) -eq 1} 'disk inspector close'
  [void][NativeSmoke]::SetForegroundWindow($primary)
 }
 'edit' {Edit-Cycle $v 1 '01.md'}
 'review' {Review}
 'cancel' {Switch-Vault $v -cancel}
 default {Switch-Vault $other;Switch-Vault $v;Start-Sleep -Milliseconds 500;Click-Row 0 '00.md'}
 }
}
$tool=Get-Command handle64.exe -ErrorAction SilentlyContinue
if(!$tool){
 try {
  $path=Join-Path $root 'handle64.exe'
  Invoke-WebRequest 'https://live.sysinternals.com/handle64.exe' -OutFile $path -TimeoutSec 30
  $sig=Get-AuthenticodeSignature $path
  if($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation'){throw 'Handle signature unavailable'}
  $tool=Get-Command $path
 } catch {Event 'handle-types-unavailable' $_.Exception.Message}
}
function Map([string]$tag){
 $app.Refresh()
 [F4Map]::Windows($app.Id)|Export-Csv (Join-Path $results "windows-$tag.csv") -NoTypeInformation
 [F4Map]::Query($app.Handle)|Export-Csv (Join-Path $results "memory-$tag.csv") -NoTypeInformation
 if($tool){
  & $tool.Source -accepteula -nobanner -s -p $app.Id *> (Join-Path $results "handles-$tag.txt")
  if($Case -in 'tiny-vaults','large-vault'){
   & $tool.Source -accepteula -nobanner -a -p $app.Id *> (Join-Path $results "objects-$tag.txt")
  }
 }
 $gpu=Get-Counter '\GPU Process Memory(*)\Dedicated Usage','\GPU Process Memory(*)\Shared Usage' -ErrorAction SilentlyContinue
 if($gpu){$gpu.CounterSamples|Where-Object {$_.InstanceName -like "pid_$($app.Id)_*"}|Select-Object Path,InstanceName,CookedValue,Status|Export-Csv (Join-Path $results "gpu-$tag.csv") -NoTypeInformation}
 Event 'map' @{tag=$tag;pid=$app.Id;private=$app.PrivateMemorySize64;handles=$app.HandleCount;tool=[bool]$tool}
}
try {
 Open-App $v @('00.md');$primary=$app.MainWindowHandle;Copy-All 'stable owner';Event 'initial-editor-ack' $app.Id
 if($Case -eq 'disk'){
  [IO.File]::WriteAllText((Join-Path $v '00.md'),'external disk bytes')
  Start-Sleep -Seconds 3
 }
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

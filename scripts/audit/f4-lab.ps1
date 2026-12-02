# Common controls for the Windows audit. Each job owns a fresh interactive runner.
$ErrorActionPreference='Stop'
$root=Join-Path $env:RUNNER_TEMP ("f4-"+[Guid]::NewGuid().ToString('N'))
$evidenceName = if ($env:F4_EVIDENCE_DIRECTORY) { $env:F4_EVIDENCE_DIRECTORY } else { 'evidence' }
$results=(New-Item -ItemType Directory -Force (Join-Path (Get-Location) $evidenceName)).FullName
$appDir=(New-Item -ItemType Directory (Join-Path $root 'install') -Force).FullName
Copy-Item package/* $appDir -Recurse
$exe=Join-Path $appDir 'nxmd.exe'
$wanted='08a4182de24df0bf46e21bf09e2decec8b00b8a2'
$binHash=(Get-FileHash $exe).Hash
$expectedHash='52577375405c3f6eeaf9e551df0f1b1a4d194b70e0af8f1823323537bb6b51cd'
if ($env:F4_LC_PACKAGE_SHA) {
 $wanted=$env:F4_LC_PACKAGE_SHA
 $expectedHash=$env:F4_LC_PACKAGE_HASH
 if($wanted -cnotmatch '^[0-9a-f]{40}$' -or $expectedHash -notmatch '^[0-9a-f]{64}$'){throw 'Invalid lifecycle package identity'}
} elseif ($env:F4_RESUMED_AUDIT -eq '1') {
 $wanted='ad24c14e5d4cad080c8ae57bc89b947b3d6c3250'
 $expectedHash='272c48ae5dbd72e87e018a9fb294a1cf533fda94c922caefa126297867ad30c2'
} elseif($env:F4_CHECK_CHECKOUT_PACKAGE -eq '1'){
 $wanted=(git rev-parse HEAD).Trim()
 if($wanted -cne $env:GITHUB_SHA){throw 'Checkout does not match workflow SHA'}
 $receipt=Get-Content (Join-Path $appDir 'SHA256.txt') -Raw
 if($receipt -notmatch '(?im)^Hash\s*:\s*([0-9a-f]{64})\s*$'){throw 'Missing release executable hash'}
 $expectedHash=$Matches[1]
}
if ((Get-Content (Join-Path $appDir 'commit.txt')) -ne $wanted -or $binHash -ne $expectedHash){throw 'Package provenance mismatch'}
$env:LOCALAPPDATA=(New-Item -Type Directory (Join-Path $root 'isolated-local')).FullName
$profile=Join-Path $appDir 'data/profile'
New-Item -Type Directory -Force $profile | Out-Null
$session=Join-Path $profile 'session.json'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class F4Window {
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool paint);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,uint msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 public delegate bool EnumProc(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb,IntPtr a);
 public static int Visible(int pid){int count=0;EnumWindows((h,a)=>{uint id;GetWindowThreadProcessId(h,out id);if(id==pid && IsWindowVisible(h))count++;return true;},IntPtr.Zero);return count;}
}
'@
$script:clipboardContention=0
function Event([string]$kind,$data){
 [ordered]@{utc=[DateTime]::UtcNow.ToString('o');tick=[Environment]::TickCount64;kind=$kind;data=$data} | ConvertTo-Json -Depth 8 -Compress | Add-Content (Join-Path $results 'events.jsonl')
}
function Guard {
 $mem=Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
 $free=(Get-PSDrive -Name (Split-Path -Qualifier $results).TrimEnd(':')).Free
 if ($mem.AvailableMBytes -lt 1024 -or $mem.PercentCommittedBytesInUse -gt 85 -or $free -lt 2GB){Event 'safety-abort' @($mem.AvailableMBytes,$mem.PercentCommittedBytesInUse,$free);throw 'Resource safety abort'}
 Event 'system' @($mem.AvailableMBytes,$mem.CommittedBytes,$mem.CommitLimit,$free)
}
function Wait-Until([scriptblock]$condition,[string]$why) {
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do {
  if (& $condition){return}
  if ($script:app -and $script:app.HasExited){throw "nxmd exited during $why code=$($script:app.ExitCode)"}
  Start-Sleep -Milliseconds 35
 } while ($clock.Elapsed.TotalSeconds -lt 15)
 Event 'timeout' $why
 $screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds
 $bmp=[Drawing.Bitmap]::new($screen.Width,$screen.Height)
 $g=[Drawing.Graphics]::FromImage($bmp)
 try {$g.CopyFromScreen($screen.Location,[Drawing.Point]::Empty,$screen.Size);$bmp.Save((Join-Path $results 'timeout.png'))} finally{$g.Dispose();$bmp.Dispose()}
 throw "15 s watchdog: $why"
}
function Key([string]$keys){[Windows.Forms.SendKeys]::SendWait($keys)}
function Open-App([string]$vault,[string[]]$tabs,[int]$active=0) {
 Guard
 @{vault=$vault;tabs=@($tabs|Where-Object {$_});active=$active} | ConvertTo-Json | Set-Content $session -Encoding utf8NoBOM
 $clock=[Diagnostics.Stopwatch]::StartNew()
 $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
 Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'main window'
 [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
 Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'foreground'
 Event 'start' @{id=$app.Id;start=$app.StartTime.ToUniversalTime().ToString('o');ms=$clock.Elapsed.TotalMilliseconds;vault=$vault;tabs=$tabs;active=$active}
}
function Close-App {
 if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000)){throw 'Clean close failed'}
 if ($app.ExitCode -ne 0){throw "nxmd exit code $($app.ExitCode)"}
 Event 'exit' $app.Id
 $app.Dispose(); $script:app=$null
}
# A competing Win32 clipboard owner can briefly make a read unavailable.
# Keep the original deadline and require the complete expected contents.
function Test-ClipboardText([string]$expected) {
 try { return ([Windows.Forms.Clipboard]::GetText()) -ceq $expected }
 catch [Runtime.InteropServices.ExternalException] {
  if ($_.Exception.GetBaseException().HResult -ne -2147221040) { throw }
  $script:clipboardContention++
  return $false
 }
}
function Save-FailureEvidence([string]$note,[string]$case,[string]$errorMessage) {
 $stamp=[Environment]::TickCount64
 $dir=(New-Item -ItemType Directory (Join-Path $results "failure-$case-$stamp")).FullName
 $fg=[F4Window]::GetForegroundWindow();[uint32]$owner=0
 [void][F4Window]::GetWindowThreadProcessId($fg,[ref]$owner)
 $state=@{case=$case;error=$errorMessage;foreground=$fg.ToInt64();foreground_pid=$owner;clipboard_busy_reads=$script:clipboardContention}
 if($app){
  $app.Refresh();$state.pid=$app.Id;$state.exited=$app.HasExited
  if(!$app.HasExited){
   $state.hwnd=$app.MainWindowHandle.ToInt64();$state.responding=$app.Responding
   $state.private=$app.PrivateMemorySize64;$state.cpu_ms=$app.TotalProcessorTime.TotalMilliseconds
  }
 }
 try {
  $actual=[Windows.Forms.Clipboard]::GetText()
  [IO.File]::WriteAllText((Join-Path $dir 'clipboard.txt'),$actual)
  $state.clipboard_chars=$actual.Length
 }catch{$state.clipboard_error=$_.Exception.GetBaseException().Message}
 try {
  [IO.File]::Copy($note,(Join-Path $dir 'source.md'))
  $state.source_sha=(Get-FileHash (Join-Path $dir 'source.md')).Hash
 }catch{$state.source_error=$_.Exception.GetBaseException().Message}
 Event 'failure-evidence' $state
}
function Join-Collector($process,[string]$name) {
 if(!$process){return}
 # Each observer exits on its owned PID's termination and flushes in finally.
 $process.WaitForExit()
 $code=$process.ExitCode
 $process.Dispose()
 Event 'collector-closed' @{name=$name;code=$code}
 if($code -ne 0){throw "$name observer exited with code $code"}
}
function Copy-All([string]$expected){
 [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
 Key '^a';Key '^c'
 Wait-Until {Test-ClipboardText $expected} 'exact clipboard source'
 Key '^{END}'
}
function Probe {
 $clock=[Diagnostics.Stopwatch]::StartNew()
 [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
 Key '^{END}';Key 'q';Key '+{LEFT}';Key '^c'
 Wait-Until {Test-ClipboardText 'q'} 'edit/select/copy'
 $ms=$clock.Elapsed.TotalMilliseconds
 Key '^z'
 return $ms
}
function Sample([string]$name,[int]$seconds,[int]$interval=1) {
 Start-Process pwsh -ArgumentList @('-NoProfile','-NonInteractive','-File',('"{0}"' -f "$PSScriptRoot/f4-sample.ps1"),'-TargetPid',$app.Id,'-Executable',('"{0}"' -f $exe),'-Csv',('"{0}"' -f (Join-Path $results "$name.csv")),'-Seconds',$seconds,'-IntervalSeconds',$interval) -PassThru -WindowStyle Hidden
}
function Fixture([int]$n) {
 $v=Join-Path $root "fixture-$n"
 if (!(Test-Path $v)){
  python "$PSScriptRoot/f4-fixtures.py" $v --count $n
  if ($LASTEXITCODE){throw 'Fixture creation failed'}
  Copy-Item (Join-Path $v 'manifest.json') (Join-Path $results "manifest-$n.json")
 }
 return $v
}
function Capture-Lab {
 if(Test-Path (Join-Path $appDir 'data')){Copy-Item (Join-Path $appDir 'data') (Join-Path $results 'final-data') -Recurse -Force}
}
Event 'environment' @{commit=$wanted;hash=$binHash;run=$env:GITHUB_RUN_ID;machine=$env:COMPUTERNAME;runner=$env:ImageVersion;screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString();os=(Get-CimInstance Win32_OperatingSystem|Select-Object Caption,Version,TotalVisibleMemorySize);cpu=(Get-CimInstance Win32_Processor|Select-Object Name,NumberOfLogicalProcessors);gpu=(Get-CimInstance Win32_VideoController|Select-Object Name,DriverVersion,CurrentRefreshRate);locale=(Get-Culture).Name}
$who=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$font=New-Object Drawing.Text.InstalledFontCollection
try{
 Event 'tools-and-host' @{elevated=$who.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator);pwsh=$PSVersionTable.PSVersion.ToString();python=(python --version);fs=(Get-Volume -DriveLetter ((Split-Path -Qualifier $results)[0])|Select-Object FileSystem,DriveType,AllocationUnitSize);disks=@(Get-PhysicalDisk|Select-Object FriendlyName,MediaType,BusType);power=(powercfg /GETACTIVESCHEME);fonts=@($font.Families.Name);locales=@(Get-WinUserLanguageList|Select-Object LanguageTag,InputMethodTips);graphics=(Get-CimInstance Win32_VideoController|Select-Object Name,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution);desktop=([Windows.Forms.SystemInformation]::TerminalServerSession)}
}finally{$font.Dispose()}

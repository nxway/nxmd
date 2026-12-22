# Windows GUI test owner, synthetic installations only.
$ErrorActionPreference='Stop'
if(!$IsWindows -or !$env:RUNNER_TEMP -or !$env:GITHUB_RUN_ID -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
   [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') {throw 'Use a disposable hosted Windows STA job'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
$pin=Get-Content 'authentication/archive.json' -Raw | ConvertFrom-Json
$ExpectedHash=$pin.exe
if($pin.observedRun -ne $env:GITHUB_RUN_ID -or $pin.driver -ne $env:GITHUB_SHA -or
    $pin.exe -cne '27cc291366d772395dcaceeb8ba2a3c9df355913ed97258305f5dbdad082524e' -or
    $pin.source -cne 'c11f89509a0046f52f94603afe9956ed5de67843'){throw 'Invalid target'}
$report=(New-Item -ItemType Directory -Path 'receipts').FullName
# A driver-side process sampler never touches NXMD's heap, caches, nor installed files.
Add-Type @'
using System;
using System.IO;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Globalization;
using System.Threading;
public class Tracker : IDisposable {
 [DllImport("kernel32.dll",SetLastError=true)]
 static extern bool GetProcessIoCounters(IntPtr h, out Io i);
 [StructLayout(LayoutKind.Sequential)] struct Io { public ulong reads,writes,other,rb,wb,ob; }
 [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr h,uint what);
 [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
 [DllImport("user32.dll")] public static extern bool OpenClipboard(IntPtr handle);
 [DllImport("user32.dll")] public static extern bool CloseClipboard();
 volatile bool stop=false;
 Thread monitor;
 public string err;
 public Tracker (int id,string name) {
    monitor=new Thread(()=>{
      try{
        using var p=Process.GetProcessById(id);
        using var w=new StreamWriter(name,false){AutoFlush=true};
        w.WriteLine("utc,pid,cpu_ticks_100ns,private,working_set,peak_ws,handles,threads,gdi,user,read_ops,write_ops,read_bytes,write_bytes");
        while(!stop && !p.HasExited){
          p.Refresh();
          string record;
          try {
            Io i;
            if(!GetProcessIoCounters(p.Handle,out i))throw new Exception("IO counters");
            record=string.Join(",",DateTime.UtcNow.ToString("O"),p.Id,p.TotalProcessorTime.Ticks,p.PrivateMemorySize64,
              p.WorkingSet64,p.PeakWorkingSet64,p.HandleCount,p.Threads.Count,GetGuiResources(p.Handle,0),GetGuiResources(p.Handle,1),
              i.reads,i.writes,i.rb,i.wb);
          } catch { if(p.HasExited)break;throw; }
          w.WriteLine(record);
          Thread.Sleep(250);
        }
      } catch(Exception e){err=e.Message;}
    }) {IsBackground=true};
    monitor.Start();
 }
 public void Dispose(){stop=true;if(!monitor.Join(4000))throw new Exception("Sampler did not exit");}
}
'@
$meta=[ordered]@{
  pin=$pin;host=$env:ImageVersion;runner=$env:RUNNER_ENVIRONMENT;pid=$PID
  shell=$PSVersionTable.PSVersion.ToString();controller=(Get-FileHash $PSCommandPath).Hash
  desktop="$screen";display=(Get-CimInstance Win32_VideoController|Select-Object Name,DriverVersion,CurrentVerticalResolution,CurrentHorizontalResolution)
  locale=(Get-Culture).Name;os=(Get-CimInstance Win32_OperatingSystem|Select-Object BuildNumber,TotalVisibleMemorySize,FreePhysicalMemory,TotalVirtualMemorySize)
  cpu=(Get-CimInstance Win32_Processor|Select-Object Name,NumberOfLogicalProcessors)
  userAdmin=([Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
  free=(Get-PSDrive -Name ([IO.Path]::GetPathRoot($env:RUNNER_TEMP).Substring(0,1))).Free
  start=[DateTime]::UtcNow.ToString('o')
}
if($meta.free -lt 2GB){throw 'Safety reserve required'}
$meta | ConvertTo-Json -Depth 6 | Set-Content "$report/host.json" -Encoding utf8NoBOM
$script:proc=$null
$script:hwnd=[IntPtr]::Zero
$script:tracker=$null
$script:launch=0
function New-Isolate([string]$label) {
    if($proc -and !$proc.HasExited){throw "Unretired PID $($proc.Id)"}
    $script:case=$label
    $script:out=(New-Item -ItemType Directory -Path "$report/$label").FullName
    $script:scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    Copy-Item -LiteralPath 'artifacts' -Destination "$scratch/app" -Recurse
    $script:install=(Resolve-Path "$scratch/app").Path
    if($install -ne "$scratch\app" -or (Test-Path "$install/data")){throw 'Installation not fresh'}
    $script:binary=Join-Path $install 'nxmd.exe'
    $script:config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $script:prefs=Join-Path $install 'data/settings.json'
    $script:session=Join-Path $config 'session.json'
    $script:vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $script:proc=$null
    Write-Observation 'fixture' @{root=$scratch;sha=(Get-FileHash $binary).Hash}
}
function New-Session([string[]]$tabs,[string[]]$recents=@($vault)){
    $initial=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=$recents;tabs=$tabs
      active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()}
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 8))
    Copy-Item $session "$out/before.json"
}
function Get-Sha([string]$text){
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text)))
}
function Read-Session { Read-SmokeSnapshot $session|ConvertFrom-Json }
function Stop-Meter {
    if($tracker){
       $tracker.Dispose()
       if($tracker.err){Write-Observation 'sampleError' $tracker.err}
       $script:tracker=$null
    }
}
function Start-Subject {
    Stop-Meter
    if($proc -and !$proc.HasExited){throw 'Old PID still alive'}
    $script:launch++
    Start-NativeApp
}
function Stop-Subject {
    Stop-NativeApp
    Stop-Meter
}
function Kill-Subject([string]$label) {
    if ($proc.HasExited -or $proc.Path -ine $binary){throw 'Expected process not running'}
    $proc.Kill()
    if (!$proc.WaitForExit(10000)){throw 'Kill did not complete'}
    Write-Observation 'forcedExit' @{pid=$proc.Id;code=$proc.ExitCode;label=$label}
    Stop-Meter
}
function Save-Diagnostics {
    if($proc -and !$proc.HasExited){
        try {Save-Frame 'failure'}catch {Write-Observation 'failureCapture' $_.Exception.Message}
        Kill-Subject 'driver-cleanup'
    }
    Stop-Meter
    if(Test-Path "$install/data"){Copy-Item -Recurse -LiteralPath "$install/data" -Destination "$out/data"}
}
function Input-Key([string]$chord,[int]$ms=32){
    Assert-Focus
    [Windows.Forms.SendKeys]::SendWait($chord)
    if($ms){Start-Sleep -Milliseconds $ms}
}
function Set-Clip([string]$text){
    Assert-Focus
    [Windows.Forms.Clipboard]::SetText($text)
}
function Paste-Literal([string]$text){
    Set-Clip $text
    $script:queued=$text
    Input-Key '^v' 115
}
function Check-Copy([string]$target,[switch]$Current) {
    # Never reissue a failed copy. A changed sentinel must be attributable to
    # a new clipboard sequence and equal the oracle without normalization.
    $sentinel="fixture-$([guid]::NewGuid())"
    # Preserve a still queued paste until the application consumes it.
    if($script:queued){
        $sentinel=$script:queued
        $script:queued=$null
    }else{
        Set-Clip $sentinel
    }
    $seq=[Tracker]::GetClipboardSequenceNumber()
    if(!$Current){Input-Key '^a' 36}
    Input-Key '^c' 0
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do{
        Start-Sleep -Milliseconds 18
        if([Tracker]::GetClipboardSequenceNumber() -eq $seq){continue}
        try{$value=[Windows.Forms.Clipboard]::GetText()}catch [Runtime.InteropServices.ExternalException]{continue}
        if(($value -ceq $sentinel) -and ($sentinel -cne $target)){continue}
        if(![string]::Equals($value,$target,[StringComparison]::Ordinal)){
            [IO.File]::WriteAllText("$out/expected.txt",$target)
            [IO.File]::WriteAllText("$out/actual.txt",$value)
            throw "Unexpected clipboard after command. Observed $(Get-Sha $value), expected $(Get-Sha $target)"
        }
        Assert-Focus
        return
    }while($timer.Elapsed.TotalSeconds -lt 6)
    throw 'No acknowledged clipboard change'
}
function Require-Session([string[]]$paths,[int]$position,[bool]$visible=$true){
    Wait-Check 'modeled active tab and path vector' {
        $state=Read-Session
        $state -and $state.version -eq 5 -and $state.active -eq $position -and
          $state.sidebar_visible -eq $visible -and $state.vault.current -ceq $vault -and
          ($state.tabs -join '|') -ceq ($paths -join '|')
    }
}
function Require-Disk([string]$path,[string]$value){
    $hash=Get-Sha $value
    Wait-Check 'modeled exact bytes' { (Read-SmokeSnapshot $path -Hash) -ceq $hash }
}
function Save-Bytes([string]$path,[string]$value){
    Input-Key '^s' 56
    Require-Disk $path $value
}
function Require-None {
    Wait-Check 'retired checkpoints' {
        !(Get-ChildItem "$config/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue)
    }
}

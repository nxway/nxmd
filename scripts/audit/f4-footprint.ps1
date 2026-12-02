param([int]$Replicate,[ValidateSet('windows-portability','windows-smoke')][string]$Scenario)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/../windows-portable-procmon.ps1"
if(Get-Process nxmd -ErrorAction SilentlyContinue){throw 'Trace requires an unoccupied runner'}
$dir=(New-Item -ItemType Directory (Join-Path $root 'trace')).FullName
$test=(New-Item -ItemType Directory (Join-Path $root 'synthetic-temporary')).FullName
$sub=Join-Path $results $Scenario
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
function Untraced-Control {
 $untraced=Join-Path $results 'matched-untraced'
 $env:TEMP=$test;$env:TMP=$test
 try{
    $clock=[Diagnostics.Stopwatch]::StartNew()
    & pwsh -NoProfile -File "$PSScriptRoot/../$Scenario.ps1" -Executable $exe -ResultDirectory $untraced *> (Join-Path $results 'untraced-log.txt')
    if($LASTEXITCODE){throw 'Matched native control failed'}
    Event 'untraced' @{scenario=$Scenario;ms=$clock.Elapsed.TotalMilliseconds}
 }finally{$env:TEMP=$oldTemp;$env:TMP=$oldTmp}
}
try{
 Guard
 if($Replicate%2){Untraced-Control}
 $config = if ($env:F4_RESUMED_AUDIT) { Join-Path $PSScriptRoot 'f4-process-name.pmc' }
 $tool=Start-PortableMonitor $dir $results $config
 if(!$tool){throw 'Required supplemental capture unavailable'}
 try{
    $env:TEMP=$test;$env:TMP=$test
    $argsList=@('-NoProfile','-File',"$PSScriptRoot/../$Scenario.ps1",'-Executable',$exe,'-ResultDirectory',$sub)
    $driver=Start-Process pwsh -ArgumentList $argsList -PassThru -RedirectStandardError "$results/driver.err" -RedirectStandardOutput "$results/driver.out"
    $clock=[Diagnostics.Stopwatch]::StartNew()
    do{
       if($driver.WaitForExit(3000)){break}
       if($clock.Elapsed.TotalMinutes -gt 12){throw 'Trace exceeded a bounded native-smoke reservation'}
       Guard
       if((Get-Item (Join-Path $dir 'fixture.pml')).Length -gt 1GB){throw 'Stop before trace expands beyond its disk reservation'}
    }while($true)
    if($driver.ExitCode -ne 0){throw "Native oracle failed with $($driver.ExitCode)"}
 }finally{
   Invoke-MonitorCommand $tool '/Terminate' 30
   $env:TEMP=$oldTemp;$env:TMP=$oldTmp
 }
 Guard
 $pml=Join-Path $dir 'fixture.pml'
 $csv=Join-Path $dir 'events.csv'
 Event 'footprint' @{scenario=$Scenario;scope=$test;driver=$driver.Id;driver_ms=$clock.Elapsed.TotalMilliseconds;pml_bytes=(Get-Item $pml).Length;procmon=(Get-Item $tool).VersionInfo.FileVersion;exe=$binHash}
 Invoke-MonitorCommand $tool ("/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"") 300
 python "$PSScriptRoot/f4-procmon-filter.py" $csv (Join-Path $results 'process-events.csv.gz') | Set-Content (Join-Path $results 'processes.json')
 if($LASTEXITCODE){throw 'Missing subject capture'}
 if(!($Replicate%2)){Untraced-Control}
}finally{$env:TEMP=$oldTemp;$env:TMP=$oldTmp;Capture-Lab}

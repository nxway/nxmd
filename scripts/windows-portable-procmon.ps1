# Supplemental attribution on disposable hosted CI. This tracer and its driver never ship.
function Invoke-MonitorCommand($Tool,[string]$Arguments,[int]$Seconds) {
    $cmd=Start-Process $Tool -ArgumentList $Arguments -PassThru
    if (!$cmd.WaitForExit($Seconds*1000)) { $cmd.Kill(); throw "Process Monitor command timed out: $Arguments" }
    if ($cmd.ExitCode -ne 0) {throw "Process Monitor exited with $($cmd.ExitCode): $Arguments"}
}
function Start-PortableMonitor($Scratch,$Result,[string]$Config,[string]$QualifiedTool) {
    if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or (Get-Process 'Procmon*' -ErrorAction SilentlyContinue)) {
        'Supplemental capture skipped outside an idle hosted runner.' | Set-Content (Join-Path $Result 'monitor-status.txt')
        return
    }
    $tool=Join-Path $Scratch 'Procmon64.exe'
    $pml=Join-Path $Scratch 'fixture.pml'
    $owned=$false
    try {
        if ($QualifiedTool) {
            $tool=$QualifiedTool
        } else {
            $installed=Get-Command Procmon64.exe -ErrorAction SilentlyContinue
            if ($installed) {$tool=$installed.Source} else {
                Invoke-WebRequest 'https://live.sysinternals.com/Procmon64.exe' -OutFile $tool -TimeoutSec 30
            }
        }
        $signature=Get-AuthenticodeSignature $tool
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {throw 'Expected valid Microsoft signature'}
        $captureOptions = if ($Config) { '/LoadConfig "' + (Resolve-Path $Config).Path + '"' } elseif ($QualifiedTool) { '/NoFilter' } else { '' }
        $launcher=Start-Process $tool -ArgumentList "/AcceptEula /Quiet /Minimized $captureOptions /BackingFile `"$pml`"" -PassThru
        $owned=$true
        Invoke-MonitorCommand $tool '/WaitForIdle' 30
        if ($launcher.HasExited -and !(Test-Path $pml)) {throw 'No backing capture file'}
        return $tool
    } catch {
        if ($owned) {Invoke-MonitorCommand $tool '/Terminate' 30}
        "Supplemental tracer unavailable: $_" | Set-Content (Join-Path $Result 'monitor-status.txt')
    }
}
function Save-PortableMonitor($Tool,$Scratch,$Result,$TargetPid,[switch]$Qualified,$Record) {
    if ($Record) { $Record.stopRequested=[DateTime]::UtcNow.ToString('o') }
    Invoke-MonitorCommand $Tool '/Terminate' 30
    if ($Record) { $Record.stopped=[DateTime]::UtcNow.ToString('o') }
    $pml=Join-Path $Scratch 'fixture.pml'
    $csv=Join-Path $Scratch 'fixture.csv'
    Invoke-MonitorCommand $Tool "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
    if ($Record) { $Record.exported=[DateTime]::UtcNow.ToString('o') }
    $writeOps='^(WriteFile|Set.*File|Reg(Set|Create|Delete|Rename)|FlushBuffersFile)'
    if ($Qualified) {
        # Retain integrity/namespace and registry hive operations as well as payload writes.
        $writeOps='^(WriteFile|Set.*File|Set.*Volume|Reg(Set|Create|Delete|Rename|Load|UnLoad|Restore|Replace|Save)|FlushBuffersFile)'
    }
    $writes=@(Import-Csv $csv | Where-Object {
        $_.PID -eq $TargetPid -and ($_.Operation -match $writeOps -or
        ($_.Operation -eq 'CreateFile' -and $_.Detail -match 'Disposition: (Create|OpenIf|Overwrite|Supersede)'))
    })
    $writes | Select-Object PID,Operation,Path,Result,Detail | Export-Csv -NoTypeInformation (Join-Path $Result 'monitor-writes.csv')
    if (!$writes.Count) {throw 'Process Monitor recorded no writes from the fixture'}
    "Microsoft-signed Process Monitor captured $($writes.Count) write-related operations for PID $TargetPid. Source monitor version: $((Get-Item $Tool).VersionInfo.FileVersion)." |
        Set-Content (Join-Path $Result 'monitor-status.txt')
}

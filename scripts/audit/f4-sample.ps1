# Out-of-process Windows sampler for an explicitly named disposable nxmd installation.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][int]$TargetPid,
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$Csv,
    [ValidateRange(1,21600)][int]$Seconds = 600,
    [ValidateRange(1,30)][int]$IntervalSeconds = 1
)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Requires Windows PowerShell 7 (pwsh).' }
if (-not ('F4Counters' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class F4Counters {
    [StructLayout(LayoutKind.Sequential)]
    public struct IO {
        public ulong readOps, writeOps, otherOps, readBytes, writeBytes, otherBytes;
    }
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool GetProcessIoCounters(IntPtr process, out IO counters);
    [DllImport("user32.dll", SetLastError=true)]
    public static extern uint GetGuiResources(IntPtr process, uint flags);
}
'@
}
$expected = (Resolve-Path -LiteralPath $Executable).ProviderPath
$p = Get-Process -Id $TargetPid
try {
    if ($p.Path -ne $expected -or $p.ProcessName -ne 'nxmd') { throw 'PID/executable mismatch' }
    $handle = $p.Handle
    $startUtc = $p.StartTime.ToUniversalTime().ToString('o')
    $file = [IO.File]::Open($Csv,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try {
        $writer = [IO.StreamWriter]::new($file)
        try {
            $writer.AutoFlush = $true
            $writer.WriteLine('utc,start_utc,pid,elapsed_ms,private_bytes,working_set_bytes,cpu_ms,threads,handles,gdi,user,read_ops,write_ops,read_bytes,write_bytes')
            $watch = [Diagnostics.Stopwatch]::StartNew()
            for ($slot=0; $slot -le $Seconds; $slot += $IntervalSeconds) {
                $wait = $slot * 1000 - $watch.ElapsedMilliseconds
                if ($wait -gt 0) { Start-Sleep -Milliseconds $wait }
                $p.Refresh()
                if ($p.HasExited) { break }
                $io = [F4Counters+IO]::new()
                if (-not [F4Counters]::GetProcessIoCounters($handle,[ref]$io)) { throw 'Process I/O counters unavailable' }
                $gdi = [F4Counters]::GetGuiResources($handle,0)
                $user = [F4Counters]::GetGuiResources($handle,1)
                $writer.WriteLine((@([DateTime]::UtcNow.ToString('o'),$startUtc,$TargetPid,$watch.ElapsedMilliseconds,
                    $p.PrivateMemorySize64,$p.WorkingSet64,[long]$p.TotalProcessorTime.TotalMilliseconds,
                    $p.Threads.Count,$p.HandleCount,$gdi,$user,$io.readOps,$io.writeOps,$io.readBytes,$io.writeBytes) -join ','))
            }
        } finally { $writer.Dispose() }
    } finally { $file.Dispose() }
} finally { $p.Dispose() }

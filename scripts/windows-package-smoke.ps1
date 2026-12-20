param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path $Package).Path
$exe = Join-Path $root 'nxmd.exe'
$meta = Get-Content (Join-Path $root 'package.json') -Raw | ConvertFrom-Json
$hash = (Get-FileHash $exe).Hash
if ($meta.commit -cne (git rev-parse HEAD).Trim() -or $meta.executable_sha256 -ne $hash) { throw 'Extracted executable provenance mismatch' }
if (Test-Path (Join-Path $root 'data')) { throw 'Expected a fresh extraction' }
python scripts/windows-package-docs.py $root --check
if ($LASTEXITCODE -ne 0) { throw 'Extracted package documentation failed' }

$scratch = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))
$cwd = (New-Item -ItemType Directory -Path (Join-Path $scratch 'unrelated cwd')).FullName
$vault = (New-Item -ItemType Directory -Path (Join-Path $scratch 'Vault 東京')).FullName
$profile = (New-Item -ItemType Directory -Path (Join-Path $scratch 'empty profile')).FullName
$start = [Diagnostics.ProcessStartInfo]::new($exe)
$start.UseShellExecute = $false
$start.WorkingDirectory = $cwd
$start.ArgumentList.Add($vault)
$start.Environment['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"
$start.Environment['LOCALAPPDATA'] = $profile
$process = [Diagnostics.Process]::Start($start)
try {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $process.Refresh()
        if ($process.HasExited) { throw "Early process exit: $($process.ExitCode)" }
        if ($process.MainWindowHandle -ne 0 -and $process.MainWindowTitle -ceq 'NXMD') { break }
        if ($timer.Elapsed.TotalSeconds -gt 35) { throw 'Editable window unavailable' }
        Start-Sleep -Milliseconds 100
    } while ($true)
    if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000) -or $process.ExitCode -ne 0) { throw 'Unclean exit' }
} finally {
    if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
    $process.Dispose()
}
$session = Get-Content (Join-Path $root 'data/profile/session.json') -Raw | ConvertFrom-Json
if ($session.version -ne 5 -or $session.PSObject.Properties.Name -notcontains 'window' -or $null -ne $session.window -or $session.carets -isnot [array] -or $session.carets.Count -ne 0 -or $session.vault.current -ne $vault -or $session.vault.explorer.Count -ne 0 -or !(Test-Path (Join-Path $root 'data/profile/recovery-v1'))) { throw 'Incorrect portable initialization' }
if ((Test-Path (Join-Path $cwd 'data')) -or (Test-Path (Join-Path $profile 'nxmd'))) { throw 'Unexpected profile location' }
if (!(Select-String -Path (Join-Path $root 'data/logs/*.log') -SimpleMatch "nxmd $($meta.version) started")) { throw 'Application startup version mismatch' }
@{commit=$meta.commit; version=$meta.version; executable_sha256=$hash; restored_path=$session.vault.current; working_directory=$cwd; child_path=$start.Environment['PATH']; runner=$env:ImageVersion} |
    ConvertTo-Json | Set-Content smoke-results/extraction.json

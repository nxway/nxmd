# Bound a kernel ETW capture to one isolated native startup, edit, autosave and close.
param([Parameter(Mandatory)][string]$Executable, [string]$ResultDirectory='smoke-results/portable')
$ErrorActionPreference='Stop'
. "$PSScriptRoot/windows-portable-copy.ps1"
. "$PSScriptRoot/windows-snapshot.ps1"
. "$PSScriptRoot/windows-portable-procmon.ps1"
. "$PSScriptRoot/footprint/coverage.ps1"
Add-Type -AssemblyName System.Windows.Forms
. "$PSScriptRoot/s7-crash.ps1"
$package=Get-Content 'smoke-results/package.json' -Raw | ConvertFrom-Json
if ($package.driver -cne $env:GITHUB_SHA -or (Get-FileHash $Executable).Hash -ne $package.exe_sha256) {
    throw 'Unauthenticated S7 executable'
}
$result=(New-Item -ItemType Directory -Force $ResultDirectory).FullName
$scratch=Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
$exe=Copy-PortableExecutable $Executable (Join-Path $scratch 'trace-install')
$data=Join-Path (Split-Path $exe) 'data'
$vault=(New-Item -ItemType Directory (Join-Path $scratch 'loose notes')).FullName
$config=(New-Item -ItemType Directory -Force (Join-Path $data 'profile')).FullName
$note=Join-Path $vault 'Trace note.MD'
[IO.File]::WriteAllText($note,'controlled')
# This fixture directory is only a trace boundary, never installed as a vault.
for ($i=0; $i -lt 10000; $i++) {
    [IO.File]::WriteAllText((Join-Path $vault "sibling-$i.md"),"private-$i")
}
$crash=[ordered]@{complete=$false;leases=@();sha256=$null}
$prior=$env:LOCALAPPDATA
$env:LOCALAPPDATA=(New-Item -ItemType Directory (Join-Path $scratch 'isolated-localappdata')).FullName
$name='nxmd-f2-'+[Guid]::NewGuid().ToString('N')
$raw=(New-Item -ItemType Directory -Force footprint-raw).FullName
$canary=(New-Item -ItemType Directory (Join-Path $raw 'qualification')).FullName
$etl=Join-Path $raw 'events.etl'
$traceError=$null
$identity=[ordered]@{started=[DateTime]::UtcNow.ToString('o'); executable=$exe; sha256=(Get-FileHash $exe).Hash; note=$note; data=$data; vault=$vault; originalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))}
$started=$false
$p=$null
$monitor=$null
try {
    if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') {throw 'Qualified capture requires a disposable hosted runner'}
    $tool=& "$PSScriptRoot/footprint/get-tool.ps1" $scratch $canary
    & "$PSScriptRoot/footprint/qualify.ps1" $tool (Join-Path $scratch 'canary') $canary $result
    New-CrashRecord $crash
    $identity.crash=$crash
    $identity.siblings=10000
    $monitor=Start-PortableMonitor $raw $result -QualifiedTool $tool
    if (!$monitor) {throw 'Qualified observer did not start for the fixture'}
    $pml=Join-Path $raw 'fixture.pml'
    Wait-RecordingWitness $identity $scratch $pml ready
    # logman accepts one -p option. A provider file enables both kernel providers in one session.
    $providers=Join-Path $scratch 'providers.txt'
    @('Microsoft-Windows-Kernel-File 0xffffffffffffffff 5','Microsoft-Windows-Kernel-Registry 0xffffffffffffffff 5') |
        Set-Content -Encoding ascii $providers
    & logman start $name -ets -o $etl -f bincirc -max 256 -bs 256 -nb 32 128 -pf $providers *> (Join-Path $result 'trace-start.txt')
    $started=($LASTEXITCODE -eq 0)
    if ((Get-FileHash $exe).Hash -ne $package.exe_sha256) { throw 'Wrong restart executable' }
    $p=Start-Process $exe -ArgumentList ('"'+$note+'"') -WorkingDirectory $scratch -PassThru
    $identity.targetPid=$p.Id
    $identity.processStart=$p.StartTime.ToUniversalTime().ToString("o")
    $identity.image=$p.MainModule.FileName
    if ($identity.image -ine $exe -or $identity.sha256 -ne (Get-FileHash $Executable).Hash) {throw 'Traced executable mismatch'}
    $until=[DateTime]::UtcNow.AddSeconds(35)
    do {$p.Refresh();Start-Sleep -Milliseconds 100} until ($p.MainWindowHandle -ne 0 -or $p.HasExited -or [DateTime]::UtcNow -gt $until)
    if ($p.MainWindowHandle -eq 0) {throw 'Trace fixture failed to launch'}
    Start-Sleep -Seconds 1
    $shell=New-Object -ComObject WScript.Shell
    if (!$shell.AppActivate($p.Id)) {throw 'Could not focus trace fixture'}
    Confirm-Recovery $p $crash
    $identity.inputUtc=[DateTime]::UtcNow.ToString("o")
    [Windows.Forms.SendKeys]::SendWait('^{END}')
    [Windows.Forms.SendKeys]::SendWait('x')
    $until=[DateTime]::UtcNow.AddSeconds(12)
    do {Start-Sleep -Milliseconds 100; $saved=Read-SmokeSnapshot $note} until ($saved -ceq 'controlledx' -or [DateTime]::UtcNow -gt $until)
    if ($saved -cne 'controlledx') {throw 'Traced editing did not autosave the expected bytes'}
    if (!$p.CloseMainWindow() -or !$p.WaitForExit(15000) -or $p.ExitCode) {throw 'Traced native close failed'}
    if ([Convert]::ToHexString([IO.File]::ReadAllBytes($note)) -cne [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes('controlledx'))) {throw 'Final source bytes differ after close'}
    if (Test-Path (Join-Path $env:LOCALAPPDATA 'nxmd')) {throw 'Found unexpected application profile'}
    Confirm-Retained $crash
    Confirm-Lease $crash $false
    $identity.verifiedBytesUtc=[DateTime]::UtcNow.ToString("o")
    $identity.exitUtc=$p.ExitTime.ToUniversalTime().ToString("o")
    if (!$started) {
        'ETW unavailable. See trace-start.txt. Native edit, autosave and clean close succeeded.' | Set-Content (Join-Path $result 'trace-status.txt')
        throw (Get-Content (Join-Path $result 'trace-start.txt') -Raw)
    }
    & logman stop $name -ets *> (Join-Path $result 'trace-stop.txt')
    if ($LASTEXITCODE) {throw 'ETW session failed to flush'}
    $started=$false
    if ($monitor) {
        Wait-RecordingWitness $identity $scratch $pml terminal
        $tool=$monitor
        $monitor=$null
        $identity.monitorVersion=(Get-Item $tool).VersionInfo.FileVersion
        try {
            Save-PortableMonitor $tool $raw $result $p.Id -Qualified -Record $identity
            python "$PSScriptRoot/footprint/destinations.py" $result $data $vault
            if ($LASTEXITCODE) {throw 'Footprint destination verification failed'}
        } catch { $traceError=$_.Exception.Message }
    }
    # Retain this PID only. Registry operations and file mapping/open/write events carry
    # different payloads. Keep the original named fields for independent interpretation.
    $events=@(Get-WinEvent -Path $etl -Oldest -FilterXPath "*[System[Execution[@ProcessID=$($p.Id)]]]" -ErrorAction SilentlyContinue)
    if (!$events.Count) {
        # Some Windows builds support reading ETLs but not PID predicates on the ETL query.
        $events=@(Get-WinEvent -Path $etl -Oldest | Where-Object ProcessId -eq $p.Id)
    }
    if (!$events.Count) {throw 'No events attributable to the tested process'}
    $rows=foreach ($event in $events) {
        [xml]$xml=$event.ToXml()
        $fields=[ordered]@{}
        foreach ($field in $xml.Event.EventData.Data) {if ($field.Name) {$fields[$field.Name]=$field.InnerText}}
        [pscustomobject]@{pid=$event.ProcessId;utc=$event.TimeCreated.ToUniversalTime().ToString("o");provider=$event.ProviderName;id=$event.Id;task=$event.TaskDisplayName;opcode=$event.OpcodeDisplayName;fields=($fields|ConvertTo-Json -Compress)}
    }
    $rows | Export-Csv -NoTypeInformation (Join-Path $result 'process-events.csv')
    @("PID=$($p.Id) data=$data vault=$vault", "ETW events retained=$($events.Count)",($rows|Group-Object provider|Select-Object Count,Name|Out-String)) |
        Set-Content (Join-Path $result 'trace-status.txt')
    if ($traceError) {throw $traceError}
    Confirm-Recording $identity $raw $result product
    python -B "$PSScriptRoot/s7-audit.py" $result $raw
    if ($LASTEXITCODE) {throw 'Standalone scope or checkpoint verification failed'}
} catch {
    $identity.error=$_.Exception.Message
    throw
} finally {
    if ($p -and !$p.HasExited) {$p.Kill();$p.WaitForExit()}
    if ($monitor) {
        try {
            Invoke-MonitorCommand $monitor '/Terminate' 30
            $pml=Join-Path $raw 'fixture.pml'
            $csv=Join-Path $raw 'fixture.csv'
            Invoke-MonitorCommand $monitor "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
        } catch { $identity.partialExportError=$_.Exception.Message }
    }
    if ($started) {& logman stop $name -ets | Out-Null}
    $env:LOCALAPPDATA=$prior
    $identity.finished=[DateTime]::UtcNow.ToString("o")
    if (Test-Path -LiteralPath $note) {$identity.finalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))}
    $identity.monitorError=$traceError
    $identity | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $result 'identity.json')
    Copy-Item (Join-Path $result 'identity.json') $raw
    Remove-Item -LiteralPath $scratch -Recurse -Force
}

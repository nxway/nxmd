# Bound a kernel ETW capture to one isolated native startup, edit, autosave and close.
param([Parameter(Mandatory)][string]$Executable, [string]$ResultDirectory='smoke-results/portable')
$ErrorActionPreference='Stop'
. "$PSScriptRoot/windows-portable-copy.ps1"
. "$PSScriptRoot/windows-snapshot.ps1"
. "$PSScriptRoot/windows-portable-procmon.ps1"
Add-Type -AssemblyName System.Windows.Forms
$result=(New-Item -ItemType Directory -Force $ResultDirectory).FullName
$scratch=Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
$exe=Copy-PortableExecutable $Executable (Join-Path $scratch 'trace-install')
$data=Join-Path (Split-Path $exe) 'data'
$vault=(New-Item -ItemType Directory (Join-Path $scratch 'test-vault')).FullName
$config=(New-Item -ItemType Directory -Force (Join-Path $data 'profile')).FullName
$note=Join-Path $vault 'Trace.md'
[IO.File]::WriteAllText($note,'controlled')
@{vault=$vault;tabs=@('Trace.md');active=0} | ConvertTo-Json | Set-Content -Encoding utf8NoBOM (Join-Path $config 'session.json')
$prior=$env:LOCALAPPDATA
$env:LOCALAPPDATA=(New-Item -ItemType Directory (Join-Path $scratch 'isolated-localappdata')).FullName
$name='nxmd-f2-'+[Guid]::NewGuid().ToString('N')
$etl=Join-Path $scratch 'events.etl'
$started=$false
$p=$null
$monitor=$null
try {
    $monitor=Start-PortableMonitor $scratch $result
    # logman accepts one -p option. A provider file enables both kernel providers in one session.
    $providers=Join-Path $scratch 'providers.txt'
    @('Microsoft-Windows-Kernel-File 0xffffffffffffffff 5','Microsoft-Windows-Kernel-Registry 0xffffffffffffffff 5') |
        Set-Content -Encoding ascii $providers
    & logman start $name -ets -o $etl -f bincirc -max 256 -bs 256 -nb 32 128 -pf $providers *> (Join-Path $result 'trace-start.txt')
    $started=($LASTEXITCODE -eq 0)
    $p=Start-Process $exe -WorkingDirectory $scratch -PassThru
    $until=[DateTime]::UtcNow.AddSeconds(35)
    do {$p.Refresh();Start-Sleep -Milliseconds 100} until ($p.MainWindowHandle -ne 0 -or $p.HasExited -or [DateTime]::UtcNow -gt $until)
    if ($p.MainWindowHandle -eq 0) {throw 'Trace fixture failed to launch'}
    Start-Sleep -Seconds 1
    $shell=New-Object -ComObject WScript.Shell
    if (!$shell.AppActivate($p.Id)) {throw 'Could not focus trace fixture'}
    [Windows.Forms.SendKeys]::SendWait('^{END}')
    [Windows.Forms.SendKeys]::SendWait('x')
    $until=[DateTime]::UtcNow.AddSeconds(12)
    do {Start-Sleep -Milliseconds 100; $saved=Read-SmokeSnapshot $note} until ($saved -ceq 'controlledx' -or [DateTime]::UtcNow -gt $until)
    if ($saved -cne 'controlledx') {throw 'Traced editing did not autosave the expected bytes'}
    if (!$p.CloseMainWindow() -or !$p.WaitForExit(15000) -or $p.ExitCode) {throw 'Traced native close failed'}
    if ([Convert]::ToHexString([IO.File]::ReadAllBytes($note)) -cne [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes('controlledx'))) {throw 'Final source bytes differ after close'}
    if (Test-Path (Join-Path $env:LOCALAPPDATA 'nxmd')) {throw 'Found unexpected application profile'}
    if (!$started) {
        'ETW unavailable. See trace-start.txt. Native edit, autosave and clean close succeeded.' | Set-Content (Join-Path $result 'trace-status.txt')
        throw (Get-Content (Join-Path $result 'trace-start.txt') -Raw)
    }
    & logman stop $name -ets *> (Join-Path $result 'trace-stop.txt')
    if ($LASTEXITCODE) {throw 'ETW session failed to flush'}
    $started=$false
    if ($monitor) {
        $tool=$monitor
        $monitor=$null
        Save-PortableMonitor $tool $scratch $result $p.Id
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
        [pscustomobject]@{provider=$event.ProviderName;id=$event.Id;task=$event.TaskDisplayName;opcode=$event.OpcodeDisplayName;fields=($fields|ConvertTo-Json -Compress)}
    }
    $rows | Export-Csv -NoTypeInformation (Join-Path $result 'process-events.csv')
    @("PID=$($p.Id) data=$data vault=$vault", "ETW events retained=$($events.Count)",($rows|Group-Object provider|Select-Object Count,Name|Out-String)) |
        Set-Content (Join-Path $result 'trace-status.txt')
} finally {
    if ($p -and !$p.HasExited) {$p.Kill();$p.WaitForExit()}
    if ($monitor) {Invoke-MonitorCommand $monitor '/Terminate' 30}
    if ($started) {& logman stop $name -ets | Out-Null}
    $env:LOCALAPPDATA=$prior
    Remove-Item -LiteralPath $scratch -Recurse -Force
}

$ErrorActionPreference='Stop'
. "$PSScriptRoot/../windows-portable-procmon.ps1"
$raw=(New-Item -ItemType Directory raw).FullName
$scratch=Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString())
$armTime=[DateTime]::UtcNow
$reg="Software\nxmd-observer-test\$([guid]::NewGuid())"
$record=[ordered]@{armUtc=$armTime.ToString('o');reg=$reg;root=$scratch;runnerImage=$env:ImageVersion;productLaunched=$false}
$owned=$false
try {
    foreach ($sub in 'portable/data','vault','outside','tool') { New-Item -Type Directory -Force (Join-Path $scratch $sub) | Out-Null }
    $tool=& "$PSScriptRoot/get-tool.ps1" $scratch
    $signature=Get-AuthenticodeSignature $tool
    $record.toolHash=(Get-FileHash $tool).Hash
    $record.signer=$signature.SignerCertificate.Subject
    $record.version=(Get-Item $tool).VersionInfo.FileVersion
    if ($signature.Status -ne 'Valid' -or $record.signer -notmatch 'O=Microsoft Corporation') {throw 'Expected valid Microsoft signer'}
    if (Get-Process 'Procmon*' -ErrorAction SilentlyContinue) {throw 'Observer already running'}
    $pml=Join-Path $raw 'fixture.pml'
    $console=([IO.Path]::GetFileName($tool) -ieq 'procmonc64.exe')
    if ($console) {
        & $tool --version > "$raw/version.txt"
        $record.captureMode='4.2 explicit CLI capture run'
        $capture=Start-Process $tool -ArgumentList "capture run --output `"$pml`" --duration 15 --categories process,file-system,registry --accept-eula" -RedirectStandardOutput "$raw/capture-stdout.txt" -RedirectStandardError "$raw/capture-stderr.txt" -PassThru
        $record.launcher=$capture.Id
        # The known writer runs within the bounded recording. Its captured paths are the oracle.
        Start-Sleep -Seconds 5
    } else {
        $record.captureMode='4.13 signed GUI'
        $launcher=Start-Process $tool -ArgumentList "/AcceptEula /Quiet /Minimized /NoFilter /BackingFile `"$pml`"" -PassThru
        $owned=$true
        $record.launcher=$launcher.Id
        Invoke-MonitorCommand $tool '/WaitForIdle' 30
    }
    $record.beforeWriterUtc=[DateTime]::UtcNow.ToString('o')
    $p=Start-Process (Get-Command pwsh).Source -ArgumentList "-NoProfile -File `"$PSScriptRoot/probe.ps1`" `"$scratch`" $reg" -PassThru
    $record.writer=$p.Id
    $record.writerPath=(Get-Command pwsh).Source
    $record.writerStart=$p.StartTime.ToUniversalTime().ToString('o')
    if (!$p.WaitForExit(30000) -or $p.ExitCode -ne 0) {throw 'Controlled writer failed'}
    $record.writerExit=$p.ExitTime.ToUniversalTime().ToString('o')
    $csv=Join-Path $raw 'fixture.csv'
    if ($console) {
        if (!$capture.WaitForExit(60000) -or $capture.ExitCode) {throw 'Explicit capture failed; see tool response'}
        & $tool log info --input $pml > "$raw/log-info.json"
        if ($LASTEXITCODE) {throw 'Cannot inspect original PML'}
        & $tool log export --input $pml --output $csv --format csv > "$raw/export.json"
        if ($LASTEXITCODE) {throw 'CSV export failed'}
    } else {
        Invoke-MonitorCommand $tool '/Terminate' 30
        $owned=$false
        Invoke-MonitorCommand $tool "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
    }
    $header=[IO.File]::OpenRead($pml)
    try { $header.Position=0x234; $record.pmlCount=([IO.BinaryReader]::new($header)).ReadUInt32() } finally { $header.Dispose() }
    $operations=@{}
    $record.csvRows=0
    $target=@(Import-Csv $csv | ForEach-Object {
        $record.csvRows++
        $operations[$_.Operation]=1+$operations[$_.Operation]
        if ($_.PID -eq $p.Id) { $_ }
    })
    $record.operations=$operations
    $record.targetRows=$target.Count
    $target | Export-Csv (Join-Path $raw 'target.csv') -NoTypeInformation
    $writes=@($target|Where-Object {
       $_.Operation -match '^(WriteFile|Set.*File|Reg(Set|Create|Delete|Rename)|FlushBuffersFile)' -or
       ($_.Operation -eq 'CreateFile' -and $_.Detail -match 'Disposition: (Create|OpenIf|Overwrite|Supersede)')
    })
    $writes|Export-Csv (Join-Path $raw 'writes.csv') -NoTypeInformation
    $record.positiveWrites=$writes.Count
    $record.destinations=@()
    foreach ($name in 'portable/data/allowed.txt','vault/Note.md','outside/denied.txt') {
        $path=[IO.Path]::GetFullPath((Join-Path $scratch $name))
        if ([IO.File]::ReadAllText($path) -cne "seed-$name") {throw 'Canary bytes differ'}
        $observed=@($writes|Where-Object {$_.Operation -eq 'WriteFile' -and $_.Result -eq 'SUCCESS' -and $_.Path -eq $path})
        $record.destinations+=@{path=$path;count=$observed.Count}
    }
    $record.registryWrites=@($writes|Where-Object {$_.Operation -eq 'RegSetValue' -and $_.Result -eq 'SUCCESS' -and $_.Path.EndsWith("\$reg\denied",[StringComparison]::OrdinalIgnoreCase)}).Count
    if (!$record.pmlCount -or !$record.positiveWrites -or @($record.destinations|Where-Object {$_.count -lt 1}).Count -or !$record.registryWrites) {throw 'Raw capture did not establish every required canary write'}
    $record.qualified=$true
} catch {
    $record.error=$_.Exception.Message
    throw
} finally {
    if ($owned) {Invoke-MonitorCommand $tool '/Terminate' 30}
    $record.finishUtc=[DateTime]::UtcNow.ToString('o')
    $record|ConvertTo-Json -Depth 6|Set-Content (Join-Path $raw 'receipt.json')
    Get-WinEvent -FilterHashtable @{LogName='System';StartTime=$armTime} -ErrorAction SilentlyContinue | Select-Object TimeCreated,Id,ProviderName,Message | Export-Csv (Join-Path $raw 'system.csv') -NoTypeInformation
    Remove-Item -LiteralPath "HKCU:\$reg" -Force -ErrorAction SilentlyContinue
}

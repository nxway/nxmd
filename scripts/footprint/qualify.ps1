param([string]$Tool,[string]$Scratch,[string]$Raw)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../windows-portable-procmon.ps1"
$armTime=[DateTime]::UtcNow
$reg="Software\nxmd-observer-test\$([guid]::NewGuid())"
$record=[ordered]@{armUtc=$armTime.ToString('o');reg=$reg;root=$scratch;runnerImage=$env:ImageVersion;productLaunched=$false}
$owned=$false
try {
    foreach ($sub in 'portable/data','vault','outside') { New-Item -Type Directory -Force (Join-Path $scratch $sub) | Out-Null }
    if (Get-Process 'Procmon*' -ErrorAction SilentlyContinue) {throw 'Observer already running'}
    $pml=Join-Path $Raw 'fixture.pml'
    $launcher=Start-Process $Tool -ArgumentList "/AcceptEula /Quiet /Minimized /NoFilter /BackingFile `"$pml`"" -PassThru
    $owned=$true
    $record.launcher=$launcher.Id
    Invoke-MonitorCommand $Tool '/WaitForIdle' 30
    $record.beforeWriterUtc=[DateTime]::UtcNow.ToString('o')
    $p=Start-Process (Get-Command pwsh).Source -ArgumentList "-NoProfile -File `"$PSScriptRoot/probe.ps1`" `"$scratch`" $reg" -PassThru
    $record.writer=$p.Id
    $record.writerPath=(Get-Command pwsh).Source
    $record.writerStart=$p.StartTime.ToUniversalTime().ToString('o')
    if (!$p.WaitForExit(30000) -or $p.ExitCode -ne 0) {throw 'Controlled writer failed'}
    $record.writerExit=$p.ExitTime.ToUniversalTime().ToString('o')
    Watch-RecorderDrain (Join-Path $raw 'recorder-drain.json')
    $csv=Join-Path $raw 'fixture.csv'
    Invoke-MonitorCommand $Tool '/Terminate' 30
    $owned=$false
    Invoke-MonitorCommand $Tool "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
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
    $record.writerStarts=@($target|Where-Object Operation -eq 'Process Start').Count
    $record.writerExits=@($target|Where-Object Operation -eq 'Process Exit').Count
    $record.lastObserved=$target[-1].'Time of Day'
    $record.positiveWrites=$writes.Count
    $record.destinations=@()
    foreach ($name in 'portable/data/allowed.txt','vault/Note.md','outside/denied.txt') {
        $path=[IO.Path]::GetFullPath((Join-Path $scratch $name))
        if ([IO.File]::ReadAllText($path) -cne "seed-$name") {throw 'Canary bytes differ'}
        $observed=@($writes|Where-Object {$_.Operation -eq 'WriteFile' -and $_.Result -eq 'SUCCESS' -and $_.Path -eq $path})
        $record.destinations+=@{path=$path;count=$observed.Count}
    }
    $record.registryWrites=@($writes|Where-Object {$_.Operation -eq 'RegSetValue' -and $_.Result -eq 'SUCCESS' -and $_.Path.EndsWith("\$reg\denied",[StringComparison]::OrdinalIgnoreCase)}).Count
    if (!$record.pmlCount -or $record.pmlCount -ne $record.csvRows -or !$record.positiveWrites -or @($record.destinations|Where-Object {$_.count -lt 1}).Count -or !$record.registryWrites) {throw 'Raw capture did not establish every required canary write'}
    if ($record.writerStarts -ne 1 -or $record.writerExits -ne 1) {throw 'Canary lifetime incomplete'}
    $record.qualified=$true
} catch {
    $record.error=$_.Exception.Message
    throw
} finally {
    if ($owned) {try {Invoke-MonitorCommand $tool '/Terminate' 30} catch {$record.stopError=$_.Exception.Message}}
    $record.finishUtc=[DateTime]::UtcNow.ToString('o')
    $record|ConvertTo-Json -Depth 6|Set-Content (Join-Path $raw 'receipt.json')
    Get-WinEvent -FilterHashtable @{LogName='System';StartTime=$armTime} -ErrorAction SilentlyContinue | Select-Object TimeCreated,Id,ProviderName,Message | Export-Csv (Join-Path $raw 'system.csv') -NoTypeInformation
    Remove-Item -LiteralPath "HKCU:\$reg" -Force -ErrorAction SilentlyContinue
}

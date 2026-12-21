param([string]$Tool,[string]$Scratch,[string]$Raw,[string]$Result)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../windows-portable-procmon.ps1"
. "$PSScriptRoot/coverage.ps1"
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
    $csv=Join-Path $raw 'fixture.csv'
    $record.launcher=$launcher.Id
    Invoke-MonitorCommand $Tool '/WaitForIdle' 30
    Wait-RecordingWitness $record $scratch $pml ready
    $record.beforeWriterUtc=[DateTime]::UtcNow.ToString('o')
    $p=Start-Process (Get-Command pwsh).Source -ArgumentList "-NoProfile -File `"$PSScriptRoot/probe.ps1`" `"$scratch`" $reg" -PassThru
    $record.writer=$p.Id
    $record.writerPath=(Get-Command pwsh).Source
    if ($p.MainModule.FileName -ine $record.writerPath) {throw 'Canary image mismatch'}
    $record.writerStart=$p.StartTime.ToUniversalTime().ToString('o')
    if (!$p.WaitForExit(30000) -or $p.ExitCode -ne 0) {throw 'Controlled writer failed'}
    $record.writerExit=$p.ExitTime.ToUniversalTime().ToString('o')
    if ((Get-ItemPropertyValue -Path "HKCU:\$reg" -Name denied) -cne 'qualification') {throw 'Canary registry value differs'}
    $markers=@('portable\data\allowed.txt','vault\Note.md','outside\denied.txt',"$([IO.Path]::GetFileName($reg))\denied")
    # Actor handles can finish closing after OS exit. Observe a fresh drain
    # and all canaries before issuing the final, separately scored witness.
    Wait-RecordingWitness $record $scratch $pml drain $markers
    Wait-RecordingWitness $record $scratch $pml terminal $markers
    $record.stopRequested=[DateTime]::UtcNow.ToString('o')
    Invoke-MonitorCommand $Tool '/Terminate' 30
    $owned=$false
    $record.stopped=[DateTime]::UtcNow.ToString('o')
    Invoke-MonitorCommand $Tool "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
    $record.exported=[DateTime]::UtcNow.ToString('o')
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
    if (!$record.pmlCount -or $record.pmlCount -ne $record.csvRows -or !$record.positiveWrites -or @($record.destinations|Where-Object {$_.count -lt 1}).Count -or !$record.registryWrites) {throw 'Raw capture did not establish every required canary write'}
    Confirm-Recording $record $raw $result qualification
    $record.qualified=$true
} catch {
    $record.error=$_.Exception.Message
    throw
} finally {
    if ($owned) {
        try {
            Invoke-MonitorCommand $tool '/Terminate' 30
            Invoke-MonitorCommand $tool "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 90
        } catch { $record.stopError=$_.Exception.Message }
    }
    $record.finishUtc=[DateTime]::UtcNow.ToString('o')
    $record|ConvertTo-Json -Depth 6|Set-Content (Join-Path $raw 'receipt.json')
    Get-WinEvent -FilterHashtable @{LogName='System';StartTime=$armTime} -ErrorAction SilentlyContinue | Select-Object TimeCreated,Id,ProviderName,Message | Export-Csv (Join-Path $raw 'system.csv') -NoTypeInformation
    Remove-Item -LiteralPath "HKCU:\$reg" -Force -ErrorAction SilentlyContinue
}

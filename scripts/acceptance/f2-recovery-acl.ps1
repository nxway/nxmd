param([Parameter(Mandatory)][string]$Package, [Parameter(Mandatory)][string]$ExpectedCommit)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$file=(Resolve-Path (Join-Path $Package 'nxmd.exe')).Path
$hash=(Get-FileHash $file).Hash.ToLowerInvariant()
if ((Get-Content (Join-Path $Package 'commit.txt') -Raw).Trim() -cne $ExpectedCommit -or
    !(Get-Content (Join-Path $Package 'SHA256.txt') -Raw).Contains($hash,[StringComparison]::OrdinalIgnoreCase)) {throw 'Candidate mismatch'}
$evidence=[ordered]@{candidate=$ExpectedCommit;exe_sha256=$hash}
$results=New-Item -ItemType Directory -Force 'smoke-results/portable'
$report=Join-Path $results.FullName 'f2-acceptance.json'
. (Join-Path $PSScriptRoot '../windows-snapshot.ps1')
$temp=Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
$install=(New-Item -ItemType Directory -Force (Join-Path $temp 'portable 東京')).FullName
$unrelated=(New-Item -ItemType Directory (Join-Path $temp 'unrelated cwd')).FullName
$vault=(New-Item -ItemType Directory (Join-Path $temp 'notes')).FullName
$recovery=(New-Item -ItemType Directory -Force (Join-Path $install 'data/profile/recovery-v1')).FullName
$note=Join-Path $vault 'Acceptance.md'
$exe=Join-Path $install 'nxmd.exe'
Copy-Item $file $exe
$profile=Split-Path $recovery
$prior=$env:LOCALAPPDATA
$env:LOCALAPPDATA=(New-Item -ItemType Directory (Join-Path $temp 'isolated user')).FullName
@{vault=$vault;tabs=@('Acceptance.md');active=0} | ConvertTo-Json | Set-Content -Encoding utf8NoBOM (Join-Path $profile 'session.json')
[IO.File]::WriteAllText($note,'before')
$originalNote=(Get-FileHash $note).Hash
# An independently checksummed pending draft must survive both sides of the ACL change.
$seed=(New-Item -ItemType Directory (Join-Path $recovery 'doc-retained')).FullName
$lease=Join-Path $seed 'lease'
$record=Join-Path $seed 'draft.json'
[IO.File]::WriteAllText($lease,'')
$text="pending 東京`r`n"
$digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
@{draft=@{version=1;vault=$vault;note='Older.md';generation=5;baseline=$digest;text=$text;updated=@{secs_since_epoch=1;nanos_since_epoch=0}};text_sha256=$digest} |
    ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM $record
$seedHash=(Get-FileHash $record).Hash
function Assert-OnlyRetainedDraft {
    if ((Get-FileHash $record).Hash -cne $seedHash -or (Get-Item $lease).Length -ne 0 -or
        @(Get-ChildItem -LiteralPath $recovery -Recurse -Force).Count -ne 3) {throw 'Changed pending draft or unexpected slot, lease or file'}
}
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$shell=New-Object -ComObject WScript.Shell
function Wait-Until($Condition,[string]$Reason) {
    $end=[DateTime]::UtcNow.AddSeconds(15)
    do {if (& $Condition) {return};Start-Sleep -Milliseconds 100} while ([DateTime]::UtcNow -lt $end)
    throw $Reason
}
function Open-Editor {
    $script:child=Start-Process $exe -WorkingDirectory $unrelated -PassThru
    Wait-Until {$child.Refresh();$child.MainWindowHandle -ne 0} 'No startup window'
    Start-Sleep -Milliseconds 600
    if (!$shell.AppActivate($child.Id)) {throw 'Could not focus the native window'}
    return ([Windows.Automation.AutomationElement]::FromHandle($child.MainWindowHandle)).Current.ClassName
}
function Read-Selection {
    [Windows.Forms.Clipboard]::SetText('sentinel')
    [Windows.Forms.SendKeys]::SendWait('^a')
    [Windows.Forms.SendKeys]::SendWait('^c')
    Start-Sleep -Milliseconds 150
    return [Windows.Forms.Clipboard]::GetText()
}
function Kill-Fixture {
    if ($child -and !$child.HasExited) { $child.Kill();if (!$child.WaitForExit(10000)) {throw 'Fixture failed to exit'} }
}
function DraftCount {
    return @(Get-ChildItem -LiteralPath $recovery -Filter 'draft.json' -Recurse).Count
}
$child=$null
try {
    & icacls $recovery /deny "*${sid}:(AD)" | Out-Null
    if ($LASTEXITCODE) {throw 'Could not apply fixture ACL'}
    $check=Join-Path $recovery 'file-check'
    [IO.File]::WriteAllText($check,'durable');Remove-Item $check
    $denied=$false
    try {[IO.Directory]::CreateDirectory((Join-Path $recovery 'directory-check'))|Out-Null} catch [UnauthorizedAccessException] {$denied=$true}
    if (!$denied) { throw 'ACL did not distinguish file creation from directory creation' }
    $evidence.acl='Can write and remove a file; cannot create a child directory'
    $class=Open-Editor
    $evidence.window_class=$class
    if ($class -eq '#32770') {
        $element=[Windows.Automation.AutomationElement]::FromHandle($child.MainWindowHandle)
        $evidence.message=($element.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}) -join ' '
        if (!$evidence.message.Contains('Create recovery slot directory') -or !$evidence.message.Contains($recovery)) {throw "Unexpected startup diagnostic: $($evidence.message)"}
        $evidence.result='Refused before editing'
        if (!$child.CloseMainWindow() -or !$child.WaitForExit(15000) -or $child.ExitCode -ne 1) {throw 'Failed startup must exit with status 1'}
        Assert-OnlyRetainedDraft
        if ((Get-FileHash $note).Hash -cne $originalNote) {throw 'Refusal altered note bytes'}
    } else {
        $evidence.before=Read-Selection
        if ($evidence.before -cne 'before') {throw 'Editor not focused on controlled fixture'}
        [Windows.Forms.SendKeys]::SendWait('^{END}')
        [Windows.Forms.SendKeys]::SendWait('x')
        $evidence.edited=Read-Selection
        if ($evidence.edited -cne 'beforex') {throw 'Did not observe actual edited text'}
        Start-Sleep -Seconds 3
        [Windows.Forms.SendKeys]::SendWait('^s')
        Start-Sleep -Milliseconds 400
        $evidence.disk_after_save=[IO.File]::ReadAllText($note)
        $evidence.drafts_after_save=DraftCount
        [void]$child.CloseMainWindow()
        $evidence.close_blocked=!$child.WaitForExit(1500)
        Kill-Fixture
        $evidence.result='Editing enabled with unusable recovery'
    }
    & icacls $recovery /remove:d "*$sid" | Out-Null
    if ($LASTEXITCODE) {throw 'Could not restore ACL'}
    $null=Open-Editor
    $evidence.reopened=Read-Selection
    $evidence.drafts_after_restart=DraftCount
    if ($evidence.reopened -cne 'before') {throw 'Note changed on restart'}
    Assert-OnlyRetainedDraft
    [Windows.Forms.SendKeys]::SendWait('^{END}')
    [Windows.Forms.SendKeys]::SendWait('y')
    Wait-Until {try {[IO.File]::ReadAllText($note) -ceq 'beforey'}catch [IO.IOException] {$false}} 'Writable control did not autosave'
    $evidence.writable_control=[IO.File]::ReadAllText($note)
    if (!$child.CloseMainWindow() -or !$child.WaitForExit(15000)) {throw 'Writable control failed to close'}
    Assert-OnlyRetainedDraft
    for ($i=0; $i -lt 2; $i++) {
        if ((Open-Editor) -eq '#32770' -or !$child.CloseMainWindow() -or !$child.WaitForExit(15000)) {throw 'Repeated startup failed'}
        Assert-OnlyRetainedDraft
    }
    $evidence.clean_restarts=2
    # Hold a real external conflict so the new checkpoint survives autosave and process death.
    $null=Open-Editor
    if ((Read-Selection) -cne 'beforey') {throw 'Unexpected source before checkpoint'}
    [IO.File]::WriteAllText($note,'external')
    [Windows.Forms.SendKeys]::SendWait('^{END}')
    [Windows.Forms.SendKeys]::SendWait('z')
    Wait-Until {
        $fresh=@(Get-ChildItem -LiteralPath $recovery -Filter 'draft.json' -Recurse | Where-Object FullName -ne $record)
        if ($fresh.Count -eq 1) {
            $snapshot=Read-SmokeSnapshot $fresh[0].FullName
            if ($null -ne $snapshot) { return ($snapshot | ConvertFrom-Json).draft.text -ceq 'beforeyz' }
        }
        return $false
    } 'Expected a recoverable checkpoint after permissions were restored'
    Kill-Fixture
    $null=Open-Editor
    if ((Read-Selection) -cne 'external') {throw 'External note lost after crash'}
    [Windows.Forms.SendKeys]::SendWait('^+r')
    Wait-Until { [Windows.Automation.AutomationElement]::FocusedElement.Current.ProcessId -eq $child.Id -and
        (Read-Selection) -ceq 'beforeyz' } 'Recovered draft did not open'
    $evidence.recovered=Read-Selection
    if ($evidence.recovered -cne 'beforeyz' -or [IO.File]::ReadAllText($note) -cne 'external' -or
        (Get-FileHash $record).Hash -cne $seedHash) {throw 'Restored permissions failed crash recovery or changed existing data'}
    if ($evidence.result -ne 'Refused before editing') {throw 'F2 startup enabled an editor whose first recovery slot could not be created'}
} finally {
    $evidence|ConvertTo-Json -Depth 4|Tee-Object -FilePath $report
    Kill-Fixture
    & icacls $recovery /remove:d "*$sid" | Out-Null
    $env:LOCALAPPDATA=$prior
    Remove-Item -LiteralPath $temp -Recurse -Force
}

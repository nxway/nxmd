param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$expected='03f59ee0a78d3245c212a57b18225b1c4cdf3140'
$file=(Resolve-Path (Join-Path $Package 'nxmd.exe')).Path
$hash=(Get-FileHash $file).Hash.ToLowerInvariant()
if ($hash -cne '84d6058866a7240ba0e0215dbf54414d7c94e84c12808e6391d9b77033dbafed' -or
    (Get-Content (Join-Path $Package 'commit.txt') -Raw).Trim() -cne $expected) { throw 'Candidate mismatch' }
$evidence=[ordered]@{candidate=$expected;exe_sha256=$hash}
$report=Join-Path (Get-Location) 'f2-acceptance.json'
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
        if ($evidence.message -notmatch 'portable|recovery') {throw 'Unexpected startup dialog'}
        $evidence.result='Refused before editing'
        Kill-Fixture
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
    [Windows.Forms.SendKeys]::SendWait('^{END}')
    [Windows.Forms.SendKeys]::SendWait('y')
    Wait-Until {try {[IO.File]::ReadAllText($note) -ceq 'beforey'}catch [IO.IOException] {$false}} 'Writable control did not autosave'
    $evidence.writable_control=[IO.File]::ReadAllText($note)
    if (!$child.CloseMainWindow() -or !$child.WaitForExit(15000)) {throw 'Writable control failed to close'}
    if ($evidence.result -ne 'Refused before editing') {throw 'F2 startup enabled an editor whose first recovery slot could not be created'}
} finally {
    $evidence|ConvertTo-Json -Depth 4|Tee-Object -FilePath $report
    Kill-Fixture
    & icacls $recovery /remove:d "*$sid" | Out-Null
    $env:LOCALAPPDATA=$prior
    Remove-Item -LiteralPath $temp -Recurse -Force
}

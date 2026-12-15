param([Parameter(Mandatory)][string]$Executable, [string]$ResultDirectory='smoke-results/portable')
$ErrorActionPreference='Stop'
. "$PSScriptRoot/windows-portable-copy.ps1"
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$result=(New-Item -ItemType Directory -Force $ResultDirectory).FullName
$scratch=Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
$cwd=(New-Item -ItemType Directory -Force (Join-Path $scratch 'unrelated cwd')).FullName
$vault=(New-Item -ItemType Directory (Join-Path $scratch 'vault 東京')).FullName
$legacyBase=(New-Item -ItemType Directory (Join-Path $scratch 'isolated localappdata')).FullName
$previous=$env:LOCALAPPDATA
$env:LOCALAPPDATA=$legacyBase
$children=[Collections.Generic.List[Diagnostics.Process]]::new()
function Start-Isolated([string]$Binary,[string]$Argument) {
    $options=@{FilePath=$Binary;WorkingDirectory=$cwd;PassThru=$true}
    if ($Argument) {$options.ArgumentList=$Argument}
    $p=Start-Process @options
    $children.Add($p)
    return $p
}
function Wait-Window($Child) {
    $deadline=[DateTime]::UtcNow.AddSeconds(35)
    do {
        $Child.Refresh()
        if ($Child.HasExited) {throw "Process exited prematurely: $($Child.ExitCode)"}
        if ($Child.MainWindowHandle -ne 0) {
            return [Windows.Automation.AutomationElement]::FromHandle($Child.MainWindowHandle)
        }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'Missing native window'
}
function Close-Editor($Child) {
    $w=Wait-Window $Child
    if ($w.Current.ClassName -eq '#32770' -or $Child.MainWindowTitle -cne 'NXMD') {throw 'Expected editable nxmd window'}
    if (!$Child.CloseMainWindow() -or !$Child.WaitForExit(15000) -or $Child.ExitCode -ne 0) {throw 'Failed graceful exit'}
}
function Assert-Refused($Child,[string]$Reason) {
    $w=Wait-Window $Child
    if ($w.Current.ClassName -ne '#32770') {throw 'Editing became available instead of a startup error'}
    $text=($w.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) |
        ForEach-Object {$_.Current.Name}) -join ' '
    if (!$text.Contains($Reason)) {throw "Wrong startup error. Expected $Reason. Received $text"}
    if (!$Child.CloseMainWindow() -or !$Child.WaitForExit(15000) -or $Child.ExitCode -eq 0) {throw 'Expected failed startup'}
}
try {
    $exe=Copy-PortableExecutable $Executable (Join-Path $scratch 'Clean extraction Я')
    $p=Start-Isolated $exe ("`""+$vault+"`"")
    $null=Wait-Window $p
    Assert-Refused (Start-Isolated $exe) 'Close other NXMD instances'
    Close-Editor $p
    $moved=Join-Path $scratch 'Relocated 東京'
    Move-Item -LiteralPath (Split-Path $exe) -Destination $moved
    $exe=Join-Path $moved 'nxmd.exe'
    $session=Join-Path $moved 'data/profile/session.json'
    $current=Get-Content $session -Raw|ConvertFrom-Json
    if ($current.version -ne 4 -or $current.PSObject.Properties.Name -notcontains 'window' -or $null -ne $current.window -or $current.carets -isnot [array] -or $current.carets.Count -ne 0 -or $current.vault.current -ne $vault -or $current.vault.explorer.Count -ne 0) {throw 'Session did not move with application'}
    Close-Editor (Start-Isolated $exe)
    $current=Get-Content $session -Raw|ConvertFrom-Json
    if ($current.version -ne 4 -or $current.PSObject.Properties.Name -notcontains 'window' -or $null -ne $current.window -or $current.carets -isnot [array] -or $current.carets.Count -ne 0 -or $current.vault.current -ne $vault -or $current.vault.explorer.Count -ne 0) {throw 'Relocated application lost vault'}
    if ((Get-ChildItem -Force $cwd) -or (Test-Path (Join-Path $legacyBase 'nxmd'))) {throw 'Unexpected application state outside portable root'}

    $blocked=Join-Path $scratch 'read only'
    $blockedExe=Copy-PortableExecutable $Executable $blocked
    $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    try {
        & icacls $blocked /deny "*${sid}:(WD,AD)" | Out-Null
        if ($LASTEXITCODE) {throw 'Cannot deny writes to disposable installation'}
        Assert-Refused (Start-Isolated $blockedExe) 'Cannot use portable data'
        if ((Test-Path (Join-Path $blocked 'data')) -or (Test-Path (Join-Path $legacyBase 'nxmd'))) {throw 'Unexpected fallback after denied write'}
    } finally { & icacls $blocked /remove:d "*$sid" | Out-Null }

    $legacy=Join-Path $legacyBase 'nxmd'
    $slot=(New-Item -ItemType Directory -Force (Join-Path $legacy 'recovery-v1/doc-test')).FullName
    [IO.File]::WriteAllText((Join-Path $slot 'lease'),'')
    Copy-Item $session (Join-Path $legacy 'session.json')
    $source="draft 東京`r`n"
    $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($source))).ToLowerInvariant()
    $draft=@{draft=@{version=1;vault=$vault;note='A.md';generation=5;baseline=$hash;text=$source;updated=@{secs_since_epoch=1;nanos_since_epoch=0}};text_sha256=$hash}
    $record=Join-Path $slot 'draft.json'
    $draft | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM $record
    $original=(Get-FileHash $record).Hash
    [IO.File]::WriteAllText((Join-Path $legacy 'foreign.txt'),'unrelated')
    $fresh=Join-Path $scratch 'Fresh import'
    $importExe=Copy-PortableExecutable $Executable $fresh
    $import=Start-Isolated $importExe '--migrate-legacy'
    if (!$import.WaitForExit(15000) -or $import.ExitCode -ne 0) {throw 'Production legacy import failed'}
    $imported=Join-Path $fresh 'data/profile'
    if ((Get-FileHash (Join-Path $imported 'recovery-v1/doc-test/draft.json')).Hash -ne $original -or
        (Get-FileHash (Join-Path $imported 'session.json')).Hash -ne (Get-FileHash (Join-Path $legacy 'session.json')).Hash -or
        (Test-Path (Join-Path $imported 'foreign.txt'))) {throw 'Import changed bytes or copied unrelated files'}
    Assert-Refused (Start-Isolated $importExe '--migrate-legacy') 'Portable profile already exists'
    Close-Editor (Start-Isolated $importExe)
    if ((Get-FileHash $record).Hash -ne $original -or (Get-FileHash (Join-Path $imported 'recovery-v1/doc-test/draft.json')).Hash -ne $original) {throw 'Pending draft lost after clean restart'}
    'PASS clean extraction, unrelated cwd, Unicode relocation, session reopen, exclusive owner, actual access denial, explicit migration, collision refusal, source and pending draft preservation.' |
        Set-Content (Join-Path $result 'portable-result.txt')
} finally {
    foreach ($child in $children) {if (!$child.HasExited) {$child.Kill();$child.WaitForExit()}}
    $env:LOCALAPPDATA=$previous
    Remove-Item -LiteralPath $scratch -Recurse -Force
}

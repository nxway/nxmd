# Run in a new pwsh -NoProfile -STA process per trial, on a private Windows CI desktop.
param(
    [Parameter(Mandatory)][string]$Package,
    [Parameter(Mandatory)][string]$Base,
    [Parameter(Mandatory)][string]$Report,
    [Parameter(Mandatory)][ValidateSet("yes","no")][string]$Original,
    [ValidateSet('regular','long','folder','portable')][string]$Mode='regular'
)
$ErrorActionPreference='Stop'
if(!$IsWindows -or !$env:RUNNER_TEMP -or !$env:GITHUB_ACTIONS -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows CI and STA required'}
. "$PSScriptRoot/desktop.ps1"
$out=[IO.Directory]::CreateDirectory($Report).FullName
$Base=[IO.Directory]::CreateDirectory($Base).FullName
if(@(Get-ChildItem -LiteralPath $Base -Force).Count -or (Test-Path -LiteralPath "$out/events.jsonl")){throw 'Expected fresh disposable trial paths'}
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$case="external-vault-$Mode"
if($Original -eq 'yes' -and $Mode -ne 'regular'){throw 'Only the regular mode applies to baseline'}
$env:NXMD_DIAGNOSTICS='verbose'
$ExpectedHash=(Get-Content -Raw -LiteralPath "$Package/package.json"|ConvertFrom-Json).executable_sha256
if($Original -eq 'yes' -and $ExpectedHash -ne 'bf8fc5a2619246d232821e3d1a3e5fa8691165e568a3a3b72d26233410a3768a'){throw 'Wrong baseline'}
$install=Join-Path $scratch 'portable'
if($Mode -eq 'portable'){
    $volume=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($Base))
    if($volume.DriveFormat -ine 'exfat'){throw 'Only a disposable exFAT profile'}
    $install=Join-Path $Base 'portable'
}
Copy-Item -LiteralPath $Package -Destination $install -Recurse
if(Test-Path -LiteralPath "$install/data"){throw 'Package includes application data'}
$binary=(Get-Item "$install/nxmd.exe").FullName
$config=(New-Item -ItemType Directory -Path "$install/data/profile" -Force).FullName
$session=Join-Path $config 'session.json'
$vault=(New-Item -ItemType Directory -Path "$Base/ART WORK").FullName
$heading='Start.md'
$first='Unrelated café 東京'
[IO.File]::WriteAllText("$vault\$heading",$first)
$folder='53. Studio Notes'
$target="$vault\$folder"
$title='Étude 東京'
$note="$target\$title.md"
$changed='Autumn café 東京'
$rename='Renamed 東京'
$new="$target\$rename.md"
$seed=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($heading)
    active=0;sidebar_width=238.0;sidebar_visible=$true;window=$null;carets=@()}
[IO.File]::WriteAllText($session,($seed|ConvertTo-Json -Depth 7))
Write-Observation setup @{seed=$seed;expected=$ExpectedHash;original=$Original;mode=$Mode;install=$install;folder=$folder;screen=$screen.ToString()}
function Start-App {
    if((Get-FileHash -LiteralPath $binary).Hash -ne $ExpectedHash){throw 'Wrong package before launch'}
    $script:proc=Start-Process -FilePath $binary -WorkingDirectory $scratch -PassThru
    Wait-Check 'main HWND' { $proc.Refresh(); $proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -eq 'nxmd' } 25
    $script:hwnd=$proc.MainWindowHandle
    $actual=(Get-FileHash -LiteralPath $proc.MainModule.FileName).Hash
    if($actual -ne $ExpectedHash -or $proc.MainModule.FileName -ne $binary){throw 'Wrong running process'}
    Write-Observation launch @{pid=$proc.Id;hwnd=$hwnd.ToInt64();sha256=$actual}
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Set-WindowSize
    Assert-Focus
}
function Confirm-Catalog([int]$rows,[int]$expanded) {
    $regex="Explorer catalog .* ready=true unreadable=0 rows=$rows expanded=$expanded\b"
    Wait-Check $regex {
        $log=Get-ChildItem -Path "$install/data/logs/nxmd-*-$($proc.Id).log"
        $log -and (((Read-SmokeSnapshot $log.FullName)) -match $regex)
    }
    Write-Observation catalog @{rows=$rows;expanded=$expanded}
}
function Confirm-Bytes([string]$path,[string]$expected){
    $digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
    Wait-Check "exact $path" { (Read-SmokeSnapshot $path -Hash) -ceq $digest } 6
    Write-Observation bytes @{path=$path;sha256=$digest}
}
function Confirm-Text([string]$expected){
    Send-Keys '^a'
    if(![string]::Equals((Get-Selection),$expected,[StringComparison]::Ordinal)){throw "Wrong active source, expected $expected"}
}
function Submit-Name([string]$text,[string]$label){
    Set-FieldText $text
    Confirm-Text $text
    Save-Frame "$label-filled"
    Send-Keys '{ENTER}'
    Save-Frame "$label-submitted"
}
function Assert-Session([string]$rel) {
    $s=Get-Content -Raw -LiteralPath $session|ConvertFrom-Json
    Write-Observation closed $s
    if($s.version -ne 5 -or $s.vault.current -cne $vault -or $s.tabs.Count -ne 2 -or $s.active -ne 1 -or $s.tabs[0] -cne $heading -or $s.tabs[1] -cne $rel){throw 'Wrong published tab paths or active tab'}
    if($s.vault.explorer.Count -ne 1 -or $s.vault.explorer[0].root -cne $vault -or $s.vault.explorer[0].expanded.Count -ne 1 -or $s.vault.explorer[0].expanded[0] -cne $folder){throw 'Wrong published expansion'}
    if(@(Get-ChildItem -Path "$config/recovery-v1/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Recovery slots left after clean close'}
}
$step='start'
try {
    if($Mode -in 'long','folder'){
        . "$PSScriptRoot/adjacent.ps1"
        if($Mode -eq 'long'){Test-LongRename}else{Test-FolderMove}
        Write-Observation end 'PASS'
        return
    }
    Start-App
    Confirm-Text $first
    Confirm-Catalog 1 0
    Save-Frame 'opened'
    $step='folder'
    Send-Keys '^+e'
    Send-Keys '{HOME}'
    Send-Keys '+{INSERT}'
    Submit-Name $folder 'folder'
    Confirm-Bytes "$vault\$heading" $first
    if($Original -eq 'yes' -and ![IO.Directory]::Exists($target)){
        # A retained inline field is only refusal evidence. Review its original
        # first screenshot to identify the message rather than inferring it.
        Confirm-Text $folder
        if(@(Get-ChildItem -LiteralPath $vault -Force).Count -ne 1){throw 'Unexpected entry after refusal'}
        Send-Keys '{ESC}'
        Stop-NativeApp
        Write-Observation end 'ORIGINAL_FOLDER_REFUSED'
        return
    }
    Wait-Check 'folder materialized' { [IO.Directory]::Exists($target) }
    Confirm-Catalog 2 0
    $step='note'
    Send-Keys '{HOME}'
    Send-Keys '{INSERT}'
    Submit-Name $title 'nested'
    Confirm-Bytes $note ''
    Confirm-Catalog 3 1
    $step='save'
    Set-FieldText $changed
    Confirm-Text $changed
    Send-Keys '^s'
    Confirm-Bytes $note $changed
    Save-Frame 'saved'
    $step='rename'
    Send-Keys '^+e'
    Send-Keys '{F2}'
    Submit-Name $rename 'rename'
    Confirm-Bytes $new $changed
    if(Test-Path -LiteralPath $note){throw 'Source still present after rename'}
    Confirm-Bytes "$vault\$heading" $first
    Stop-NativeApp
    $step='restart'
    Assert-Session "$folder\$rename.md"
    Start-App
    Confirm-Text $changed
    Confirm-Catalog 3 1
    Save-Frame 'reopened'
    $step='occupied'
    Send-Keys '^+e'
    Send-Keys '{HOME}'
    Send-Keys '{INSERT}'
    Submit-Name $rename 'occupied'
    Confirm-Text $rename
    Confirm-Bytes $new $changed
    Send-Keys '{ESC}'
    if(@(Get-ChildItem -LiteralPath $target -Force).Count -ne 1){throw 'Unexpected duplicate destination'}
    Confirm-Bytes "$vault\$heading" $first
    Stop-NativeApp
    Assert-Session "$folder\$rename.md"
    Write-Observation end 'PASS'
} catch {
    Write-Observation failure @{step=$step;message=$_.Exception.Message;stack=$_.ScriptStackTrace}
    try{if($proc -and !$proc.HasExited){Save-Frame failure}}catch{Write-Observation captureFailure $_.Exception.Message}
    throw
} finally {
    if($proc -and !$proc.HasExited){$proc.Kill();[void]$proc.WaitForExit(8000)}
    Copy-Item -LiteralPath "$install/data" -Destination "$out/portable-data" -Recurse
    $listing=@(Get-ChildItem -LiteralPath $vault -Force -Recurse | ForEach-Object {
        [ordered]@{path=$_.FullName;directory=$_.PSIsContainer;sha256=$(if(!$_.PSIsContainer){(Get-FileHash -LiteralPath $_.FullName).Hash})}
    })
    Write-Observation finalListing $listing
}

# Run in a new pwsh -NoProfile -STA process per trial, on a private Windows CI desktop.
param(
    [Parameter(Mandatory)][string]$Package,
    [Parameter(Mandatory)][string]$Base,
    [Parameter(Mandatory)][string]$Report,
    [Parameter(Mandatory)][ValidateSet("exfat","ntfs")][string]$Filesystem
)
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Only for a disposable Windows runner'}
$volume=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($Base))
if($volume.DriveFormat -ine $Filesystem){throw 'Wrong test filesystem'}
$ErrorActionPreference='Stop'
if(!$IsWindows -or !$env:RUNNER_TEMP -or !$env:GITHUB_ACTIONS -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows CI and STA required'}
. "$PSScriptRoot/desktop.ps1"
$out=[IO.Directory]::CreateDirectory($Report).FullName
$Base=[IO.Directory]::CreateDirectory($Base).FullName
if(@(Get-ChildItem -LiteralPath $Base -Force).Count -or (Test-Path -LiteralPath "$out/events.jsonl")){throw 'Expected fresh disposable trial paths'}
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$case="image-paste-$Filesystem"
$env:NXMD_DIAGNOSTICS='verbose'
$ExpectedHash=(Get-Content -Raw -LiteralPath "$Package/package.json"|ConvertFrom-Json).executable_sha256
$install=Join-Path $scratch 'portable'
Copy-Item -LiteralPath $Package -Destination $install -Recurse
if(Test-Path -LiteralPath "$install/data"){throw 'Package includes application data'}
$binary=(Get-Item "$install/nxmd.exe").FullName
$config=(New-Item -ItemType Directory -Path "$install/data/profile" -Force).FullName
$session=Join-Path $config 'session.json'
$vault=(New-Item -ItemType Directory -Path "$Base/ART WORK").FullName
$folder='Studio 東京'
$heading="$folder\Verse.md"
$dir=(New-Item -ItemType Directory -Path "$vault/$folder").FullName
$note="$vault\$heading"
$before="abcDEFG`r`nnext 東京"
$once="abc![](image-2.png)`r`nnext 東京"
$twice=$once+"`n![](image-3.png)`n"
[IO.File]::WriteAllText($note,$before)
[IO.File]::WriteAllText("$vault\Other.md","Unrelated café")
Copy-Item -LiteralPath $note -Destination "$out/before.md"
$seed=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($heading)
    active=0;sidebar_width=238.0;sidebar_visible=$true;window=$null;carets=@()}
[IO.File]::WriteAllText($session,($seed|ConvertTo-Json -Depth 7))
Write-Observation setup @{seed=$seed;expected=$ExpectedHash;filesystem=$volume.DriveFormat;install=$install;screen=$screen.ToString()}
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
function Confirm-Bytes([string]$path,[string]$expected){
    $digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
    Wait-Check "exact $path" { (Read-SmokeSnapshot $path -Hash) -ceq $digest } 18
    Write-Observation bytes @{path=$path;sha256=$digest}
}
function New-Swatch([int]$w,[int]$h,[Drawing.Color]$color,[string]$path){
    $bmp=[Drawing.Bitmap]::new($w,$h)
    try{
        $g=[Drawing.Graphics]::FromImage($bmp)
        try{$g.Clear($color)}finally{$g.Dispose()}
        if($path){$bmp.Save($path,[Drawing.Imaging.ImageFormat]::Png)}
        else{
            Assert-Focus
            [Windows.Forms.Clipboard]::SetImage($bmp)
            if(![Windows.Forms.Clipboard]::ContainsImage()){throw 'Clipboard setup failed'}
            Write-Observation clipboard @{width=$w;height=$h;color=$color.Name}
        }
    }finally{$bmp.Dispose()}
}
function Confirm-Image([int]$index,[int]$w,[int]$h,[Drawing.Color]$color){
    $path="$dir\image-$index.png"
    $bmp=[Drawing.Bitmap]::new($path)
    try{
        if($bmp.Width -ne $w -or $bmp.Height -ne $h -or $bmp.RawFormat.Guid -ne [Drawing.Imaging.ImageFormat]::Png.Guid){throw "Wrong PNG geometry/format $path"}
        for($y=0;$y -lt $h;$y++){
            for($x=0;$x -lt $w;$x++){
                if($bmp.GetPixel($x,$y).ToArgb() -ne $color.ToArgb()){throw "Wrong pixels $path [$x,$y]"}
            }
        }
    }finally{$bmp.Dispose()}
    $hash=(Get-FileHash -LiteralPath $path).Hash
    Write-Observation image @{name=$path;width=$w;height=$h;color=$color.Name;sha256=$hash}
    return $hash
}
function Confirm-Contents {
    # Seeing replacement bytes precedes the journal's final verification and removal.
    Wait-Check 'save journal retired' { [IO.Directory]::GetFileSystemEntries($dir,'.nxmd-save-*').Length -eq 0 } 6
    Confirm-Bytes "$vault\Other.md" "Unrelated café"
    foreach($name in $hashes.Keys){
        if((Read-SmokeSnapshot "$dir\$name" -Hash) -cne $hashes[$name]){throw "Modified existing image $name"}
    }
    $expected=@("Other.md",$folder,$heading)+@($hashes.Keys|ForEach-Object{"$folder\$_"})
    $actual=@(Get-ChildItem -LiteralPath $vault -Force -Recurse|ForEach-Object{[IO.Path]::GetRelativePath($vault,$_.FullName)})
    Write-Observation listing @{stage=$step;actual=$actual;expected=$expected}
    if(Compare-Object -ReferenceObject $expected -DifferenceObject $actual -CaseSensitive){throw "Unexpected file or scratch entry after $step"}
}
$step='collision'
try{
    New-Swatch 40 25 Orange "$dir\image-1.png"
    $hashes=@{'image-1.png'=Confirm-Image 1 40 25 Orange}
    Copy-Item -LiteralPath "$dir\image-1.png" -Destination "$out/preexisting.png"
    Confirm-Contents
    $step='selection'
    Start-App
    Send-Keys '^{HOME}'
    Send-Keys '{RIGHT 3}'
    Send-Keys '+{END}'
    if((Get-Selection) -cne 'DEFG'){throw 'Selection fixture mismatch'}
    Save-Frame 'selection'
    $step='first-paste'
    New-Swatch 72 48 Lime
    Send-Keys '^v'
    Confirm-Bytes $note $once
    $hashes['image-2.png']=Confirm-Image 2 72 48 Lime
    Send-Keys '^s'
    Confirm-Bytes $note $once
    Confirm-Contents
    Copy-Item -LiteralPath $note -Destination "$out/once.md"
    Save-Frame 'first'
    $step='second-paste'
    Send-Keys '^{END}'
    New-Swatch 52 36 Magenta
    Send-Keys '^v'
    Confirm-Bytes $note $twice
    $hashes['image-3.png']=Confirm-Image 3 52 36 Magenta
    Confirm-Contents
    Save-Frame 'second'
    $step='undo'
    Send-Keys '^z'
    Confirm-Bytes $note $once
    Confirm-Contents
    $step='redo'
    Send-Keys '^y'
    Confirm-Bytes $note $twice
    Confirm-Contents
    Save-Frame 'redo'
    $step='close'
    Stop-NativeApp
    Confirm-Bytes $note $twice
    Confirm-Contents
    if(@(Get-ChildItem -Path "$config/recovery-v1/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Recovery slots left after clean close'}
    Write-Observation end 'PASS'
} catch {
    Write-Observation failure @{step=$step;message=$_.Exception.Message;stack=$_.ScriptStackTrace}
    try{if($proc -and !$proc.HasExited){Save-Frame failure}}catch{Write-Observation captureFailure $_.Exception.Message}
    throw
} finally {
    if($proc -and !$proc.HasExited){$proc.Kill();[void]$proc.WaitForExit(8000)}
    Copy-Item -LiteralPath "$install/data" -Destination "$out/portable-data" -Recurse
    Copy-Item -LiteralPath $vault -Destination "$out/after" -Recurse -Force
    $listing=@(Get-ChildItem -LiteralPath $vault -Force -Recurse | ForEach-Object {
        [ordered]@{path=$_.FullName;directory=$_.PSIsContainer;sha256=$(if(!$_.PSIsContainer){(Get-FileHash -LiteralPath $_.FullName).Hash})}
    })
    Write-Observation finalListing $listing
}


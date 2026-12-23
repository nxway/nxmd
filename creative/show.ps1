param([string]$Case,[switch]$Baseline)
$ErrorActionPreference='Stop'
if(!$IsWindows -or !$env:RUNNER_TEMP -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows STA required'}
if($Case -in 'quickthreads','searchthreads'){
    if($Case -eq 'searchthreads'){$Baseline=!$Baseline}
    $bin=if ($Baseline) {'baseline'}else{'artifacts'}
    $role=if ($Baseline) {'prior'}else{'archive'}
    $out="results/$role-$Case"
    $pin=Get-Content "authentication/$role.json" -Raw|ConvertFrom-Json
    if ((Get-FileHash "./$bin/nxmd.exe").Hash -ne $pin.exe) {throw 'Identity mismatch'}
    $src=Get-Content -Raw ./scripts/windows-smoke.ps1
    $which=if($Case -eq 'quickthreads'){'quick-open'}else{'vault-search'}
    $helper=Get-Content -Raw "./scripts/windows-$which.ps1"
    if($which -eq 'quick-open'){
        $stamp='$resources+=Resources ($i+1)'
        $helper=$helper.Replace($stamp,($stamp+';Thread-Census ($i+1)'))
        $helper=$helper.Replace('# Verify focus was restored',("Observe-After`n# Verify focus was restored"))
        $params=@('-QuickOpenFiles','1000')
    }else{
        $helper=[regex]::Replace($helper,'(?m)^(\s*\$resources\+?=\s*@?\(?Res (.+?)(\))?)\r?$',{param($m) $m.Groups[1].Value+';Thread-Census '+$m.Groups[2].Value})
        $stamp="`$resources+=Res 'idle control';Thread-Census 'idle control'"
        if(!$helper.Contains($stamp)){throw 'no idle stage'}
        $helper=$helper.Replace($stamp,$stamp+"`nObserve-After")
        $params=@('-VaultSearchFiles','250')
    }
    if(!$helper.Contains('Observe-After') -or !$helper.Contains('Thread-Census')){throw 'No thread hooks'}
    $src.Replace("windows-$which.ps1","observed-$which.ps1")|Set-Content ./scripts/windows-smoke-observed.ps1
    ('. ./creative/thread-observation.ps1'+"`n"+$helper)|Set-Content "./scripts/observed-$which.ps1"
    pwsh -NoLogo -NoProfile -STA -File ./scripts/windows-smoke-observed.ps1 -Executable "./$bin/nxmd.exe" -ResultDirectory $out @params
    exit $LASTEXITCODE
}
if ($Case -eq 'smoke') {
    $bin=if ($Baseline) {'baseline'}else{'artifacts'}
    $role=if ($Baseline) {'prior'}else{'archive'}
    $out="results/$role-smoke"
    $pin=Get-Content "authentication/$role.json" -Raw|ConvertFrom-Json
    if ((Get-FileHash "./$bin/nxmd.exe").Hash -ne $pin.exe) {throw 'Identity mismatch'}
    $src=Get-Content -Raw ./scripts/windows-smoke.ps1
    $witness=@'
        try {
            $focused=[Windows.Automation.AutomationElement]::FocusedElement
            $value=$focused.GetCurrentPropertyValue([Windows.Automation.ValuePattern]::ValueProperty)
            $session=Read-SmokeSnapshot (Join-Path $config 'session.json')
            @{process=$process.Id;focusedPid=$focused.Current.ProcessId;title=$focused.Current.Name;observed=$value;requested=$path;same=($path -ceq $value);vault=$vault.FullName;persisted=($session|ConvertFrom-Json).vault} | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'typed.jsonl')
        } catch { Write-Warning $_ }
        Invoke-DialogButton 'Save'
'@
    $guard="        Invoke-DialogButton 'Save'"
    if(!$src.Contains($guard)){throw 'Missing hook'}
    $src.Replace($guard,$witness)|Set-Content ./scripts/windows-smoke-observed.ps1
    pwsh -NoLogo -NoProfile -STA -File ./scripts/windows-smoke-observed.ps1 -Executable "./$bin/nxmd.exe" -ResultDirectory $out
    exit $LASTEXITCODE
}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
$role=if($Baseline){'prior'}else{'archive'}
$pin=Get-Content "authentication/$role.json" -Raw|ConvertFrom-Json
$ExpectedHash=$pin.exe
if($pin.observedRun -ne $env:GITHUB_RUN_ID -or $pin.driver -ne $env:GITHUB_SHA){throw 'wrong provenance'}
$base=if($Baseline){'baseline'}else{'artifacts'}
$out=(New-Item -ItemType Directory -Path "results/$role-$Case" -Force).FullName
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$install=Join-Path $scratch NXMD
Copy-Item -Recurse $base $install
$binary=(Get-Item "$install\nxmd.exe").FullName
if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'package mismatch'}
$config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
$session=Join-Path $config 'session.json'
$prefs=Join-Path $install 'data/settings.json'
$vault="$scratch\Coast journal"
Copy-Item -Recurse 'creative/Coast journal' $vault
$names=@('West Head.md','Tide chart.md','Coast walk.md')
function Seed([string[]]$Nameset) {
    $s=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=$Nameset
        active=0;sidebar_width=238.0;sidebar_visible=$true;window=$null;carets=@()}
    [IO.File]::WriteAllText($session,($s|ConvertTo-Json -Depth 7))
}
function Compare-Selection([string]$expect){
    $actual=Get-Selection
    if(![string]::Equals($actual,$expect,[StringComparison]::Ordinal)){throw "clipboard mismatch, expected [$expect] got [$actual]"}
}
function Paste-Literal([string]$text){
    [Windows.Forms.Clipboard]::SetText($text)
    Send-Keys '^v'
}
function At([int]$x,[int]$y) {
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($client.X+$x,$client.Y+$y)
    Start-Sleep -Milliseconds 80
}
function Shot([string]$name) {
    At 16 ($client.Height-11)
    Save-Frame $name
}
function Tap([int]$x,[int]$y){Invoke-Click ($client.X+$x) ($client.Y+$y)}
function Burst([int]$x,[int]$y,[int]$n) {
    Assert-Focus
    At $x $y
    1..$n|ForEach-Object{
        [S5Gui]::mouse_event(2,0,0,0,0)
        Start-Sleep -Milliseconds 38
        [S5Gui]::mouse_event(4,0,0,0,0)
        Start-Sleep -Milliseconds 55
    }
}
function Drag([int]$x,[int]$y,[int]$to,[int]$end,[string]$name){
    Assert-Focus
    At $x $y
    [S5Gui]::mouse_event(2,0,0,0,0)
    try{
       foreach($t in 0.1,0.3,0.5,0.7,0.9,1){
           At ($x+($to-$x)*$t) ($y+($end-$y)*$t)
       }
       if($name){Save-Frame $name}
    }finally{[S5Gui]::mouse_event(4,0,0,0,0)}
    Start-Sleep -Milliseconds 190
}
function Scene{
    Seed $names
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Shot hero
    Send-Keys '^p'
    Shot quick
    Send-Keys 'tide'
    Shot choose
    Send-Keys '{ENTER}'
    Shot chart
    At 441 255
    Save-Frame hover
    Tap 419 256
    Shot cell
    Send-Keys '+{F10}'
    Save-Frame menu
    Send-Keys '{ESC}'
    Tap 714 21
    Shot trail
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 5}'
    Shot beforemove
    Send-Keys '%{DOWN}'
    Shot aftermove
    Send-Keys '^z'
    Shot undomove
    Send-Keys '^{END}'
    Send-Keys '{ENTER}'
    Shot blank
    Paste-Literal 'Look for '
    Shot text
    Paste-Literal '**swifts**'
    Shot raw
    Paste-Literal ' above the bay.'
    Shot bold
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Shot preview
    Tap 327 22
    Shot west
    Drag 704 22 315 22 dragging
    Shot reordered
    Send-Keys '^+f'
    Send-Keys 'light'
    Start-Sleep -Milliseconds 400
    Shot search
    Send-Keys '{ESC}'
    Send-Keys '^p'
    Send-Keys 'sound'
    Send-Keys '{ENTER}'
    Shot code
    Stop-NativeApp
}
function Customize{
    Seed $names
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Shot graphite
    Open-Settings
    Shot settings
    Invoke-Panel 425 138
    Shot dark
    Invoke-Panel 581 138
    Shot bright
    Invoke-Panel 738 138
    Shot custom
    Invoke-Panel 228 290
    Shot picker
    Invoke-Panel 217 318
    Set-FieldText '#182634'
    Shot hex
    Invoke-Panel 784 554
    Shot customSaved
    if(!(Test-Path $prefs)){throw 'no settings'}
    Open-Settings
    Invoke-Panel 70 101
    Shot editor
    Invoke-Panel 803 117
    Invoke-Panel 803 157
    Shot spacing
    Invoke-Panel 660 77
    Shot fonts
    Send-Keys '{ESC}'
    Send-Keys '{ESC}'
    if(!(Test-Path $prefs)){throw 'missing preferences'}
    Stop-NativeApp
    Start-NativeApp 'bright'
    Send-Keys '{DOWN 2}'
    Shot lightNote
    Open-Settings
    Invoke-Panel 70 209
    Shot about
    Invoke-Panel 70 137
    Shot attachments
    Send-Keys '{ESC}'
    Stop-NativeApp
    Start-NativeApp 'dark'
    Shot darkNote
    Stop-NativeApp
}
function Playback{
    Seed @('Moon phases.md','Tide chart.md','Coast walk.md')
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Shot moon
    $watch=[Diagnostics.Stopwatch]::StartNew()
    foreach($n in 0..27){
        while($watch.ElapsedMilliseconds -lt 120*$n){Start-Sleep -Milliseconds 5}
        Assert-Focus
        $img=[Drawing.Bitmap]::new($client.Width,$client.Height)
        $g=[Drawing.Graphics]::FromImage($img)
        try{
            $g.CopyFromScreen($client.Location,[Drawing.Point]::Empty,$img.Size)
            $file='moon{0:D2}.png' -f $n
            $img.Save("$out/$file",[Drawing.Imaging.ImageFormat]::Png)
            Write-Observation playback @{file=$file;ms=$watch.ElapsedMilliseconds;sha=(Get-FileHash "$out/$file").Hash}
        }finally{$g.Dispose();$img.Dispose()}
    }
    Stop-NativeApp
}
function Quotes{
    $file="$vault\Logbook.md"
    $first='> Leave time to watch the water.'
    $text=@($first,'> Two swifts over the headland.','> > The wind has turned.','>','>No space','> **Waves** at [West Head](West%20Head.md)','> 東京 · é · مرحبا · 🌊','','> [!NOTE] Shelter','> The old pier is closed.','','```text','> Literal inside code','```','',('> '+('Look for white foam along the edge of the reef. '*5)))
    $source=($text -join "`n")
    [IO.File]::WriteAllText($file,$source)
    $original=(Get-FileHash $file).Hash
    Seed @('Logbook.md','West Head.md')
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{END}'
    Shot reading
    Send-Keys '+{HOME}'
    Shot body
    Compare-Selection $first.Substring(2)
    Send-Keys '+{HOME}'
    Shot complete
    Compare-Selection $first
    Send-Keys '{RIGHT}'
    Shot cleared
    Send-Keys '{HOME}'
    Shot home
    Send-Keys '{HOME}'
    Shot prefix
    Send-Keys '+{RIGHT}'
    Shot partial
    Compare-Selection '>'
    Send-Keys '+{RIGHT}'
    Shot exact
    Compare-Selection '> '
    Send-Keys '+{END}'
    Shot forward
    Compare-Selection $first
    Send-Keys '^a'
    Shot all
    Compare-Selection $source
    Send-Keys '^{END}'
    Shot wrapped
    Send-Keys '^a'
    Shot wrappedSelected
    Compare-Selection $source
    Send-Keys '^{HOME}'
    Send-Keys '{END}'
    Burst 312 135 2
    Shot word
    Compare-Selection 'Leave'
    Burst 312 135 3
    Shot triple
    Compare-Selection ($first+"`n")
    Drag 552 135 281 135 drag
    Shot dragged
    # A same-row drag ending on the painted gutter maps to the first body byte.
    Compare-Selection $first.Substring(2)
    Drag 552 135 284 92 outward
    Shot outwardDone
    Compare-Selection $first
    Drag 552 160 552 135 across
    Shot acrossDone
    Compare-Selection ("`n"+$text[1])
    Send-Keys '^{HOME}'
    Send-Keys '+{RIGHT 2}'
    Send-Keys '^x'
    Shot cut
    if([Windows.Forms.Clipboard]::GetText() -cne '> '){throw 'cut'}
    Send-Keys '^v'
    Shot pasted
    Send-Keys '^{HOME}'
    Send-Keys '{DELETE}'
    Shot delete
    Send-Keys '^z'
    Send-Keys '^y'
    Shot redo
    Send-Keys '^z'
    Send-Keys '^{HOME}'
    Send-Keys '{RIGHT}'
    Send-Keys '{BACKSPACE}'
    Shot backspace
    Send-Keys '^z'
    Send-Keys '^a'
    Compare-Selection $source
    Send-Keys '^s'
    Wait-Check 'exact original' { (Read-SmokeSnapshot $file -Hash) -eq $original }
    Stop-NativeApp
    if((Get-FileHash $file).Hash -ne $original){throw 'changed source'}
    Write-Observation source @{sha=$original;length=$source.Length}
}

function Upgrade {
    $old=Join-Path $scratch Alpha
    gh release download v0.4.0-alpha --repo nxway/nxmd --pattern 'nxmd-v0.4.0-alpha-windows-x64.zip' --dir $scratch
    $z="$scratch\nxmd-v0.4.0-alpha-windows-x64.zip"
    if($LASTEXITCODE -or (Get-FileHash $z).Hash -ne '221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542'){throw 'alpha archive'}
    Expand-Archive -LiteralPath $z -DestinationPath $old
    $betaHash=$ExpectedHash
    $betaBin=$binary
    $script:ExpectedHash='8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b'
    $script:binary=(Get-Item "$old\nxmd.exe").FullName
    New-Item "$old/data/profile" -Force -ItemType Directory|Out-Null
    $legacy="$old/data/profile/session.json"
    $s=[ordered]@{vault=$vault;recent=@($vault);tabs=$names;active=0;sidebar_width=238.0;sidebar_visible=$true}
    [IO.File]::WriteAllText($legacy,($s|ConvertTo-Json -Depth 7))
    $original=(Get-FileHash "$vault/West Head.md").Hash
    Start-NativeApp
    Shot alpha
    Tap 534 23
    Wait-Check 'alpha publication' { (Read-SmokeSnapshot $legacy|ConvertFrom-Json).active -eq 1 }
    Stop-NativeApp
    $pre=(Get-FileHash $legacy).Hash
    Copy-Item $legacy "$out/original.json"
    Copy-Item "$old/data/*" "$install/data" -Recurse -Force
    $script:ExpectedHash=$betaHash
    $script:binary=$betaBin
    Start-NativeApp
    Shot beforeUpgrade
    Stop-NativeApp
    if((Get-Content $session -Raw|ConvertFrom-Json).version -or (Test-Path "$config/session.v1.backup.json")){throw 'implicit migration'}
    $inputHash=(Get-FileHash $session).Hash
    Copy-Item $session "$out/before.json"
    if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'upgrade image mismatch'}
    $job=Start-Process $binary -ArgumentList '--upgrade-session' -PassThru
    if(!$job.WaitForExit(15000) -or $job.ExitCode){throw 'upgrade failed'}
    if((Get-FileHash "$config/session.v1.backup.json").Hash -ne $inputHash){throw 'backup bytes'}
    Start-NativeApp
    Shot upgraded
    $s=Get-Content $session -Raw|ConvertFrom-Json
    if($s.version -ne 5 -or $s.vault.current -cne $vault -or $s.active -ne 1 -or ($s.tabs -join '|') -cne ($names -join '|')){throw 'v5 mismatch'}
    Stop-NativeApp
    Copy-Item $session "$out/after.json"
    Copy-Item "$config/session.v1.backup.json" "$out/"
    if((Get-FileHash $legacy).Hash -ne $pre -or (Get-FileHash "$vault/West Head.md").Hash -ne $original){throw 'alpha data or note changed'}
    Write-Observation upgrade @{oldSession=$pre;preimage=$inputHash;beta=$betaHash;note=$original}
}
function ShellCheck{
    Seed $names
    Start-NativeApp
    Shot launch
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class IconProof {
 [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
 public struct Info{
    public IntPtr hIcon;
    public int iIcon;
    public uint attrs;
    [MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)] public string name;
    [MarshalAs(UnmanagedType.ByValTStr,SizeConst=80)] public string type;
 }
 [DllImport("shell32",CharSet=CharSet.Unicode)] static extern IntPtr SHGetFileInfo(string path,uint attr,out Info info,int size,uint flags);
 [DllImport("user32",EntryPoint="GetClassLongPtrW")] public static extern IntPtr GetClassLongPtr(IntPtr h,int slot);
 [DllImport("user32")] public static extern bool DestroyIcon(IntPtr h);
 public static IntPtr Query(string path,bool small){
    Info data;
    if(SHGetFileInfo(path,0,out data,Marshal.SizeOf(typeof(Info)),(uint)(0x100+(small?1:0)))==IntPtr.Zero) throw new Exception("No icon");
    return data.hIcon;
 }
}
'@
    $place=New-Item -ItemType Directory "$scratch/Shortcuts"
    $lnk=Join-Path $place.FullName NXMD.lnk
    $shortcut=(New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $shortcut.TargetPath=$binary
    $shortcut.WorkingDirectory=$install
    $shortcut.Save()
    function IconImage([IntPtr]$h,[string]$name){
        Write-Observation handle @{name=$name;value=$h.ToInt64()}
        if($h -eq [IntPtr]::Zero){Write-Observation unavailable $name;return}
        $ico=[Drawing.Icon]::FromHandle($h)
        $bmp=$ico.ToBitmap()
        try{
            $bmp.Save("$out/$name.png",[Drawing.Imaging.ImageFormat]::Png)
            Write-Observation icon @{file=$name;w=$bmp.Width;h=$bmp.Height}
        }finally{$bmp.Dispose();$ico.Dispose()}
    }
    foreach($size in 0,1,2) {
        $h=[S5Gui]::SendMessage($hwnd,127,[IntPtr]$size,[IntPtr]::Zero)
        IconImage $h "wm-$size"
    }
    IconImage ([IconProof]::GetClassLongPtr($hwnd,-14)) classLarge
    IconImage ([IconProof]::GetClassLongPtr($hwnd,-34)) classSmall
    if(!(Test-Path -LiteralPath $lnk)){throw 'Missing shortcut'}
    foreach($item in 'app','link'){
        $target=if($item -eq 'link'){$lnk}else{$binary}
        foreach($small in $true,$false){
            $target=(Get-Item -LiteralPath $target).FullName
            Write-Observation request @{type=$item;small=$small;filename=(Split-Path $target -Leaf)}
            $h=[IconProof]::Query($target,$small)
            try{IconImage $h "$item-$small"}finally{[void][IconProof]::DestroyIcon($h)}
        }
    }
    $task=[Windows.Forms.Screen]::PrimaryScreen.Bounds
    if($task.Bottom -gt $screen.Bottom){
        $strip=[Drawing.Bitmap]::new($screen.Width,$task.Bottom-$screen.Bottom)
        $gfx=[Drawing.Graphics]::FromImage($strip)
        try{$gfx.CopyFromScreen(0,$screen.Bottom,0,0,$strip.Size);$strip.Save("$out/taskbar.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$gfx.Dispose();$strip.Dispose()}
    }
    try{
        $sh=New-Object -ComObject Shell.Application
        $sh.Open($place.FullName)
        Start-Sleep -Seconds 2
        $window=$sh.Windows()|Where-Object {$_.Document.Folder.Self.Path -eq $place.FullName}|Select-Object -First 1
        if(!$window){throw 'Explorer unavailable'}
        $id=[IntPtr]$window.HWND
        [void][S5Gui]::MoveWindow($id,4,4,848,575,$true)
        [void][S5Gui]::SetForegroundWindow($id)
        foreach($mode in 4,1){
            $window.Document.CurrentViewMode=$mode
            Start-Sleep -Milliseconds 990
            if([S5Gui]::GetForegroundWindow() -ne $id){throw 'Explorer not foreground'}
            $box=Get-ClientBounds $id
            $image=[Drawing.Bitmap]::new($box.Width,$box.Height)
            $graphics=[Drawing.Graphics]::FromImage($image)
            try{$graphics.CopyFromScreen($box.Location,[Drawing.Point]::Empty,$image.Size);$image.Save("$out/Explorer-$mode.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$graphics.Dispose();$image.Dispose()}
        }
        $window.Quit()
    }catch{Write-Observation unavailable $_.Exception.Message}
    Stop-NativeApp
    # Fresh hosted image only. A real shortcut with its own desktop icon.
    if($env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Hosted only'}
    $desktop=[Environment]::GetFolderPath('DesktopDirectory')
    $dst=Join-Path $desktop 'NXMD.lnk'
    if(Test-Path $dst){throw 'Desktop already in use'}
    [IO.File]::Copy($lnk,$dst,$false)
    (New-Object -ComObject Shell.Application).MinimizeAll()
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(700,675)
    Start-Sleep -Seconds 2
    $strip=[Drawing.Bitmap]::new(220,$screen.Height)
    $gfx=[Drawing.Graphics]::FromImage($strip)
    try{$gfx.CopyFromScreen(0,0,0,0,$strip.Size);$strip.Save("$out/desktop.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$gfx.Dispose();$strip.Dispose()}
}
function EditDemo {
    Seed @('Tide chart.md','Coast walk.md','West Head.md')
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Shot tide
    $inputfile=Join-Path $vault 'Tide chart.md'
    $source=[IO.File]::ReadAllText($inputfile)
    $wanted=$source.Replace('14:15 | N |','14:15 | NW |')
    if($wanted -ceq $source){throw 'unexpected initial content'}
    Tap 656 353
    Shot wind
    Send-Keys '+w'
    Shot northwest
    Send-Keys '+{F10}'
    Save-Frame options
    Send-Keys '{ESC}'
    Send-Keys '^s'
    Shot updated
    if($Case -eq 'cell'){
        Copy-Item $inputfile "$out/Saved.md"
        Stop-NativeApp
        $expected=[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($wanted))
        $observed=[Convert]::ToBase64String([IO.File]::ReadAllBytes($inputfile))
        if ($observed -cne $expected){throw 'Table bytes differ'}
        Write-Observation source @{sha=(Get-FileHash $inputfile).Hash;match=$true}
        return
    }
    Tap 563 22
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 3}{END}'
    Shot writing
    Paste-Literal ' Bring a '
    Shot phrase
    Paste-Literal '**compass**'
    Shot emphasis
    Paste-Literal ' and a map.'
    Shot finished
    Send-Keys '{DOWN}'
    Shot read
    Stop-NativeApp
}
try{
    Write-Observation identity $pin
    switch($Case){
        'type'{EditDemo}
        'cell'{EditDemo}
        'gallery'{Scene}
        'customize'{Customize}
        'animation'{Playback}
        'quotes'{Quotes}
        'shell'{ShellCheck}
        'upgrade'{Upgrade}
        default{throw 'unknown scenario'}
    }
    Write-Observation complete $Case
}catch{
    Write-Observation failure $_.Exception.Message
    try {if($proc -and !$proc.HasExited){Save-Frame failure}}catch{}
    throw
}finally{
    if($proc -and !$proc.HasExited){$proc.Kill()}
    if(Test-Path $session){Copy-Item $session "$out/session.json"}
    if(Test-Path $prefs){Copy-Item $prefs "$out/settings.json"}
}


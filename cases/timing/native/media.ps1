param([string]$Mode,[string]$Side='current',[int]$Round=1)
$case="$Mode-$Side-$Round"
$prev=$Side -eq 'prior'
$package=if($prev){(Resolve-Path baseline/nxmd.exe).Path}else{(Resolve-Path artifacts/nxmd.exe).Path}
$ExpectedHash=if($prev){(Get-Content authentication/prior.json -Raw|ConvertFrom-Json).exe}else{(Get-Content authentication/archive.json -Raw|ConvertFrom-Json).exe}
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/markers.ps1"
function Frames([string]$label,[int]$count=10) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    foreach($kk in 1..$count){
        $m=Read-MediaFrame "$label-$kk" $timer
        Start-Sleep -Milliseconds 140
    }
}
function Sample-Idle([string]$name,[int]$duration){
    Phase $name
    $w=[Diagnostics.Stopwatch]::StartNew()
    while($w.Elapsed.TotalSeconds -lt $duration){
        if($proc.HasExited -or $counter.err){throw 'process or counter exited'}
        Start-Sleep -Milliseconds ([math]::Max(1,[math]::Min(30000,$duration*1000-$w.ElapsedMilliseconds)))
    }
    Phase "after-$name"
}
function Cover([string]$label,[bool]$full) {
    $form=[Windows.Forms.Form]::new()
    $form.FormBorderStyle='None'
    $form.ShowInTaskbar=$false
    $form.StartPosition='Manual'
    $form.Bounds=if($full){$client}else{[Drawing.Rectangle]::new($screen.Right-4,$screen.Bottom-4,2,2)}
    $form.TopMost=$true
    try {
        $form.Show()
        $form.Activate()
        [void][S5Gui]::SetForegroundWindow($form.Handle)
        $form.Refresh()
        Start-Sleep -Milliseconds 800
        if ([S5Gui]::GetForegroundWindow() -ne $form.Handle -or ($full -and !$form.Bounds.Contains($client)) -or (!$full -and $form.Bounds.IntersectsWith($client))){throw 'cover geometry or focus'}
        Phase $label
        $cwatch=[Diagnostics.Stopwatch]::StartNew()
        while($cwatch.Elapsed.TotalSeconds -lt 50){
            [Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 90
        }
        Write-Observation 'covered' @{bounds="$($form.Bounds)";hwnd=$form.Handle.ToInt64();verified=([S5Gui]::GetForegroundWindow() -eq $form.Handle)}
    }finally{$form.Close(); $form.Dispose()}
    Set-NativeFocus $hwnd
}
function Views([string]$prefix){
    Sample-Idle "$prefix-focused" 55
    Cover "$prefix-unfocused" $false
    Cover "$prefix-covered" $true
    [void][S5Gui]::ShowWindow($hwnd,6)
    Start-Sleep -Milliseconds 800
    Sample-Idle "$prefix-minimized" 55
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Start-Sleep -Seconds 1
}
function New-Fixture {
    $script:quiet='Quiet.md'
    $script:value=("# Field log`n`n"+("Write a quiet record of the weather and the tides near the harbour. Ocean café `n`n"*90)+"End.")
    [IO.File]::WriteAllText("$vault/$quiet",$value)
    foreach($file in 'Beacon.gif','Orbit.webp','Once.webp'){Copy-Item "$PSScriptRoot/pulses/$file" $vault}
    $s="# Field signals`n`n**Beacon** · GIF`n![Track](Beacon.gif)`n`n**Waveform** · WebP`n![[Orbit.webp]]`n`n"
    [IO.File]::WriteAllText("$vault/Signals.md",$s+("North path near the stream.`n"*120))
    [IO.File]::WriteAllText("$second/Shelter.md",'refuge')
    if ($Mode -eq 'heavy'){
        $tree=New-Item -ItemType Directory "$vault/Photos"
        foreach($i in 1..20) {
            $dir=(New-Item -ItemType Directory "$tree/Roll$i").FullName
            foreach($n in 1..150){[IO.File]::Copy("$vault/Beacon.gif","$dir/海岸$n.gif")}
        }
        $b=[Drawing.Bitmap]::new(4096,3072)
        $g0=[Drawing.Graphics]::FromImage($b)
        $g0.Clear([Drawing.Color]::SeaGreen)
        for($i=0;$i -lt 3072;$i+=12){$g0.DrawLine([Drawing.Pens]::Ivory,0,$i,4095,(3071-$i))}
        $b.Save("$vault/Panorama.png",[Drawing.Imaging.ImageFormat]::Png)
        $b.Save("$vault/Scenery.jpg",[Drawing.Imaging.ImageFormat]::Jpeg)
        $g0.Dispose(); $b.Dispose()
        [IO.File]::WriteAllText("$vault/Bad.gif",'GIF89a')
        [IO.File]::WriteAllText("$vault/Unsupported.avif",'unknown format')
        $bulk="# Collection`n`n![large](Panorama.png)`n`n![large](Scenery.jpg)`n`n"
        $bulk+= "![missing](missing.png)`n`n![[Unsupported.avif]]`n`n![bad](Bad.gif)`n`n"
        foreach($i in 1..100){$bulk+="## Set $i`n`n![Beacon](Photos/Roll1/海岸$i.gif)`n`n![[Orbit.webp]]`n`n"}
        [IO.File]::WriteAllText("$vault/Collection.md",$bulk)
        [IO.File]::WriteAllText("$vault/Album.md",("![[Beacon.gif]]`n`n![[Orbit.webp]]`n`n"*60))
    }
    Initial @($quiet)
}
function Loops {
    $opening=[Diagnostics.Stopwatch]::StartNew()
    for($i=1;$i -le 210;$i++){
        if($i%10 -eq 1){Phase "batch$i"}
        $which=if($i%2){'Beacon.gif'}else{'Orbit.webp'}
        Quick $which
        Start-Sleep -Milliseconds 780
        $m=Read-MediaFrame "asset-$i" $opening
        $c=if($i%2){0}else{3}
        if(($m.counts[$c]+$m.counts[$c+1]+$m.counts[$c+2]) -lt 700){throw "no intended pixels $i"}
        Send-Keys '^w'
        Active $quiet
        Start-Sleep -Milliseconds 510
        $m=Read-MediaFrame "closed-$i" $opening
        if (($m.counts|Measure-Object -Sum).Sum -gt 160){throw "residual asset $i"}
        $r=Current
        if ($r.tabs.Count -ne 1 -or $r.active -ne 0){throw "live set $i"}
        if($i%10 -eq 0){
            Check-Body $value
            Send-Keys '^{HOME}'
            Sample-Idle "settle$i" 16
            Census "group$i"
            Write-Host "checked $i closes"
        }
    }
    Sample-Idle recovery 125
    Census recovery
}
function Exercise-Heavy {
    Phase corpus
    Sample-Idle index 10
    foreach($f in 'Panorama.png','Scenery.jpg','Bad.gif','Album.md','Collection.md'){
        Phase "open-$f"
        Quick $f
        Start-Sleep -Seconds 3
        Save-Frame "loaded-$f"
        if ($f.EndsWith('.md')){
            Phase "scroll-$f"
            [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(650,426)
            foreach($j in 1..320){
                Assert-Focus
                [S5Gui]::mouse_event(2048,0,0,$(if($j -le 160){-120}else{120}),[UIntPtr]::Zero)
                if($j%40 -eq 0){Save-Frame "$f-$j"}
                Start-Sleep -Milliseconds 38
            }
            Send-Keys '^{HOME}'
        }
        Send-Keys '^w'
        Active $quiet
    }
    Census gallery
    Quick 'Signals.md'
    Frames changing
    Phase replacement
    foreach($n in 1..12){
        $name=if($n%2){'After'}else{'Beacon'}
        [IO.File]::Copy("$PSScriptRoot/pulses/$name.gif","$vault/Beacon.gif",$true)
        Start-Sleep -Milliseconds 280
    }
    Start-Sleep -Seconds 2
    Frames replaced
    Send-Keys '^w'
    Active $quiet
    Phase rapid
    foreach($n in 1..8){
        Quick 'Collection.md'
        Send-Keys '^w'
        Active $quiet
    }
    Quick 'Collection.md'
    Switch-Recent $second
    Quick 'Shelter.md' $second
    Check-Body 'refuge'
    Sample-Idle changed 80
    Census changed
    Save-Frame changed
}
try{
    New-Fixture
    $before=@{}
    foreach($f in (Get-ChildItem $vault -Recurse -File)){$before[$f.FullName]=(Get-FileHash $f.FullName).Hash}
    Begin-Trial $(if($Mode -eq 'long'){1000}else{500})
    Active $quiet
    Check-Body $value
    Send-Keys '^{HOME}'
    Sample-Idle warm $(if($Mode -eq 'long'){125}else{10})
    Census warm
    Save-Frame warm
    if($Mode -eq 'long'){Sample-Idle untouched 1810;Census idle;Save-Frame idle}
    if($Mode -eq 'cycles'){Loops}
    if($Mode -eq 'views'){
        Views static
        Quick 'Signals.md'
        Frames playing 20
        Views animated
        Frames restored
        Send-Keys '^{END}'
        Save-Frame below
        Sample-Idle offscreen 55
        Send-Keys '^{HOME}'
        Quick $quiet
        Check-Body $value
        Sample-Idle inactive 55
        Quick 'Signals.md'
        Send-Keys '^w'
        Active $quiet
        Sample-Idle retired 60
        Census final
    }
    if($Mode -eq 'heavy'){Exercise-Heavy}
    Phase shutdown
    Stop-NativeApp
    foreach($key in $before.Keys){if((Get-FileHash -LiteralPath $key).Hash -cne $before[$key]){throw 'changed fixture'}}
    Write-Observation 'verified' @{files=$before.Count;count=$counter.samples}
    'PASS' | Set-Content "$out/verdict"
} catch {
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
    throw
} finally {Finish-Trial}

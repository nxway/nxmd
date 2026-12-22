param([ValidateSet('new','s6')][string]$version)
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type -Path ./validation/MonitorSlow.cs
Add-Type -Path ./validation/Cover.cs
$width=900
$height=680
$auth=Get-Content -Raw $(if($version -eq 'new'){'authentication/archive.json'}else{'authentication/prior.json'})|ConvertFrom-Json
$case="occlusion-$version"
$out=(New-Item -ItemType Directory "results/$case" -Force).FullName
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
Copy-Item -LiteralPath $(if($version -eq 'new'){'artifacts'}else{'baseline'}) -Destination "$scratch/app" -Recurse
$install=(Resolve-Path "$scratch/app").Path
$binary=(Resolve-Path "$install/nxmd.exe").Path
$ExpectedHash=$auth.exe
$session="$install/data/profile/session.json"
New-Item -ItemType Directory -Force "$install/data/profile"|Out-Null
$vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
$initial=[ordered]@{
  version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@('Quiet.md','Signals.md')
  active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
}
[IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
$s="# Field signals`n`n**Beacon** · GIF`n![Track](Beacon.gif)`n`n**Waveform** · WebP`n![[Orbit.webp]]`n`n"
[IO.File]::WriteAllText("$vault/Signals.md",$s+("North path near the stream.`n"*120))
[IO.File]::WriteAllText("$vault/Quiet.md","# Field log`n`n"+("Write a quiet record of the weather and the tides near the harbour. Ocean café `n`n"*90)+"End.")
Copy-Item './native/pulses/Beacon.gif','./native/pulses/Orbit.webp' $vault
$before=@{}
foreach($file in Get-ChildItem $vault -File){$before[$file.Name]=(Get-FileHash $file.FullName).Hash}
Write-Observation before $before
function View([string]$tag,[string]$mode,[int]$index){
    $monitor.Phase='transition'
    $cover=[IntPtr]::Zero
    $mini=$mode -eq 'min'
    $opaque=$mode -in 'cover','min'
    try {
        $subject=Read-SmokeSnapshot $session|ConvertFrom-Json
        if($subject.active -ne $index -or $subject.vault.current -cne $vault){throw 'active identity'}
        Assert-Focus
        if($mode -ne 'focus'){
            if($mode -eq 'layer'){
                $cover=[OpaqueCover]::Open($screen.Left,$screen.Top,$screen.Width,$screen.Height,$true)
            }elseif($mode -eq 'partial'){
                $cover=[OpaqueCover]::Open($client.Left,$client.Top,190,$client.Height,$false)
            }elseif($opaque){$cover=[OpaqueCover]::Open($screen.Left,$screen.Top,$screen.Width,$screen.Height,$false)}
            else{$cover=[OpaqueCover]::Open(($screen.Right-20),($screen.Top+5),14,14,$false)}
            if($mini){[void][S5Gui]::ShowWindow($hwnd,6)}
            [void][S5Gui]::SetForegroundWindow($cover)
        }
        $target=if($cover -eq [IntPtr]::Zero){$hwnd}else{$cover}
        $owner=if($opaque){$cover}else{$hwnd}
        # Both AB and BA failed on second process' first popup. If Windows
        # denied the driver foreground, explicitly activate its own cover.
        # Check the tested hit point and retain original foreground checks.
        [Windows.Forms.Application]::DoEvents()
        if($cover -ne [IntPtr]::Zero -and [S5Gui]::GetForegroundWindow() -ne $target){
            $x=$screen.Left+18; $y=$screen.Top+24
            if($mode -eq 'partial'){$x=$client.Left+28;$y=$client.Top+36}
            if($mode -eq 'tiny'){$x=$screen.Right-13;$y=$screen.Top+12}
            [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x,$y)
            Wait-Check 'driver popup owns sampled activation area' {
                [Windows.Forms.Application]::DoEvents()
                [OpaqueCover]::Sample($cover,($x-3),($y-3),7,7,$opaque) -eq 9
            }
            if([Windows.Forms.Cursor]::Position.X -ne $x -or [Windows.Forms.Cursor]::Position.Y -ne $y){
                throw 'unexpected driver activation coordinates'
            }
            Write-Observation activate @{tag=$tag;target=$cover.ToInt64();old=([S5Gui]::GetForegroundWindow()).ToInt64()}
            [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
            [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
            [Windows.Forms.Application]::DoEvents()
            Move-Aside
        }
        Wait-Check 'foreground' {[Windows.Forms.Application]::DoEvents();[S5Gui]::GetForegroundWindow() -eq $target}
        for($i=0;$i -lt 25;$i++){[Windows.Forms.Application]::DoEvents();Start-Sleep -Milliseconds 80}
        $timer=[Diagnostics.Stopwatch]::StartNew()
        $next=0;$count=0
        $monitor.Phase=$tag
        $proc.Refresh()
        Write-Observation begin @{tag=$tag;mode=$mode;target=$target.ToInt64();pid=$proc.Id;cpu=$proc.TotalProcessorTime.Ticks;ticks=[Diagnostics.Stopwatch]::GetTimestamp()}
        while($timer.Elapsed.TotalSeconds -lt 36){
            [Windows.Forms.Application]::DoEvents()
            if($proc.HasExited -or $monitor.Error){throw 'lost process or monitor'}
            if($timer.ElapsedMilliseconds -ge $next){
                $next+=1000
                $fg=[S5Gui]::GetForegroundWindow()
                $ok=[OpaqueCover]::Sample($owner,$client.X,$client.Y,$client.Width,$client.Height,$opaque)
                $icon=[OpaqueCover]::IsIconic($hwnd)
                $visible=[OpaqueCover]::IsWindowVisible($hwnd)
                $cloak=[OpaqueCover]::Cloak($hwnd)
                Write-Observation sample @{tag=$tag;foreground=$fg.ToInt64();isVisible=$visible;iconic=$icon;cloak=$cloak;points=$ok;elapsed=$timer.ElapsedMilliseconds}
                if($fg -ne $target -or ($opaque -and $ok -ne 9) -or $icon -ne $mini -or (!$mini -and !$visible)){throw 'Invalid visibility control'}
                if($count -in 2,17,31){
                    $img=[Drawing.Bitmap]::new($client.Width,$client.Height)
                    $g=[Drawing.Graphics]::FromImage($img)
                    try{
                        $g.CopyFromScreen($client.Location,[Drawing.Point]::Empty,$img.Size)
                        $img.Save("$out/$tag-$count.png",[Drawing.Imaging.ImageFormat]::Png)
                    }finally{$g.Dispose();$img.Dispose()}
                }
                $count++
            }
            Start-Sleep -Milliseconds 60
        }
        $monitor.Phase='transition'
        $proc.Refresh()
        Write-Observation finish @{tag=$tag;cpu=$proc.TotalProcessorTime.Ticks;ticks=[Diagnostics.Stopwatch]::GetTimestamp();count=$count}
    }finally{
        if($cover -ne [IntPtr]::Zero){[void][OpaqueCover]::DestroyWindow($cover)}
        if($mini){[void][S5Gui]::ShowWindow($hwnd,9)}
    }
    Set-NativeFocus $hwnd
}
function Select-Other([int]$index){
    Send-Keys '^{TAB}'
    Wait-Check 'switch' {(Read-SmokeSnapshot $session|ConvertFrom-Json).active -eq $index}
    Start-Sleep -Seconds 2
}
$summary=[ordered]@{pin=$auth;case=$case;image=$env:ImageVersion;cpu=$env:PROCESSOR_IDENTIFIER;cores=[Environment]::ProcessorCount;run=$env:GITHUB_RUN_ID;status='INCOMPLETE'}
$monitor=$null
$proc=$null
try{
    Start-NativeApp
    $monitor=[IndependentMonitor]::new($proc.Id,"$out/graph.csv",$binary)
    $summary.pid=$proc.Id
    $summary.frequency=$monitor.Freq
    View quiet focus 0
    View quietCovered cover 0
    Select-Other 1
    View visible focus 1
    View unfocused tiny 1
    View hidden cover 1
    View minimized min 1
    View hiddenAgain cover 1
    View restored focus 1
    View partial partial 1
    View layered layer 1
    Select-Other 0
    View inactive focus 0
    Select-Other 1
    Send-Keys '^w'
    Wait-Check 'closed' {(Read-SmokeSnapshot $session|ConvertFrom-Json).tabs.Count -eq 1}
    View retired focus 0
    Stop-NativeApp
    foreach($name in $before.Keys){if((Get-FileHash "$vault/$name").Hash -cne $before[$name]){throw 'Changed fixture'}}
    if(@(Get-ChildItem "$install/data" -Recurse -Filter draft.json).Count){throw 'Unexpected draft'}
    $summary.status='MEASURED'
}catch{
    $summary.status='FAIL';$summary.error=$_.Exception.Message;$summary.where=$_.ScriptStackTrace
    try{Save-Frame failure}catch{}
    throw
}finally{
    if($proc -and !$proc.HasExited){Stop-Process -Id $proc.Id -Force;$proc.WaitForExit(6000)|Out-Null}
    if($monitor){try{$monitor.Finish()}catch{$summary.status='FAIL';$summary.monitorError=$_.Exception.Message}}
    Copy-Item $session "$out/session-final.json"
    if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
    $summary|ConvertTo-Json -Depth 9|Set-Content "$out/summary.json"
}
if($summary.status -ne 'MEASURED'){throw 'Sampler failure'}

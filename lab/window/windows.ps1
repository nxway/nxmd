param([string]$Case)
$ErrorActionPreference='Stop'
Add-Type -Path "$PSScriptRoot/observe.cs"
if([Wnd]::SetThreadDpiAwarenessContext([IntPtr](-4)) -eq [IntPtr]::Zero){throw 'Observer cannot use per-monitor DPI coordinates'}
. "$PSScriptRoot/helpers.ps1"
Guard
$va=Join-Path $root 'A'
$vb=Join-Path $root 'B'
Fresh-Tree $va
Fresh-Tree $vb
$screen=[Windows.Forms.Screen]::PrimaryScreen
Event 'topology' @([Windows.Forms.Screen]::AllScreens | ForEach-Object {@{name=$_.DeviceName;bounds=$_.Bounds.ToString();work=$_.WorkingArea.ToString();primary=$_.Primary}})
$watcher=$null

function Start-Observer {
    if($script:watcher){$script:watcher.Dispose()}
    $script:watcher=[Renames]::new($session)
    $script:seen=0
}
function Receipt($stage){
    $h=$app.MainWindowHandle
    $app.Refresh()
    Event 'geometry' @{stage=$stage;pid=$app.Id;hwnd=$h.ToInt64();dpi=[Wnd]::GetDpiForWindow($h);actual=[Wnd]::Bounds($h);placement=[Wnd]::Placement($h);display=[Wnd]::Display($h);iconic=[Wnd]::IsIconic($h);maximized=[Wnd]::IsZoomed($h);visible=[Wnd]::IsWindowVisible($h)}
}
function Desired([int]$index){
    $s=[ordered]@{display=$screen.DeviceName;x=20+$index*8;y=20+$index*4;width=640+$index*8;height=420+$index*4;maximized=$false}
    return $s
}
function Dpi-Px($logical,$dpi){return [int][math]::Round($logical*$dpi/96.0,[MidpointRounding]::AwayFromZero)}
function Measure-Move($index){
    $h=$app.MainWindowHandle
    $dpi=[Wnd]::GetDpiForWindow($h)
    $w=$screen.WorkingArea
    $m=Desired $index
    $x=$w.X+(Dpi-Px $m.x $dpi)
    $y=$w.Y+(Dpi-Px $m.y $dpi)
    $width=Dpi-Px $m.width $dpi
    $height=Dpi-Px $m.height $dpi
    if(($x+$width) -gt $w.Right -or ($y+$height) -gt $w.Bottom){throw 'Requested geometry outside measured native work area'}
    $t=[Wnd]::Move($h,$x,$y,$width,$height)
    $r=[Wnd]::Bounds($h)
    if($r.Left -ne $x -or $r.Top -ne $y -or $r.Width -ne $width -or $r.Height -ne $height){Receipt 'rejected move';throw "Unobserved native geometry $index"}
    return @{index=$index;set_ms=$t[0];dispatch_ms=$t[1];t_ms=$watcher.Clock.Elapsed.TotalMilliseconds}
}
function Move-Main([int]$index){
    Start-Observer
    Event 'requested' (Measure-Move $index)
    Receipt "moved-$index"
}
function Match-Placement($s,[int]$index,[bool]$maximized=$false){
    $m=Desired $index
    $m.maximized=$maximized
    if($s.version -ne 3 -or !$s.window){return $false}
    foreach($k in $m.Keys){if($s.window.$k -cne $m[$k]){return $false}}
    return (@($s.window.PSObject.Properties).Count -eq 6)
}
function Verify-Normal([int]$index,[string]$tag){
    $h=$app.MainWindowHandle
    $dpi=[Wnd]::GetDpiForWindow($h)
    $w=$screen.WorkingArea
    $m=Desired $index
    Wait-Until {
        $r=[Wnd]::Bounds($h)
        [Wnd]::IsWindowVisible($h) -and ![Wnd]::IsIconic($h) -and ![Wnd]::IsZoomed($h) -and
        $r.Left -eq ($w.X+(Dpi-Px $m.x $dpi)) -and $r.Top -eq ($w.Y+(Dpi-Px $m.y $dpi)) -and
        $r.Width -eq (Dpi-Px $m.width $dpi) -and $r.Height -eq (Dpi-Px $m.height $dpi)
    } "exact restored position $tag"
    Receipt $tag
}
function Verify-Session([int]$index,[bool]$maximized=$false,[string]$vault=$va,[string]$tabs=''){
    $state=Current
    Event 'checked' $state
    if(!(Match-Placement $state $index $maximized) -or $state.vault.current -cne $vault -or ($state.tabs -join '|') -cne $tabs -or
       $state.active -ne 0 -or $state.sidebar_width -ne 256 -or !$state.sidebar_visible){throw "Wrong state $index max=$maximized path=$vault tabs=$tabs"}
    if($Case -ne 'mixed' -and $Case -ne 'upgrade' -and $state.vault.explorer.Count){throw 'unexpected Explorer changes'}
    return $state
}
function Wait-Published([int]$index,[bool]$maximized=$false){
    Wait-Until {
        $times=$watcher.Read()
        if($times.Count -le $script:seen){return $false}
        $script:seen=$times.Count
        $snapshot=Current
        Event 'publication' @{t_ms=$times;payload=$snapshot;pid=$app.Id}
        return (Match-Placement $snapshot $index $maximized)
    } "published $index max=$maximized"
}
function Command([string]$to){
    $h=$app.MainWindowHandle
    $code=switch($to){'zoom'{0xf030};'icon'{0xf020};'restore'{0xf120};default{throw 'bad command'}}
    if(![F4Window]::PostMessage($h,0x112,[IntPtr]$code,[IntPtr]::Zero)){throw "Window command $to"}
    switch($to){
        'zoom'{Wait-Until {[Wnd]::IsZoomed($h) -and ![Wnd]::IsIconic($h)} 'maximized'}
        'icon'{Wait-Until {[Wnd]::IsIconic($h)} 'minimized'}
        'restore'{Wait-Until {![Wnd]::IsIconic($h) -and [Wnd]::IsWindowVisible($h)} 'restored'}
    }
    Receipt $to
}
function Exit-Main {
    $id=$app.Id
    if(![F4Window]::PostMessage($app.MainWindowHandle,16,[IntPtr]::Zero,[IntPtr]::Zero) -or !$app.WaitForExit(15000) -or $app.ExitCode -ne 0){throw 'orderly close'}
    Event 'exit' $id
    $app.Dispose()
    $script:app=$null
}
function Wait-Zoom {
    $h=$app.MainWindowHandle
    Wait-Until {[Wnd]::IsZoomed($h) -and ![Wnd]::IsIconic($h) -and [Wnd]::IsWindowVisible($h)} 'unseeded maximized state'
    Receipt 'maximized after restart'
}
function Cost([int]$period,[int]$count){
    Start-Observer
    $moves=@()
    $latency=@()
    Sample-Tree 'before'
    for($i=0;$i -lt $count;$i++){
        $idx=2+($i%8)
        $moves+=Measure-Move $idx
        if($period -gt 50 -and $i -in 7,15,23,31){
            $c=[Diagnostics.Stopwatch]::StartNew()
            Copy-All "top $va"
            $latency+=$c.Elapsed.TotalMilliseconds
        }
        Start-Sleep -Milliseconds $period
    }
    # Force an unambiguous last state that no earlier sample requested.
    $moves+=Measure-Move 10
    $stop=$watcher.Clock.Elapsed.TotalMilliseconds
    Wait-Published 10
    $first=$watcher.Read()
    Sample-Tree 'settled'
    Start-Sleep -Milliseconds 2500
    $times=$watcher.Read()
    Event 'coalescing' @{observedRenames=$times;moves=$moves;period_ms=$period;pid=$app.Id;stop_ms=$stop;settled=$first;clipboard_ms=$latency}
    if($times.Count -eq 0 -or $times.Count -ge $moves.Count -or $times.Count -ne $first.Count){throw 'unbounded or unstable publication'}
    if($period -gt 50 -and $times[0] -ge $stop){throw 'No bounded publication during sustained changes'}
    Sample-Tree 'idle'
    Verify-Normal 10 'settled'
    if($period -gt 50){[void](Verify-Session 10 $false $va 'Probe.md')}else{[void](Verify-Session 10)}
}
function Probe-Tab([int]$index){
    $open=$index -ge 0
    $desired=if($open){'Probe.md'}else{''}
    $channel=[B08Publication]::new($session)
    $clockTab=[Diagnostics.Stopwatch]::StartNew()
    try{
        if($open){[NativeSmoke]::Click($app.MainWindowHandle,100,(119+30*$index))}
        else{Key '^w'}
        Wait-Until {
            if(!$channel.Consume()){return $false}
            $state=Current
            return $state -and $state.active -eq 0 -and ($state.tabs -join '|') -ceq $desired
        } 'observe deliberate tab transition'
        Event 'tab' @{ms=$clockTab.Elapsed.TotalMilliseconds;open=$open;desired=$desired;pid=$app.Id}
        if($open){Copy-All "top $va"}
    }finally{$channel.Dispose()}
}
function Begin-Regular {
    Start-Tree
    Wait-Tree 2 0
    Move-Main 1
    Wait-Published 1
    [void](Verify-Session 1)
    Frame 'normal'
}
try{
    if($Case -eq 'dirty'){
        . "$PSScriptRoot/dirty.ps1"
    }elseif($Case -eq 'upgrade'){
        . "$PSScriptRoot/consent.ps1"
    }else{
        Begin-Regular
        switch($Case){
            'geometry'{
                # Close inside the debounce interval.
                Move-Main 4
                Exit-Main
                [void](Verify-Session 4)
                Start-Tree 'no arguments'
                Verify-Normal 4 'first restart'
                Command 'icon'
                Command 'restore'
                Verify-Normal 4 'return from taskbar'
                Command 'icon'
                Exit-Main
                [void](Verify-Session 4)
                Start-Tree 'minimized restart'
                Verify-Normal 4 'minimized shutdown'
                Move-Main 7
                Wait-Published 7
                Start-Observer
                Command 'zoom'
                Wait-Published 7 $true
                Exit-Main
                [void](Verify-Session 7 $true)
                Start-Tree 'zoom restart'
                Wait-Zoom
                Frame 'zoom'
                Command 'icon'
                Exit-Main
                [void](Verify-Session 7 $true)
                Start-Tree 'zoom minimized restart'
                Wait-Zoom
                Command 'restore'
                Verify-Normal 7 'restored normal'
                Frame 'after-restore'
                Exit-Main
                [void](Verify-Session 7)
            }
            'missing'{
                Exit-Main
                $saved=Current
                $saved.window.display='\\.\DISPLAY8999'
                $saved.window.x=-25000
                $saved.window.y=40000
                $saved.window.width=2500
                $saved.window.height=2100
                [IO.File]::WriteAllText($session,($saved|ConvertTo-Json -Depth 8))
                Copy-Item $session "$results/offscreen-input.json"
                Start-Tree 'offscreen input'
                Wait-Tree 2 0
                $h=$app.MainWindowHandle
                $w=$screen.WorkingArea
                Receipt 'rescued'
                $r=[Wnd]::Bounds($h)
                Frame 'rescued'
                if([Wnd]::IsIconic($h) -or [Wnd]::IsZoomed($h) -or ![Wnd]::IsWindowVisible($h) -or $r.Left -ne $w.Left -or $r.Top -ne $w.Top -or $r.Width -ne $w.Width -or $r.Height -ne $w.Height){throw 'monitor fallback failed'}
                Move-Main 3
                Exit-Main
                [void](Verify-Session 3)
                Start-Tree 'unseeded after rescue'
                Verify-Normal 3 'offscreen then moved'
                Exit-Main
            }
            'mixed'{
                # A pending sample must never resurrect the previous tab or vault.
                Move-Main 2
                Touch-Row 0 3
                Start-Sleep -Milliseconds 160
                Move-Main 3
                Probe-Tab 2
                Wait-Published 3
                $s=Verify-Session 3 $false $va 'Probe.md'
                Paths $s $va 'Parent'
                Move-Main 4
                Probe-Tab -1
                Observe-Picker $vb
                Wait-Tree 2 0 2
                $s=Verify-Session 4 $false $vb
                Paths $s $va 'Parent'
                Paths $s $vb 'absent'
                Touch-Row 0 3
                Start-Sleep -Milliseconds 160
                Touch-Row 0 2
                Move-Main 5
                Observe-Picker $va
                Wait-Tree 3 1 3
                Start-Sleep -Milliseconds 1200
                $s=Verify-Session 5
                if(($s.recent -join '|') -cne "$va|$vb"){throw 'wrong recent vault ordering'}
                Paths $s $va 'Parent'
                Paths $s $vb ''
                Move-Main 6
                Touch-Row 1 4
                Exit-Main
                $s=Verify-Session 6
                Paths $s $va 'Parent|Parent\Child'
                Paths $s $vb ''
                Start-Tree 'mixed unseeded restart'
                Verify-Normal 6 'document transitions'
                Wait-Tree 4 2
                Exit-Main
                $s=Verify-Session 6
                Paths $s $va 'Parent|Parent\Child'
                Paths $s $vb ''
                if(($s.recent -join '|') -cne "$va|$vb"){throw 'unexpected recent state'}
            }
            'cost'{
                Cost 12 36
                Probe-Tab 1
                Start-Sleep -Milliseconds 500
                Cost 85 40
                Move-Main 9
                Exit-Main
                [void](Verify-Session 9 $false $va 'Probe.md')
                Start-Tree 'unseeded cost'
                Verify-Normal 9 'cost restart'
                Copy-All "top $va"
                Start-Observer
                Start-Sleep -Milliseconds 2500
                Event 'restart-idle' @{renames=$watcher.Read()}
                if($watcher.Read().Count -ne 0){throw 'idle feedback'}
                Exit-Main
            }
            'transient'{
                Hold 'ReadWrite'
                Move-Main 2
                Wait-Until {(Failures) -ge 1} 'transient failure'
                Move-Main 4
                Touch-Row 0 3
                Release-Holder
                Wait-Published 4
                $s=Current
                Event 'latest' @{state=$s;denials=(Failures)}
                if(!(Match-Placement $s 4) -or $s.vault.current -cne $va -or $s.tabs.Count -or $s.active -ne 0 -or $s.sidebar_width -ne 256 -or !$s.sidebar_visible -or $s.recent.Count){throw 'wrong transient state'}
                Paths $s $va 'Parent'
                Stop-Exact
                Start-Tree 'restart after kill'
                Wait-Tree 3 1
                Verify-Normal 4 'after denied workspace recovery'
                Exit-Main
            }
            {$_ -in 'retry','discard'}{
                $preHash=(Get-FileHash $session).Hash
                Hold 'ReadWrite'
                Move-Main 5
                Wait-Until {(Failures) -eq 6} 'six attempts'
                Exit-Prompt 'Keep open' $false
                Move-Main 8
                Start-Sleep -Milliseconds 950
                if((Failures) -ne 6 -or (Get-FileHash $session).Hash -cne $preHash){throw 'renewed budget or changed blocked state'}
                if($Case -eq 'retry'){
                    Exit-Prompt 'Close without saving workspace' $false 7
                    Verify-Normal 7 'superseded close decision'
                    if((Failures) -ne 6 -or (Get-FileHash $session).Hash -cne $preHash){throw 'stale close renewed budget or changed blocked state'}
                    Move-Main 8
                    Release-Holder
                    Exit-Prompt 'Retry' $true
                    $index=8
                }else{
                    Exit-Prompt 'Close without saving workspace' $true
                    Release-Holder
                    if((Get-FileHash $session).Hash -cne $preHash){throw 'discard changed prior session'}
                    $index=1
                }
                [void](Verify-Session $index)
                Start-Tree 'decision restart'
                Verify-Normal $index 'post-decision'
                Exit-Main
            }
            'conflict'{
                # Foreign valid state, then deletion in a fresh launch.
                $foreign=Current
                $foreign.window=Desired 7
                [IO.File]::WriteAllText($session,($foreign|ConvertTo-Json -Depth 8))
                $foreignHash=(Get-FileHash $session).Hash
                Move-Main 3
                Wait-Until {(Failures) -eq 1} 'external change detected'
                Exit-Prompt 'Retry' $false
                Exit-Prompt 'Close without saving workspace' $true
                if((Get-FileHash $session).Hash -cne $foreignHash){throw 'foreign session overwritten'}
                [void](Verify-Session 7)
                Start-Tree 'foreign restart'
                Verify-Normal 7 'external authority'
                Wait-Tree 2 0
                Remove-Item -LiteralPath $session
                Move-Main 4
                Wait-Until {(Failures) -eq 1} 'external deletion detected'
                Exit-Prompt 'Retry' $false
                Exit-Prompt 'Close without saving workspace' $true
                if(Test-Path $session){throw 'deleted session resurrected'}
                Event 'deletion' @{absent=$true}
            }
            default {throw "Unknown case $Case"}
        }
    }
    if($Case -ne 'dirty'){Check-Bytes}
    Event 'pass' $Case
}catch{
    Event 'failure' @{error=($_|Out-String);stack=$_.ScriptStackTrace}
    if($app -and !$app.HasExited){try{Receipt 'failure'}catch{}}
    Frame 'failed'
    throw
}finally{
    if($watcher){$watcher.Dispose()}
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    if($held){$held.Dispose()}
    if($draftHold){$draftHold.Dispose()}
    if(Test-Path $session){Copy-Item $session "$results/final.json"}
    Copy-Item "$appDir/data/logs/*.log" $results -Force -ErrorAction Continue
}

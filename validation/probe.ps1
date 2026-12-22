# Fresh pwsh -STA, isolated Actions runner. No intentional process interference.
param([ValidateSet("history","poll")][string]$Kind,[ValidateSet("AB","BA")][string]$Order)
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type -Path ./validation/Monitor.cs
$width=[Math]::Min(1100,$screen.Width-10)
$height=[Math]::Min(760,$screen.Height-10)
function SHA([string]$s){[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($s)))}
function Tick { [Diagnostics.Stopwatch]::GetTimestamp() }
function Millis([long]$from){ ((Tick)-$from)*1000.0/$monitor.Freq }
function Check {
    if($proc.HasExited){throw "Unexpected exit in $($monitor.Phase)"}
    if($monitor.Error){throw $monitor.Error}
    Assert-Focus
}
function Keys([string]$s){Check;[Windows.Forms.SendKeys]::SendWait($s)}
function Phase([string]$phase) {
    Check
    $monitor.Phase=$phase
    Write-Observation phase @{label=$phase;ticks=(Tick)}
}
function Pause-Here([string]$phase,[int]$seconds){
    Phase $phase
    $start=Tick
    while((Millis $start) -lt 1000*$seconds){
        Check;Start-Sleep -Milliseconds 500
    }
    Check
}
function Require-Selection([string]$text,[int]$index=0,[int]$n=0,[uint32]$staged=0) {
    $observed=$null
    $samples=@()
    $seen=[uint32]0
    $seq=[IndependentMonitor]::GetClipboardSequenceNumber()
    $start=Tick
    Keys '^c'
    do{
        [Windows.Forms.Application]::DoEvents()
        $now=[IndependentMonitor]::GetClipboardSequenceNumber()
        if ($seq -ne $now){
            try{$observed=[Windows.Forms.Clipboard]::GetText()}catch [Runtime.InteropServices.ExternalException]{$observed=$null}
            if($n -and $samples.Count -lt 6 -and $now -ne $seen){
                $seen=$now
                $samples+=@(@{t=(Millis $start);seq=$now;hash=(SHA $observed)})
            }
            if([string]::Equals($text,$observed,[StringComparison]::Ordinal)){
                if($n){Write-Observation fence @{index=$index;n=$n;staged=$staged;before=$seq;after=$now;seen=$samples;match=(SHA $observed)}}
                return
            }
        }
        Check
        Start-Sleep -Milliseconds 9
    }while((Millis $start) -lt 15000)
    if($n){Write-Observation mismatch @{index=$index;n=$n;staged=$staged;before=$seq;after=$now;seen=$samples}}
    throw "Clipboard mismatch seq=$seq to $now. Expected SHA $(SHA $text), observed SHA $(SHA $observed)"
}
function Set-Clip([string]$s) {
    $from=Tick
    do{
        try {[Windows.Forms.Clipboard]::SetText($s);return}
        catch [Runtime.InteropServices.ExternalException] {Start-Sleep -Milliseconds 12}
    } while((Millis $from) -lt 2000)
    throw 'Clipboard remained busy'
}
function All-Bytes([string]$s){
    Keys '^a'
    Require-Selection $s
    Keys '^{HOME}'
}
function State([string[]]$paths,[string]$name=''){
    $names=$paths -join '|'
    Wait-Check 'session state' {
        $raw=Read-SmokeSnapshot $session
        if(!$raw){return $false}
        $v=$raw|ConvertFrom-Json
        $v.version -eq 5 -and $v.vault.current -ceq $vault -and ($v.tabs -join '|') -ceq $names -and (!$name -or $v.tabs[$v.active] -ceq $name)
    }
    Write-Observation session @{paths=$paths;active=$name;ticks=(Tick)}
}
function Open-Target([string]$path,[string[]]$paths){
    $start=Tick
    Keys '^p';Start-Sleep -Milliseconds 350
    Set-Clip $path
    Keys '^a'; Keys '^v'; Start-Sleep -Milliseconds 450; Keys '{ENTER}'
    State $paths $path
    All-Bytes $model[$path]
    Write-Observation open @{path=$path;ms=(Millis $start);sha=(SHA $model[$path])}
}
function Save-Assert([string]$path){
    $expected=SHA $model[$path]
    $start=Tick
    Keys '^s'
    Wait-Check 'exact saved bytes' {(Read-SmokeSnapshot "$vault/$path" -Hash) -ceq $expected} 15
    Write-Observation save @{path=$path;sha=$expected;ms=(Millis $start)}
}
function Marker([int]$i,[int]$n){'p{0:d1}{1:d4}' -f $i,$n}
function Body([int]$index,[int]$bytes){
    $paragraph="Hydrology survey on day 15. Field notes from a mountain stream near the ridge. Measure the temperature and check the water level at the bridge.`r`n`r`n"
    $s="$(Marker $index 0) Field record $index`r`n`r`n"+($paragraph*[Math]::Floor(($bytes-100)/$paragraph.Length))
    $source=$s.PadRight($bytes,'x')
    if([Text.Encoding]::UTF8.GetByteCount($source) -ne $bytes){throw 'Wrong fixture size'}
    return $source
}
function Edit-Target([int]$index){
    $name="Owner$index.md"
    $tail=$model[$name].Substring(6)
    Phase "select-$index"
    Keys '^{HOME}';Keys '+{RIGHT 6}';Require-Selection (Marker $index 0)
    foreach($part in 1..10){
        Phase "edit-$index-$part"
        $times=@()
        foreach($step in 1..32){
            $n=($part-1)*32+$step
            $replacement=Marker $index $n
            $start=Tick
            Set-Clip $replacement
            $staged=[IndependentMonitor]::GetClipboardSequenceNumber()
            if([Windows.Forms.Clipboard]::GetText() -cne $replacement){throw "Staging failed at $index $n"}
            Keys '^v'; Keys '{RIGHT}'; Keys '+{LEFT 7}'
            # The trailing source space CANNOT be echoed by the six-byte paste.
            Require-Selection ($replacement+' ') $index $n $staged
            Keys '{LEFT}'; Keys '+{RIGHT 6}'
            $elapsed=Millis $start
            if($elapsed -gt 15000){throw 'Edit watchdog'}
            $times+=@([math]::Round($elapsed,3))
        }
        Write-Observation accepted @{index=$index;last=$n;fenced_ms=$times;ticks=(Tick)}
        $model[$name]=(Marker $index $n)+$tail
        if($part -in 8,10){
            Save-Assert $name
            Pause-Here "steady-$index-$n" 20
            if($part -eq 8){
                Keys '^{HOME}';Keys '+{RIGHT 6}';Require-Selection (Marker $index $n)
            }
        }
    }
    All-Bytes $model[$name]
    Write-Observation full @{name=$name;edits=320;sha=(SHA $model[$name])}
}
function Depth {
    $name='Owner4.md'
    $tail=$model[$name].Substring(6)
    $n=320
    foreach($direction in 'undo','redo'){
        Phase $direction
        $key=if($direction -eq 'undo'){'^z'}else{'^+z'}
        $delta=if($direction -eq 'undo'){-1}else{1}
        foreach($b in 1..32){
            foreach($i in 1..8){
                Keys $key
                $n+=$delta
                Start-Sleep -Milliseconds 44
            }
            $model[$name]=(Marker 4 $n)+$tail
            All-Bytes $model[$name]
            Write-Observation depth @{direction=$direction;batch=$b;expected=$n;ticks=(Tick)}
        }
        Keys $key;All-Bytes $model[$name]
        Save-Assert $name
    }
    Phase 'branch'
    Keys '^z'
    $model[$name]=(Marker 4 319)+$tail
    All-Bytes $model[$name]
    Keys '^{HOME}';Keys '+{RIGHT 6}'
    Set-Clip 'branch'
    Keys '^v'
    $model[$name]='branch'+$tail
    All-Bytes $model[$name]
    Keys '^+z';All-Bytes $model[$name]
    Save-Assert $name
}
function No-Draft {
    Wait-Check 'recovery retirement' { @(Get-ChildItem -LiteralPath $install/data -Recurse -Filter draft.json).Count -eq 0 }
}
function Measure-OwnerHistory {
    $fixed='Neutral.md'
    $open=@($fixed)
    $all=@($fixed,'Owner1.md','Owner2.md','Owner3.md','Owner4.md')
    Phase 'warm-neutral'
    Pause-Here 'neutral' 125
    foreach($i in 1..4){
        Phase "open-$i"
        $open+=@($all[$i])
        Open-Target $all[$i] $open
    }
    Open-Target $all[1] $open
    Save-Frame 'all-open'
    Pause-Here 'all-warm' 125
    foreach($i in 1..4){
        if($i -ne 1){Phase "activate-$i";Open-Target $all[$i] $open}
        Edit-Target $i
    }
    No-Draft
    Save-Frame 'edited'
    Pause-Here 'all-edited' 125
    Depth
    Phase 'retire'
    No-Draft
    foreach($i in 4..1){
        Keys '^w'
        State ($all[0..($i-1)]) $all[$i-1]
        All-Bytes $model[$all[$i-1]]
        Pause-Here "close-$i" 5
    }
    No-Draft
    Save-Frame 'retired'
    Pause-Here 'closed-neutral' 125
    Phase 'reopen'
    foreach($i in 4..1){
        Open-Target $all[$i] @($fixed,$all[$i])
        Keys '^z';All-Bytes $model[$all[$i]]
        Keys '^w';State @($fixed) $fixed
    }
    No-Draft
    All-Bytes $model[$fixed]
    Pause-Here 'revisit-neutral' 65
}
function Measure-OwnerPoll {
    Save-Frame 'opened'
    Pause-Here 'warm' 120
    Pause-Here 'settled' 125
    Phase 'confirm'
    All-Bytes $model[$names[0]]
    State $names $names[0]
    No-Draft
}
function Run-Cell([string]$what,[int]$owners,[int]$kib,[string]$variant){
    $src=if($variant -eq 's6'){'artifacts'}else{'baseline'}
    $file=if($variant -eq 's6'){'archive'}else{'prior'}
    $auth=Get-Content -Raw "authentication/$file.json"|ConvertFrom-Json
    $case="$what-$variant"
    $out=(New-Item -ItemType Directory "results/$case").FullName
    $scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    Copy-Item -LiteralPath $src -Destination "$scratch/app" -Recurse
    $install=(Resolve-Path "$scratch/app").Path
    if($install -ne "$scratch\app" -and $install -ne "$scratch/app"){throw 'staging failed'}
    $binary=(Resolve-Path "$install/nxmd.exe").Path
    $ExpectedHash=$auth.exe
    $session="$install/data/profile/session.json"
    New-Item -ItemType Directory -Force "$install/data/profile"|Out-Null
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $names=if($what -eq 'history'){'Neutral.md'}else{foreach($i in 1..$owners){"Owner$i.md"}}
    $names=@($names)
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=$names
        active=0;sidebar_width=256.0;sidebar_visible=$false;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
    $model=@{}
    if($what -eq 'history'){$model['Neutral.md']="Neutral owner"}
    foreach($i in 1..$owners){$model["Owner$i.md"]=Body $i ($kib*1024)}
    $model['Unopened.md']=Body 9 (1024*1024)
    $original=@{}
    foreach($name in $model.Keys){
        [IO.File]::WriteAllText("$vault/$name",$model[$name])
        $original[$name]=SHA $model[$name]
        if((Get-FileHash "$vault/$name").Hash -cne $original[$name]){throw 'Wrong seed'}
    }
    $summary=[ordered]@{pin=$auth;case=$case;owners=$owners;kib=$kib;order=$Order;original=$original;host_image=$env:ImageVersion;run=$env:GITHUB_RUN_ID;status='INCOMPLETE'}
    $monitor=$null
    $proc=$null
    try {
        if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'Staged PE mismatch'}
        Move-Aside
        $start=Tick
        $proc=Start-Process -FilePath $binary -WorkingDirectory $scratch -PassThru
        $monitor=[IndependentMonitor]::new($proc.Id,"$out/graph.csv",$binary)
        $summary.pid=$proc.Id
        $summary.start=$proc.StartTime.ToUniversalTime().ToString('o')
        $summary.epoch=$monitor.Epoch
        $summary.frequency=$monitor.Freq
        Wait-Check 'main HWND' { $proc.Refresh(); $proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -eq 'nxmd' } 20
        $summary.windowMs=Millis $start
        $hwnd=$proc.MainWindowHandle
        if ((Get-FileHash $proc.MainModule.FileName).Hash -ne $ExpectedHash -or $proc.MainModule.FileName -ne $binary){throw 'Image identity'}
        [void][S5Gui]::ShowWindow($hwnd,9)
        Set-NativeFocus $hwnd
        Set-WindowSize
        Start-Sleep -Milliseconds 1200
        All-Bytes $model[$names[0]]
        State $names $names[0]
        if($what -eq 'history'){Measure-OwnerHistory}else{Measure-OwnerPoll}
        Phase 'shutdown'
        Stop-NativeApp
        if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'Changed staged app'}
        foreach($name in $model.Keys){
            if((Get-FileHash "$vault/$name").Hash -cne (SHA $model[$name])){throw "wrong final bytes $name"}
        }
        $summary.status='PASS'
    }catch{
        $summary.status='FAIL'
        $summary.error=$_.Exception.Message
        $summary.where=$_.ScriptStackTrace
        try{Save-Frame failure}catch{}
        throw
    }finally{
        if($proc -and !$proc.HasExited){Stop-Process -Id $proc.Id -Force;$proc.WaitForExit(6000)|Out-Null}
        if($monitor){
            try{$monitor.Finish()}catch{$summary.status='FAIL';$summary.samplerError=$_.Exception.Message}
        }
        if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
        Copy-Item $session "$out/session-final.json"
        $summary.final=@{}
        foreach($name in $model.Keys){
            if(Test-Path "$vault/$name"){$summary.final[$name]=(Get-FileHash "$vault/$name").Hash}
        }
        $summary.files=@(Get-ChildItem "$install/data" -File -Recurse -Force|ForEach-Object{[pscustomobject]@{rel=[IO.Path]::GetRelativePath($install,$_.FullName);bytes=$_.Length;sha=(Get-FileHash $_.FullName).Hash}})
        $summary|ConvertTo-Json -Depth 10 | Set-Content "$out/summary.json"
        if($summary.status -ne 'PASS'){Write-Host "Failure in $case"}
    }
    if($summary.status -ne 'PASS'){throw 'Sampler failure'}
}
New-Item -ItemType Directory results -Force | Out-Null
$variants=if($Order -eq 'AB'){@('s5','s6')}else{@('s6','s5')}
if($Kind -eq 'history'){foreach($variant in $variants){Run-Cell 'history' 4 256 $variant}}
else{
    foreach($cell in @(@(1,1024),@(10,8),@(4,1024))){
        foreach($variant in $variants){Run-Cell "poll-$($cell[0])" $cell[0] $cell[1] $variant}
    }
}

param([int]$Lane,[ValidateSet("AB","BA")][string]$Order)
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
    foreach($part in 1..4){
        Phase "edit-$index-$part"
        $times=@()
        foreach($step in 1..32){
            $n=($part-1)*32+$step
            $replacement=Marker $index $n
            $start=Tick
            Set-Clip $replacement
            $staged=[IndependentMonitor]::GetClipboardSequenceNumber()
            if([Windows.Forms.Clipboard]::GetText() -cne $replacement){
                Write-Observation rejectedStage @{index=$index;n=$n;sequence=$staged}
                [Windows.Forms.Application]::DoEvents()
                Set-Clip $replacement
                $staged=[IndependentMonitor]::GetClipboardSequenceNumber()
                if([Windows.Forms.Clipboard]::GetText() -cne $replacement){throw "Staging failed at $index $n"}
            }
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

        if($part -in 1,4){Census "edit-$index-$n"}
        if($part -eq 4){Save-Assert $name}
    }
    All-Bytes $model[$name]
    Write-Observation full @{name=$name;edits=128;sha=(SHA $model[$name])}
}
function Census([string]$name){
    Assert-Focus
    $proc.Refresh()
    $pre=@{threads=$proc.Threads.Count;handles=$proc.HandleCount;private=$proc.PrivateMemorySize64;cpu=$proc.TotalProcessorTime.Ticks}
    $threadRows=@()
    foreach($t in $proc.Threads){
        try{
            $threadRows+=@(@{id=$t.Id;started=$t.StartTime.ToUniversalTime().ToString('o');state=$t.ThreadState.ToString();ticks=$t.TotalProcessorTime.Ticks})
        } catch { $threadRows+=@(@{id=$t.Id;failed=$true}) }
    }
    $raw=& ./native/census.exe $proc.Id names-and-stacks
    if($LASTEXITCODE){throw 'census'}
    $proc.Refresh()
    $post=@{threads=$proc.Threads.Count;handles=$proc.HandleCount;private=$proc.PrivateMemorySize64;cpu=$proc.TotalProcessorTime.Ticks}
    # Keep module-relative stack provenance and type data. Drop object names/paths.
    $raw | ForEach-Object {
        if ($_ -match '^OBJECT ([a-f0-9]+) ([^ ]+) ') { "OBJECT $($Matches[1]) $($Matches[2])" }
        elseif ($_ -match '^[a-f0-9]+ [0-9]+ '){ $_ }
    } | Set-Content "$out/$name-handles.txt"
    $sessionState=Read-SmokeSnapshot $session|ConvertFrom-Json
    if($sessionState.version -ne 5 -or $sessionState.vault.current -cne $vault){throw 'session changed'}
    Write-Observation census @{pid=$proc.Id;stage=$name;pre=$pre;post=$post;rows=$threadRows}
}
function No-Draft {
    Wait-Check 'recovery retirement' { @(Get-ChildItem -LiteralPath $install/data -Recurse -Filter draft.json).Count -eq 0 }
}
function Measure-OwnerHistory {
    $fixed='Neutral.md'
    if($variant -eq 's6trace'){
        $setup=& ./native/census.exe $proc.Id enable
        Write-Observation setup @{result=$setup;exit=$LASTEXITCODE}
        if($LASTEXITCODE){throw 'late-bound handle creation stacks unavailable'}
    }
    Pause-Here 'neutral' 125
    Census 'neutral'
    foreach($i in 4,1,2,3) {
        $target="Owner$i.md"
        Phase "open-$i"
        Open-Target $target @($fixed,$target)
        if($i -ne 4){Edit-Target $i}
        Phase "close-$i"
        Keys '^w'
        State @($fixed) $fixed
        All-Bytes $model[$fixed]
        No-Draft
        Census "close-$i"
        Pause-Here "back-$i" 125
        Census "back-$i"
    }
    Pause-Here "extra" 210
    Census "extra"
}
function Run-Cell([string]$what,[int]$owners,[int]$kib,[string]$variant){
    $src=if($variant -ne 's5'){'artifacts'}else{'baseline'}
    $file=if($variant -ne 's5'){'archive'}else{'prior'}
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
        Measure-OwnerHistory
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
if($Lane -eq 1){Run-Cell 'history' 4 256 's5'; Run-Cell 'history' 4 256 's6'}
elseif($Lane -eq 2){Run-Cell 'history' 4 256 's6trace'}
else{throw 'invalid lane'}

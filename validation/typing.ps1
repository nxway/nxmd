$Order=$env:PAIRORDER
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type -Path ./validation/Monitor.cs
Add-Type -Path ./validation/TypeGesture.cs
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
function Save-Assert([string]$path){
    $expected=SHA $model[$path]
    $start=Tick
    Keys '^s'
    Wait-Check 'exact saved bytes' {(Read-SmokeSnapshot "$vault/$path" -Hash) -ceq $expected} 15
    Write-Observation save @{path=$path;sha=$expected;ms=(Millis $start)}
}
function No-Draft {
    Wait-Check 'recovery retirement' { @(Get-ChildItem -LiteralPath $install/data -Recurse -Filter draft.json).Count -eq 0 }
}
function Wait-Until([long]$from,[int]$ms){
    do{
        $remaining=$ms-(Millis $from)
        if($remaining -le 0){break}
        if($remaining -ge 15){[Threading.Thread]::Sleep([int][Math]::Min(250,$remaining-5))}
        else{[Threading.Thread]::Sleep(1)}
    }while($true)
    Check
}
function Observe-Cost {
    $fixed='Neutral.md'
    Save-Frame 'ready-8k'
    $sequence=if(($variant -eq 'new') -eq ($Order -eq 'BA')){
        @('onlyType','onlySelect','single0','single250','single32','replace250','replace0')
    }else{
        @('onlySelect','onlyType','single250','single0','single32','replace0','replace250')
    }
    $sequence+='replaceFinal'
    $cursor=0
    Phase quiet
    Pause-Here baseline 10
    foreach($test in $sequence){
        Phase "pre-$test"
        Keys '^{END}'
        Pause-Here "wait-$test" 4
        $replace=$test.StartsWith('replace')
        $select=if($replace){3}elseif($test -eq 'onlyType'){0}else{1}
        $delay=if($test.EndsWith('250')){250}elseif($test.EndsWith('32')){32}else{0}
        $rest=if($test -eq 'replaceFinal'){65}else{14}
        $trial=@()
        $monitor.Phase="run-$test"
        $epoch=Tick
        foreach($k in 0..5){
            $cursor+=1
            $literal=[string][char](97+$cursor%26)
            if($test -eq 'onlySelect'){$literal=''}
            elseif($replace){$literal='x'+$literal}
            if($replace){$model[$fixed]=$model[$fixed].Substring(0,$model[$fixed].Length-2)}
            $model[$fixed]+=$literal
            Wait-Until $epoch (1000*$k)
            $stamp=[DateTime]::UtcNow.ToString('o')
            $start=Tick
            $interval=[TypeGesture]::Send($literal,$replace,$select,$delay)
            $end=Tick
            $endUtc=[DateTime]::UtcNow.ToString('o')
            $collapse=$null
            if($k -lt 5 -and $select){
                Wait-Until $epoch (1000*$k+520)
                [TypeGesture]::Collapse()
                $collapse=Tick
            }
            $trial+=@(@{ordinal=$k;start=$start;utc=$stamp;end=$end;endUtc=$endUtc;collapse=$collapse;text=$literal;gap=$interval})
        }
        Wait-Until $epoch 6000
        $monitor.Phase="rest-$test"
        $time=Tick
        Wait-Until $time ($rest*1000)
        $done=Tick
        Phase "verify-$test"
        Write-Observation group @{test=$test;rest=$rest;delay=$delay;n=$select;rows=$trial;start=$epoch;stop=$time;done=$done;expected=(SHA $model[$fixed])}
        if($select){Require-Selection $model[$fixed].Substring($model[$fixed].Length-$select)}
        All-Bytes $model[$fixed]
        Wait-Check 'exact auto-committed source' {(Read-SmokeSnapshot "$vault/$fixed" -Hash) -ceq (SHA $model[$fixed])}
        Write-Observation verified @{test=$test;hash=(SHA $model[$fixed])}
    }
    Save-Assert $fixed
    State @($fixed) $fixed
    No-Draft
}
function Run-Cell([string]$what,[int]$owners,[int]$kib,[string]$variant){
    $src=if($variant -ne 's6'){'artifacts'}else{'baseline'}
    $file=if($variant -ne 's6'){'archive'}else{'prior'}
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
    $names=@('Neutral.md')
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=$names
        active=0;sidebar_width=256.0;sidebar_visible=$false;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
    $model=@{'Neutral.md'=[IO.File]::ReadAllText((Resolve-Path './plain.md').Path)}
    if([Text.Encoding]::UTF8.GetByteCount($model['Neutral.md']) -ne 8192){throw 'fixture'}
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
        Observe-Cost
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

foreach($version in $(if($Order -eq 'BA'){@('new','s6')}else{@('s6','new')})){
    Run-Cell 'typing' 1 8 $version
}

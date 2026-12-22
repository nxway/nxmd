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
    $monitor.Phase="census-$phase"
    $before=(Read-Logs)
    $snapshot=python ./validation/native.py $proc.Id $binary $vault $ExpectedHash $phase
    if($LASTEXITCODE -ne 0){throw 'External census failed'}
    $entry=$snapshot|ConvertFrom-Json
    if($entry.pid -ne $proc.Id -or $entry.stage -ne $phase){throw 'Wrong census process'}
    Write-Observation census $entry
    # Hold a short, input-free interval for any correlated catalog publications.
    # This separates publication after a census from the next nested witness.
    Start-Sleep -Milliseconds 1800
    $post=(Read-Logs)
    Write-Observation censusLog @{
        tag=$phase
        pre=[regex]::Matches($before,'catalog [0-9]+ refresh\b').Count
        post=[regex]::Matches($post,'catalog [0-9]+ refresh\b').Count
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
function Read-Logs {
    ((Get-ChildItem "$install/data/logs" -File -Filter '*.log'|ForEach-Object{Read-SmokeSnapshot $_.FullName}) -join "`n")
}
function Nest-Observe([string]$name,[string]$body){
    $before=(Read-Logs).Length
    $relative="Folder-297\Child\$name"
    $start=Tick
    [IO.File]::WriteAllText("$vault/$relative",$body)
    Wait-Check 'nested publication' {
        $raw=Read-Logs
        $raw.Length -gt $before -and $raw.Substring($before) -match 'Explorer catalog .*?ready=true unreadable=0'
    } 30
    $ms=Millis $start
    Keys '^p';Start-Sleep -Milliseconds 250
    Set-Clip $name
    Keys '^a'; Keys '^v';Start-Sleep -Milliseconds 350
    Keys '{ENTER}'
    State @('Neutral.md',$relative) $relative
    All-Bytes $body
    Keys '^w'
    State @('Neutral.md') 'Neutral.md'
    if((Read-SmokeSnapshot "$vault/$relative" -Hash) -cne (SHA $body)){throw 'Nested bytes mismatch'}
    Write-Observation watch @{relative=$relative;body=(SHA $body);observed=$ms;whole=(Millis $start)}
}
function Step([string]$mode,[int]$index){
    $expected='.'+('{0:x2}' -f ($index%256))
    $started=Tick
    if($mode -eq 'edit'){
        Set-Clip $expected.Substring(1)
        Keys '^{END}';Keys '+{LEFT}';Keys '+{LEFT}';Keys '^v'
    }elseif($mode -eq 'undo'){
        Keys '^z'
    }elseif($mode -eq 'redo'){
        Keys '^y'
    }else{throw 'step mode'}
    Keys '^{END}';Keys '+{LEFT}';Keys '+{LEFT}';Keys '+{LEFT}'
    Require-Selection $expected
    Keys '{RIGHT}'
    Write-Observation step @{mode=$mode;position=$index;expected=$expected;ms=(Millis $started)}
}
function Exercise-History {
    $fixed='Neutral.md'
    $src=$model[$fixed]
    $base=$src.Substring(0,$src.Length-2)
    Wait-Check 'complete catalog' {(Read-Logs) -match 'Explorer catalog .*?ready=true unreadable=0'} 45
    Pause-Here preWatch 7
    Nest-Observe 'ZXViolet.md' "Child α`r`nSuffix"
    Pause-Here clean 15
    Phase editing
    foreach($i in 1..320){
        Step edit $i
        if($i -eq 256){
            $model[$fixed]=$base+('{0:x2}' -f ($i%256))
            Save-Assert $fixed
            No-Draft
            Pause-Here cap 20
            Phase late
        }
    }
    $model[$fixed]=$base+('{0:x2}' -f (320%256))
    Save-Assert $fixed
    All-Bytes $model[$fixed]
    No-Draft
    Pause-Here saturated 20
    Phase undo
    foreach($i in 319..64){Step undo $i}
    Step undo 64
    All-Bytes ($base+'40')
    Pause-Here redoFull 12
    Phase redo
    foreach($i in 65..320){Step redo $i}
    Step redo 320
    All-Bytes ($base+'40')
    Phase branch
    Step undo 319
    Step edit 321
    Step redo 321
    Step undo 319
    Step redo 321
    $model[$fixed]=$base+'41'
    All-Bytes $model[$fixed]
    Save-Assert $fixed
    No-Draft
    Pause-Here final 12
    Nest-Observe 'ZXOrchid.md' "Child β`r`nSecond"
    All-Bytes $model[$fixed]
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
    $model=@{'Neutral.md'=[IO.File]::ReadAllText((Resolve-Path './larger.md').Path)}
    if([Text.Encoding]::UTF8.GetByteCount($model['Neutral.md']) -ne 262144){throw 'fixture'}
    $model['Neutral.md']=$model['Neutral.md'].Substring(0,$model['Neutral.md'].Length-3)+'.00'
    foreach($d in 1..512){[IO.Directory]::CreateDirectory("$vault/Folder-$d/Child")|Out-Null}
    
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
        Exercise-History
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
    Run-Cell 'owners' 1 256 $version
}

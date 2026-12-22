param([int]$Lane,[ValidateSet("AB","BA")][string]$Order)
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type -Path ./validation/Monitor.cs
$width=998
$height=671
function Fingerprint([string]$s){[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($s)))}
function Key([string]$chord){
    Assert-Focus
    if($monitor.Error){throw $monitor.Error}
    [Windows.Forms.SendKeys]::SendWait($chord)
}
function Witness([string]$label,[string]$wanted,[string[]]$keys,[string]$stage='controlled sentinel'){
    $monitor.Phase=$label
    if($stage -ceq $wanted){throw 'Self-echo is not a witness'}
    $proc.Refresh()
    $cpu=$proc.TotalProcessorTime.TotalMilliseconds
    [Windows.Forms.Clipboard]::SetText($stage)
    $pre=[IndependentMonitor]::GetClipboardSequenceNumber()
    $reads=[Collections.Generic.List[object]]::new()
    $start=[Diagnostics.Stopwatch]::StartNew()
    foreach($chord in $keys){Key $chord}
    $call=$start.Elapsed.TotalMilliseconds
    $arrival=$null
    $found=$null
    do{
        [Windows.Forms.Application]::DoEvents()
        Assert-Focus
        $seq=[IndependentMonitor]::GetClipboardSequenceNumber()
        if($pre -ne $seq){
            if($null -eq $arrival){$arrival=$start.Elapsed.TotalMilliseconds}
            try{
                $owned=[IndependentMonitor]::ClipPid($false)
                $openBy=[IndependentMonitor]::ClipPid($true)
                $from=$start.Elapsed.TotalMilliseconds
                $found=[Windows.Forms.Clipboard]::GetText()
                $until=$start.Elapsed.TotalMilliseconds
                $reads.Add([ordered]@{opening=$from;end=$until;owner=$owned;openedBy=$openBy;seq=$seq;after=[IndependentMonitor]::GetClipboardSequenceNumber();state=if([string]::Equals($found,$wanted,[StringComparison]::Ordinal)){'exact'}else{'wrong'}})
                if([string]::Equals($found,$wanted,[StringComparison]::Ordinal)){
                    $total=$start.Elapsed.TotalMilliseconds
                    $proc.Refresh()
                    Write-Observation ack @{reads=$reads.ToArray();label=$label;call=$call;arrival=$arrival;total=$total;pre=$pre;post=$seq;keys=$keys;hash=(Fingerprint $found);cpu_ms=$proc.TotalProcessorTime.TotalMilliseconds-$cpu}
                    return
                }
            }catch [Runtime.InteropServices.ExternalException]{$reads.Add([ordered]@{opening=$from;end=$start.Elapsed.TotalMilliseconds;owner=$owned;openedBy=$openBy;seq=$seq;after=[IndependentMonitor]::GetClipboardSequenceNumber();state='busy'})}
        }
        Start-Sleep -Milliseconds 9
    }while($start.ElapsedMilliseconds -lt 20000)
    throw "$label mismatch expected $(Fingerprint $wanted) observed $(Fingerprint $found) seq $pre to $seq"
}
function Save-Bytes([string]$label,[string]$hash){
    $monitor.Phase=$label
    $start=[Diagnostics.Stopwatch]::StartNew()
    Key '^s'
    Wait-Check $label {(Read-SmokeSnapshot $note -Hash) -ceq $hash} 20
    Write-Observation save @{label=$label;sha=$hash;ms=$start.Elapsed.TotalMilliseconds}
}
function Attempt([string]$version,[string]$pattern,[int]$kib){
    $package=if($version -eq 's6'){'artifacts'}else{'baseline'}
    $file=if($version -eq 's6'){'archive'}else{'prior'}
    $auth=Get-Content -Raw "authentication/$file.json"|ConvertFrom-Json
    $case="$version-$pattern-$kib"
    $out=(New-Item -ItemType Directory "results/$case").FullName
    $scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    Copy-Item -LiteralPath $package -Destination "$scratch/app" -Recurse
    $install=(Resolve-Path "$scratch/app").Path
    $binary=(Resolve-Path "$install/nxmd.exe").Path
    $ExpectedHash=$auth.exe
    $session="$install/data/profile/session.json"
    New-Item -ItemType Directory -Force "$install/data/profile"|Out-Null
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $note="$vault/01.md"
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@('00.md')
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
    $piece=if($pattern -eq 'crlf'){('x'*126)+"`r`n"}elseif($pattern -eq 'word'){('x'*127)+' '}else{'x'*128}
    $source=$piece*($kib*8-1)+('x'*128)
    if($source.Length -ne $kib*1024){throw 'fixture size'}
    $edited=$source.Substring(0,$source.Length-2)+'xb'
    [IO.File]::WriteAllText("$vault/00.md",'neutral')
    [IO.File]::WriteAllText($note,$source)
    $result=[ordered]@{pin=$auth;case=$case;version=$version;pattern=$pattern;kib=$kib;lane=$Lane;order=$Order;initial=(Fingerprint $source);expected=(Fingerprint $edited);status='INCOMPLETE'}
    $script:proc=$null
    $monitor=$null
    try {
        Start-NativeApp
        $result.pid=$proc.Id
        $monitor=[IndependentMonitor]::new($proc.Id,"$out/graph.csv",$binary)
        $result.frequency=$monitor.Freq
        Witness neutral 'neutral' @('^a','^c')
        $monitor.Phase='open'
        Invoke-Click ($client.X+72) ($client.Y+149)
        Wait-Check 'correct active' {
            $s=Read-SmokeSnapshot $session|ConvertFrom-Json
            $s.tabs.Count -eq 2 -and $s.tabs[$s.active] -ceq '01.md'
        }
        Start-Sleep -Seconds 3
        Save-Frame 'open'
        Witness full $source @('^a','^c')
        Witness repeat $source @('^c')
        # Separate warm row copy from first selection and immediate repeat.
        foreach ($idx in 1..22) {
            if($kib -ne 320) {
                Key '^{HOME}'
                Witness "f$idx" $source @('^a','^c')
            }
            Witness "c$idx" $source @('^c')
        }
        Key '^{END}'
        Witness edit 'xxb' @('^{END}','+{LEFT 2}','^v','+{LEFT 3}','^c') 'xb'
        Key '{RIGHT}'
        Save-Bytes changed $result.expected
        Witness afterEdit $edited @('^a','^c')
        Key '^{END}'
        Witness undo $source @('^z','^a','^c')
        Key '^{END}'
        Witness redo $edited @('^y','^a','^c')
        Key '^{END}'
        Witness undoSuffix 'xxx' @('^z','^{END}','+{LEFT 3}','^c')
        Save-Bytes restored $result.initial
        $monitor.Phase='retire'
        Key '^w'
        Wait-Check 'closed' {
            $s=Read-SmokeSnapshot $session|ConvertFrom-Json
            $s.tabs.Count -eq 1 -and $s.tabs[0] -ceq '00.md'
        }
        Witness returned 'neutral' @('^a','^c')
        Stop-NativeApp
        if((Get-FileHash $note).Hash -cne $result.initial -or [IO.File]::ReadAllText("$vault/00.md") -cne 'neutral'){throw 'Final bytes'}
        if(@(Get-ChildItem "$install/data" -Recurse -Filter draft.json).Count){throw 'Unexpected draft'}
        $result.status='MEASURED'
    }catch{
        $result.status='FAILED';$result.error=$_.Exception.Message;$result.where=$_.ScriptStackTrace
        try{Save-Frame failure}catch{}
    }finally{
        if($proc -and !$proc.HasExited){Stop-Process -Id $proc.Id -Force;$proc.WaitForExit(6000)|Out-Null}
        if($monitor){
            try{$monitor.Finish()}catch{$result.status='FAILED';$result.monitorError=$_.Exception.Message}
        }
        Copy-Item $session "$out/session-final.json"
        if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
        $result|ConvertTo-Json -Depth 9|Set-Content "$out/summary.json"
        $cases.Add($result)
    }
}
$cases=[Collections.Generic.List[object]]::new()
New-Item -ItemType Directory results -Force|Out-Null
$variants=if($Order -eq 'AB'){@('s5','s6')}else{@('s6','s5')}
foreach($shape in @('unbroken-64')){
    $pattern,$kib=$shape.Split('-')
    foreach($variant in $variants){Attempt $variant $pattern $kib}
}
$cases|ConvertTo-Json -Depth 9|Set-Content results/summary.json
if(@($cases|Where-Object {$_.status -ne 'MEASURED'}).Count){throw 'Incomplete observations'}

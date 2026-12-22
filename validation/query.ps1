param([int]$Lane,[ValidateSet("AB","BA")][string]$Order)
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type -Path ./validation/Monitor.cs
$width=900
$height=680
$env:NXMD_DIAGNOSTICS='verbose' # shipped native publication acknowledgements
# Use current default Graphite presentation predicates without sampling outside the client.
foreach($kind in @('find','vault-search')){
    $scriptText=Get-Content -Raw "scripts/windows-$kind.ps1"
    $start=$scriptText.IndexOf("@'",$scriptText.IndexOf('Add-Type -Referenced'))
    $end=$scriptText.IndexOf("'@",$start)
    if($start -lt 0 -or $end -lt $start){throw 'Missing current presentation witness'}
    Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.Runtime.InteropServices -TypeDefinition ($scriptText.Substring($start+2,$end-$start-2))
}
function Ink([string]$mode) {
    $bounds=Get-ClientBounds $hwnd
    $img=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $g=[Drawing.Graphics]::FromImage($img)
    try{
        $g.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$img.Size)
        Assert-Focus
        if($mode -eq 'find'){return [FindFrame]::Ink($img,0,0)[0] -gt 0}
        return [VaultFrame]::Row($img,0,0) -ge 0
    }finally{$g.Dispose();$img.Dispose()}
}
function Phase([string]$name){
    Assert-Focus
    if($monitor.Error){throw $monitor.Error}
    $monitor.Phase=$name
    Write-Observation phase @{label=$name;ticks=[Diagnostics.Stopwatch]::GetTimestamp()}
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
    if($sessionState.version -ne 5 -or $sessionState.vault.current -cne $vault -or $sessionState.tabs.Count -ne 1 -or $sessionState.tabs[$sessionState.active] -cne 'ZHome.md'){throw 'session changed'}
    Write-Observation census @{pid=$proc.Id;stage=$name;pre=$pre;post=$post;rows=$threadRows}
}
function Body {
    Send-Keys '^a'
    [Windows.Forms.Clipboard]::SetText('source-confirm')
    $seq=[IndependentMonitor]::GetClipboardSequenceNumber()
    Send-Keys '^c'
    Wait-Check 'exact body' {
        [Windows.Forms.Application]::DoEvents()
        if([IndependentMonitor]::GetClipboardSequenceNumber() -eq $seq){return $false}
        try{[string]::Equals([Windows.Forms.Clipboard]::GetText(),$homeText,[StringComparison]::Ordinal)}
        catch [Runtime.InteropServices.ExternalException]{$false}
    }
    Send-Keys '^{HOME}'
}
function Plateau([string]$stage){
    Phase $stage
    $clock=[Diagnostics.Stopwatch]::StartNew()
    while($clock.Elapsed.TotalSeconds -lt 125){
        if($proc.HasExited -or $monitor.Error){throw 'retirement invalid'}
        Assert-Focus
        Start-Sleep -Seconds 1
    }
    Census $stage
    Save-Frame $stage
}
function Series([string]$mode,[int]$number){
    $label="$mode$number"
    Phase "operate-$label"
    foreach($i in 1..12){
        if ($mode -ne 'copy'){
            $offset=([string](Read-SmokeSnapshot $logpath)).Length
            $key=if($mode -eq 'find'){'^f'}else{'^+f'}
            Send-Keys $key
            Send-Keys '^a'
            [Windows.Forms.Clipboard]::SetText('rainshadow')
            Send-Keys '^v'
            Wait-Check "paint $mode" {Ink $mode} 20
            if ($mode -eq 'search'){
                Wait-Check 'published and retired' {
                    $log=[string](Read-SmokeSnapshot $logpath)
                    if ($log.Length -lt $offset){return $false}
                    $tail=$log.Substring($offset)
                    $tail -match 'vault search publication first=(true|false) done=true files=1000 matches=2 elapsed_ms=' -and $tail.LastIndexOf('vault search worker idle') -gt $tail.LastIndexOf('vault search publication')
                } 30
            }
            if($i -eq 1){Save-Frame "$label-active"}
            Send-Keys '{ESC}'
            Wait-Check "dismiss $mode" {!(Ink $mode)}
        }
        Body
        Write-Observation roundtrip @{label=$label;i=$i;paint=($mode -ne 'copy')}
        if($i -in 1,6,12){Census "$label-$i"}
    }
    Plateau $label
}
function Run-Query([string]$variant){
    $s5=$variant -eq 's5'
    $src=if($s5){'baseline'}else{'artifacts'}
    $file=if($s5){'prior'}else{'archive'}
    $auth=Get-Content -Raw "authentication/$file.json"|ConvertFrom-Json
    $case="query-$variant"
    $out=(New-Item -ItemType Directory "results/$case").FullName
    $scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    Copy-Item -LiteralPath $src -Destination "$scratch/app" -Recurse
    $install=(Resolve-Path "$scratch/app").Path
    $binary=(Resolve-Path "$install/nxmd.exe").Path
    $ExpectedHash=$auth.exe
    $session="$install/data/profile/session.json"
    New-Item -ItemType Directory -Force "$install/data/profile"|Out-Null
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@('ZHome.md')
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
    $model=@{}
    $para="The valley runs from the mountains in the east to the beach in the west. A line of tree trunks.`r`n`r`n"
    $homeText=("# Test valley`r`n`r`nA rainshadow appears in the valley.`r`n`r`n"+$para*98).PadRight(10240,'x')
    if($homeText.Length -ne 10240){throw 'wrong size'}
    $model['ZHome.md']=$homeText
    foreach($i in 1..999){
        $heading=if($i -eq 999){'Rainshadow'}else{'Field'}
        $model["note$i.md"]="# $heading $i`r`n`r`n"+$para*10
    }
    foreach($name in $model.Keys){[IO.File]::WriteAllText("$vault/$name",$model[$name])}
    $summary=[ordered]@{pin=$auth;case=$case;lane=$Lane;order=$Order;host_image=$env:ImageVersion;run=$env:GITHUB_RUN_ID;status='INCOMPLETE'}
    $monitor=$null
    $script:proc=$null
    try {
        Start-NativeApp
        $monitor=[IndependentMonitor]::new($proc.Id,"$out/graph.csv",$binary)
        $summary.pid=$proc.Id
        $summary.frequency=$monitor.Freq
        $logpath=(Get-ChildItem "$install/data/logs" -Filter '*.log'|Select-Object -First 1).FullName
        Wait-Check 'catalog ready' {([string](Read-SmokeSnapshot $logpath)) -match 'catalog [^\r\n]+ ready'} 20
        Body
        if((Ink find) -or (Ink search)){throw 'initial presentation witness false positive'}
        if($variant -eq 's6trace'){
            $setup=& ./native/census.exe $proc.Id enable
            Write-Observation setup @{result=$setup;exit=$LASTEXITCODE}
            if($LASTEXITCODE){throw 'late-bound handle creation stacks unavailable'}
        }
        Plateau 'warm'
        Series copy 1
        $first=if($Lane -eq 1){'find'}else{'search'}
        $second=if($first -eq 'find'){'search'}else{'find'}
        Series $first 1
        Series $second 1
        Series $first 2
        Series $second 2
        Phase 'shutdown'
        Stop-NativeApp
        if(@(Get-ChildItem -LiteralPath $install/data -Recurse -Filter draft.json).Count){throw 'Unexpected draft'}
        if(@(Get-ChildItem -LiteralPath $vault -File).Count -ne 1000){throw 'Unexpected file count'}
        foreach($name in $model.Keys){
            if(![Linq.Enumerable]::SequenceEqual([IO.File]::ReadAllBytes("$vault/$name"),[Text.Encoding]::UTF8.GetBytes($model[$name]))){throw "Changed note $name"}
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
        Copy-Item $session "$out/session-final.json"
        if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
        $summary|ConvertTo-Json -Depth 9|Set-Content "$out/summary.json"
    }
    if($summary.status -ne 'PASS'){throw 'Sampler failure'}
}
New-Item -ItemType Directory results -Force|Out-Null
$variants=if($Lane -eq 4){@('s6','s6trace')}elseif($Order -eq 'AB'){@('s5','s6')}else{@('s6','s5')}
foreach($variant in $variants){Run-Query $variant}

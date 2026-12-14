# Validation-only driver. Product bytes come exclusively from the pinned archive.
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or ![Environment]::UserInteractive){throw 'Only a disposable interactive hosted desktop'}
. ./scripts/windows-portable-procmon.ps1
. ./scripts/windows-portable-copy.ps1
. ./scripts/windows-snapshot.ps1
# External window monitor from b2c7a599312f500d48640b1e4c59cc06ebef716d.
Add-Type -Path "$PSScriptRoot/geometry.cs"
if([Wnd]::SetThreadDpiAwarenessContext([IntPtr](-4)) -eq [IntPtr]::Zero){throw 'Observer DPI awareness'}
Add-Type -AssemblyName System.Windows.Forms
$desired=[ordered]@{display=[Windows.Forms.Screen]::PrimaryScreen.DeviceName;x=52;y=36;width=672;height=436;maximized=$false}
Add-Type -Path "$PSScriptRoot/Live.cs"
Add-Type -Path "$PSScriptRoot/mon.cs"
$tokens=$null; $errs=$null
$ast=[Management.Automation.Language.Parser]::ParseFile((Resolve-Path scripts/windows-smoke.ps1),[ref]$tokens,[ref]$errs)
$native=($tokens|Where-Object {$_.Kind -eq 'HereStringLiteral' -and $_.Value -match 'public static class NativeSmoke'})[0]
Add-Type -TypeDefinition $native.Value
$raw=(Resolve-Path raw).Path
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$env:LOCALAPPDATA=(mkdir "$scratch/isolated").FullName
$env:NXMD_DIAGNOSTICS='verbose'
Get-FileHash observation/*.*,scripts/footprint/*.*,scripts/windows-portable-procmon.ps1,scripts/windows-portable-copy.ps1,scripts/windows-snapshot.ps1,scripts/windows-smoke.ps1,.github/workflows/windows.yml|Select-Object Path,Hash|ConvertTo-Json|Set-Content results/components.json
$script:vaultKey=$null
$pin=Get-Content observation/pin.json -Raw|ConvertFrom-Json
$tool=& ./scripts/footprint/get-tool.ps1 $scratch $raw
Copy-Item "$raw/observer.json" results/
$exe=Copy-PortableExecutable 'package/nxmd.exe' "$scratch/trace-install"
$data=Join-Path (Split-Path $exe) 'data'
$config=(New-Item -ItemType Directory -Force "$data/profile").FullName
$vault=(mkdir "$scratch/test-vault").FullName
$hidden=Join-Path (mkdir "$vault/Nested").FullName 'Hidden.md'
$note=Join-Path $vault 'Trace.md'
$session=Join-Path $config 'session.json'
$backup=Join-Path $config 'session.v1.backup.json'
[IO.File]::WriteAllText($note,'controlled')
[IO.File]::WriteAllText($hidden,'untouched')
@{vault=$vault;tabs=@('Trace.md');active=0}|ConvertTo-Json|Set-Content -Encoding utf8NoBOM $session
$source=(Get-FileHash $session).Hash
Copy-Item $session "$raw/legacy.json"
function Now { [DateTime]::UtcNow.ToString('o') }
function Json($file,$v){ $v | ConvertTo-Json -Depth 10 | Set-Content -Encoding utf8NoBOM $file }
function Wait-Until($condition,[string]$why,[int]$ms=15000){
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do{
        if(& $condition){return}
        if($proc -and $proc.HasExited){throw "Early exit during $why"}
        Start-Sleep -Milliseconds 40
    }while($timer.ElapsedMilliseconds -lt $ms)
    throw "Deadline waiting for $why"
}
function Actor($process,$role,$image){
    if($process.MainModule.FileName -ine $image){throw 'Process image mismatch'}
    $actor=[ordered]@{role=$role;id=$process.Id;image=[IO.Path]::GetFileName($image);exe=$image;start=$process.StartTime.ToUniversalTime().ToString('o')}
    $spec.actors+=@($actor)
    return $actor
}
function Witness([string]$role){
    $id=[guid]::NewGuid().ToString()
    $reg="Software\nxmd-observer-test\$id"
    $base=Join-Path $scratch $id
    $names=@('portable/data/allowed.txt','vault/Note.md','outside/denied.txt')
    $files=@($names|ForEach-Object{[IO.Path]::GetFullPath((Join-Path $base $_))})
    foreach($file in $files){[void][IO.Directory]::CreateDirectory((Split-Path $file))}
    if(Test-Path "HKCU:\$reg"){throw 'Witness collision'}
    $pwsh=(Get-Command pwsh).Source
    try{
        $w=Start-Process $pwsh -ArgumentList "-NoProfile -File `"$PSScriptRoot/../scripts/footprint/probe.ps1`" `"$base`" $reg" -PassThru
        $a=Actor $w $role $pwsh
        $a.files=$files;$a.reg=$reg
        if(!$w.WaitForExit(30000) -or $w.ExitCode){throw 'Witness process failed'}
        $a.exitUtc=$w.ExitTime.ToUniversalTime().ToString('o')
        $markers=@()
        for($i=0;$i -lt 3;$i++){
            $want=[Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes("seed-$($names[$i])"))
            if([Convert]::ToHexString([IO.File]::ReadAllBytes($files[$i])) -cne $want){throw 'Witness byte mismatch'}
            $markers+="$id\$($names[$i].Replace('/','\'))"
        }
        if((Get-ItemPropertyValue -Path "HKCU:\$reg" -Name denied) -cne 'qualification'){throw 'Witness registry mismatch'}
        $markers+="$id\denied"
        # Generated only AFTER witness exit. Live marker presence cannot pass final scoring.
        $terminal=[guid]::NewGuid().ToString('N')+'.ok'
        $a.drain=Join-Path $base $terminal
        [IO.File]::WriteAllText($a.drain,'after')
        $markers+=$terminal
        $timer=[Diagnostics.Stopwatch]::StartNew()
        $a.progress=@()
        do{
            $sample=[ordered]@{ms=$timer.ElapsedMilliseconds}
            try{
                $sample.bytes=(Get-Item $pml).Length
                $sample.seen=[Live]::Seen($pml,$markers)
            }catch [System.IO.IOException]{
                $sample.ioCode=$_.Exception.GetBaseException().HResult -band 65535
            }
            $a.progress+=$sample
            if($sample.seen){$a.observedUtc=Now;return}
            Start-Sleep -Milliseconds 300
        }while($timer.Elapsed.TotalSeconds -lt 25)
        throw "Backing file did not expose post-exit progress for $role"
    }finally{
        if(Test-Path "HKCU:\$reg"){Remove-Item -LiteralPath "HKCU:\$reg" -Force}
    }
}
function Dpi-Px($logical,$dpi){return [int][math]::Round($logical*$dpi/96.0,[MidpointRounding]::AwayFromZero)}
function Frame($main){
    $dpi=[Wnd]::GetDpiForWindow($main)
    $info=[Wnd]::Display($main)
    $work=$info.Work
    $rect=[Wnd]::Bounds($main)
    return [ordered]@{utc=Now;dpi=$dpi;display=$info.Name;work=$work;left=$rect.Left;top=$rect.Top;width=$rect.Width;height=$rect.Height;normal=([Wnd]::IsWindowVisible($main) -and ![Wnd]::IsIconic($main) -and ![Wnd]::IsZoomed($main))}
}
function Exact($actual){
    return ($actual.normal -and $actual.display -ceq $desired.display -and
        $actual.left -eq ($actual.work.Left+(Dpi-Px $desired.x $actual.dpi)) -and
        $actual.top -eq ($actual.work.Top+(Dpi-Px $desired.y $actual.dpi)) -and
        $actual.width -eq (Dpi-Px $desired.width $actual.dpi) -and
        $actual.height -eq (Dpi-Px $desired.height $actual.dpi))
}
function Move-Observed($main,$a){
    $a.before=Frame $main
    $w=$a.before.work
    $dpi=$a.before.dpi
    $x=$w.Left+(Dpi-Px $desired.x $dpi)
    $y=$w.Top+(Dpi-Px $desired.y $dpi)
    $width=Dpi-Px $desired.width $dpi
    $height=Dpi-Px $desired.height $dpi
    if(!$a.before.normal -or $a.before.display -cne $desired.display -or ($x+$width) -gt $w.Right -or ($y+$height) -gt $w.Bottom -or (Exact $a.before)){throw 'Invalid native move precondition'}
    $a.moveMarker=Join-Path $scratch ([guid]::NewGuid().ToString('N')+'.move')
    $watch=[Renames]::new($session)
    try{
        [IO.File]::WriteAllText($a.moveMarker,'move')
        $a.moveUtc=Now
        $a.requestMs=$watch.Clock.Elapsed.TotalMilliseconds
        $a.moveTimings=[Wnd]::Move($main,$x,$y,$width,$height)
        $a.window=Frame $main
        if(!(Exact $a.window)){throw 'Requested placement not observed'}
        Wait-Until {$watch.Read().Count -gt 0} 'delayed window publication'
        $a.movePublications=$watch.Read()
        $a.moveAcknowledgedUtc=Now
        Verify-Session 1 -Placed
        Copy-Item $session "$raw/moved.json"
        if($a.movePublications.Count -ne 1 -or $a.movePublications[0] -lt ($a.requestMs+350)){throw 'Unexpected publication timing'}
    }finally{$watch.Dispose()}
}
function Verify-Session([int]$n,[switch]$Placed){
    $s=Read-SmokeSnapshot $session|ConvertFrom-Json
    if($s.version -ne $pin.version -or $s.vault.current -cne $vault -or $s.tabs.Count -ne 1 -or $s.tabs[0] -cne 'Trace.md' -or $s.active -ne 0 -or $s.recent.Count -or $s.sidebar_width -ne 256 -or $s.sidebar_visible -ne $true -or $s.vault.explorer.Count -ne $n){throw 'Wrong protected session'}
    if(!($s.PSObject.Properties.Name -ccontains 'window') -or @($s.PSObject.Properties).Count -ne 8){throw 'Incomplete session'}
    if($Placed){
        if(!$s.window -or @($s.window.PSObject.Properties).Count -ne 6){throw 'Window object'}
        foreach($k in $desired.Keys){if($s.window.$k -cne $desired[$k]){throw 'Wrong window publication'}}
    }elseif($null -ne $s.window){throw 'Unexpected initial placement'}
    if((Read-SmokeSnapshot $backup -Hash) -cne $source){throw 'Backup mismatch'}
    if($n){
        $r=$s.vault.explorer[0]
        if(!$script:vaultKey){$script:vaultKey=$r.identity}
        if($r.identity -cne $script:vaultKey){throw 'Explorer identity changed'}
        if($r.root -cne $vault -or $r.identity -cnotmatch '^[a-f0-9]{64}$' -or $r.expanded.Count -ne 1 -or $r.expanded[0] -cne 'Nested'){throw 'Explorer identity or expansion'}
    }
}
function Product([string]$role){
    $hash=(Get-FileHash $exe).Hash
    if($hash -ne $pin.executable){throw 'Product has changed'}
    $proc=Start-Process $exe -WorkingDirectory $scratch -PassThru
    try{
        $a=Actor $proc $role $exe
        $a.sha256=$hash
        Wait-Until {$proc.Refresh();$proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -ceq 'NXMD'} 'main window' 35000
        $main=$proc.MainWindowHandle
        $trace=(Get-ChildItem "$data/logs" -Filter "*-$($proc.Id).log").FullName
        $ready=if($role -eq 'upgrade'){'ready=true unreadable=0 rows=2 expanded=0'}else{'ready=true unreadable=0 rows=3 expanded=1'}
        Wait-Until {(Read-SmokeSnapshot $trace).Contains($ready)} 'tree readiness'
        $a.tree=Now
        [void][Live]::SetForegroundWindow($main)
        Wait-Until {[Live]::GetForegroundWindow() -eq $main} 'keyboard focus'
        if($role -eq 'upgrade'){
            if((Get-FileHash $session).Hash -cne $source -or (Test-Path $backup)){throw 'Preimage changed'}
            $a.originalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))
            if($a.originalHex -cne '636F6E74726F6C6C6564'){throw 'Wrong controlled seed'}
            $a.inputUtc=Now
            [Windows.Forms.SendKeys]::SendWait('^{END}')
            [Windows.Forms.SendKeys]::SendWait('x')
            Wait-Until {(Read-SmokeSnapshot $note) -ceq 'controlledx'} 'expected autosave' 12000
            $a.autosavedUtc=Now
            if((Get-FileHash $session).Hash -cne $source -or (Test-Path $backup)){throw 'Unexpected upgrade'}
            [NativeSmoke]::Click($main,76,([Mon]::Height($main)-28-19))
            Wait-Until {[NativeSmoke]::Dialog($proc.Id) -ne 0} 'workspace question'
            $dlg=[NativeSmoke]::Dialog($proc.Id)
            Wait-Until {[B08Text]::Button($dlg,'Upgrade workspace') -ne 0} 'workspace consent'
            $a.consentUtc=Now
            [void][NativeSmoke]::SendMessage([B08Text]::Button($dlg,'Upgrade workspace'),0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
            Wait-Until {[NativeSmoke]::Dialog($proc.Id) -eq 0 -and (Test-Path $backup)} 'published backup'
            Wait-Until {(Read-SmokeSnapshot $session|ConvertFrom-Json).version -eq $pin.version} 'workspace upgrade'
            Verify-Session 0
            Copy-Item $session "$raw/upgraded.json"
            $a.upgradedUtc=Now
            [NativeSmoke]::Click($main,100,119)
            Wait-Until {(Read-SmokeSnapshot $trace).Contains('explorer toggle: Nested rows=3 ')} 'Explorer toggle'
            Verify-Session 1
            $a.publishedUtc=Now
            Copy-Item $session "$raw/expanded.json"
            Move-Observed $main $a
        }else{
            Verify-Session 1 -Placed
            Wait-Until {Exact (Frame $main)} 'exact unseeded restore'
            $a.window=Frame $main
            if(!(Exact $a.window)){throw 'Restore unstable'}
        }
        Json "$raw/$role-native.json" $a.window
        if(!$proc.CloseMainWindow() -or !$proc.WaitForExit(15000) -or $proc.ExitCode -ne 0){throw 'No clean exit'}
        $a.exitUtc=$proc.ExitTime.ToUniversalTime().ToString('o')
        $a.finalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))
        if($a.finalHex -cne '636F6E74726F6C6C656478' -or [Convert]::ToHexString([IO.File]::ReadAllBytes($hidden)) -cne '756E746F7563686564' -or (Test-Path "$env:LOCALAPPDATA/nxmd")){throw 'Wrong final bytes or unexpected profile'}
        Verify-Session 1 -Placed
        Copy-Item $session "$raw/$role-session.json"
        Copy-Item $trace "$raw/$role.log"
        Copy-Item $backup "$raw/$role-backup.json"
        Copy-Item $note "$raw/$role-source.md"
        Copy-Item $hidden "$raw/$role-hidden.md"
    }finally{if(!$proc.HasExited){$proc.Kill();$proc.WaitForExit()};$proc.Dispose()}
}

function Extract-ETW($act){
    $events=@(Get-WinEvent -Path $etl -Oldest -FilterXPath "*[System[Execution[@ProcessID=$($act.id)]]]" -ErrorAction SilentlyContinue)
    if(!$events.Count){$events=@(Get-WinEvent -Path $etl -Oldest|Where-Object ProcessId -eq $act.id)}
    if(!$events.Count){throw 'No target ETW'}
    $rows=foreach($event in $events){
        [xml]$xml=$event.ToXml()
        $fields=[ordered]@{}
        foreach ($field in $xml.Event.EventData.Data) {if ($field.Name) {$fields[$field.Name]=$field.InnerText}}
        [pscustomobject]@{pid=$event.ProcessId;utc=$event.TimeCreated.ToUniversalTime().ToString("o");provider=$event.ProviderName;id=$event.Id;task=$event.TaskDisplayName;opcode=$event.OpcodeDisplayName;fields=($fields|ConvertTo-Json -Compress)}
    }
    $rows|Export-Csv -NoTypeInformation "$folder/$($act.role)-events.csv"
    foreach($part in 'File','Registry'){
        $count=@($rows|Where-Object provider -eq "Microsoft-Windows-Kernel-$part").Count
        $act["etw$part"]=$count
        if(!$count){throw "Missing $part provider activity"}
    }
}

function Capture([string]$kind){
    $folder=(mkdir "$raw/$kind").FullName
    $pml=Join-Path $folder 'fixture.pml'
    $csv=Join-Path $folder 'fixture.csv'
    $etl=Join-Path $folder 'events.etl'
    $spec=[ordered]@{kind=$kind;controller=$PID;data=$data;vault=$vault;actors=@();arm=Now}
    $name='nxmd-f2-'+[guid]::NewGuid().ToString('N')
    $owned=$false; $et=$false
    $stage='arm'
    try {
        $monitor=Start-PortableMonitor $folder $folder -QualifiedTool $tool
        if(!$monitor){throw 'Monitor did not start'}
        $owned=$true
        $spec.idle=Now
        $spec.monitor=@(Get-Process 'Procmon*'|Select-Object Id,Path,StartTime)
        if($kind -eq 'qualification'){
            $stage='synthetic'
            Witness 'qualification'
        }else{
            $stage='arm ETW'
            $providers=Join-Path $scratch 'providers.txt'
            @('Microsoft-Windows-Kernel-File 0xffffffffffffffff 5','Microsoft-Windows-Kernel-Registry 0xffffffffffffffff 5')|Set-Content -Encoding ascii $providers
            & logman start $name -ets -o $etl -f bin -max 512 -bs 256 -nb 64 256 -pf $providers *> "$folder/start.txt"
            if($LASTEXITCODE){throw 'ETW start'}
            $et=$true
            $stage='before'
            Witness 'before'
            $stage='legacy and upgrade'
            Product 'upgrade'
            $stage='restart'
            Product 'restart'
            if((Get-FileHash "$raw/moved.json").Hash -cne (Get-FileHash "$raw/upgrade-session.json").Hash -or (Get-FileHash "$raw/upgrade-session.json").Hash -cne (Get-FileHash "$raw/restart-session.json").Hash){throw 'Restart changed protected session'}
            $spec.restartBytesVerified=$true
            $stage='after'
            Witness 'after'
        }
        $stage='observed'
    }catch{
        $spec.error=$_.Exception.Message
        ($_|Out-String)+$_.ScriptStackTrace|Set-Content "$folder/error.txt"
    }finally{
        $spec.stopRequest=Now
        if($et){
            try{
                $spec.etw=[Mon]::Finish($name)
                if($spec.etw[0]){throw 'ETW stop'}
            }catch{
                $spec.etwStopError=$_.Exception.Message
                & logman stop $name -ets *> "$folder/stop.txt"
            }
        }
        if($owned){
            try{
                Invoke-MonitorCommand $tool '/Terminate' 30
                $spec.stopped=Now
                Invoke-MonitorCommand $tool ('/Quiet /OpenLog "{0}" /SaveAs "{1}"' -f $pml,$csv) 120
                $spec.exported=Now
            }catch{ $spec.stopError=$_.Exception.Message }
        }
        $spec.stage=$stage
        Json "$folder/spec.json" $spec
        Get-WinEvent -FilterHashtable @{LogName='System';StartTime=[datetime]$spec.arm} -ErrorAction SilentlyContinue |
            Select-Object TimeCreated,Id,ProviderName,Message | Export-Csv "$folder/system.csv" -NoTypeInformation
        $summary=[ordered]@{kind=$kind;arm=$spec.arm;idle=$spec.idle;stopRequest=$spec.stopRequest;stopped=$spec.stopped;exported=$spec.exported;stage=$stage;etw=$spec.etw;progress=@($spec.actors | ForEach-Object {[pscustomobject]$_} | Select-Object role,id,start,exitUtc,observedUtc,progress,sha256,tree,inputUtc,autosavedUtc,consentUtc,upgradedUtc,publishedUtc,moveUtc,requestMs,moveTimings,movePublications,moveAcknowledgedUtc,window,finalHex)}
        Json "results/$kind-clocks.json" $summary
    }
    python observation/score.py $folder
    $scored=$LASTEXITCODE -eq 0
    if($et){
        try{
            foreach($act in $spec.actors){
                if($act.role -in 'upgrade','restart'){
                    Extract-ETW $act
                }
            }
        }catch{
            $spec.decodeError=$_.Exception.Message
        }finally{
            Json "$folder/spec.json" $spec
            Json "results/providers.json" @{counts=@($spec.actors | Where-Object { $_.role -in 'upgrade','restart' } | ForEach-Object {[pscustomobject]$_} | Select-Object role,id,etwFile,etwRegistry)}
        }
    }
    if(!$scored -or $stage -ne 'observed' -or $spec.error -or $spec.stopError -or $spec.etwStopError -or $spec.decodeError){throw "Failed $kind at $stage. Inspect counters and encrypted originals."}
    if($kind -eq 'product'){
        python scripts/footprint/destinations.py $folder $data $vault
        if($LASTEXITCODE){throw 'Destination gate'}
    }
    Json "results/$kind-complete.json" @{completedUtc=Now;stage=$stage;scoreHash=(Get-FileHash observation/score.py).Hash}
}
Capture qualification
Capture product

# Additional observational controls only, in a disposable Windows job.
param([ValidateSet("switch","denied-switch","startup")][string]$Case)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
function Expect([string]$path,[string[]]$names,[int]$index,[string[]]$recent) {
    $want=[ordered]@{vault=$path;recent=@($recent);tabs=@($names);active=$index;sidebar_width=256.0;sidebar_visible=$true}
    return ($want|ConvertTo-Json -Compress)
}
function Verify($stage,$want){
    $actual=[IO.File]::ReadAllText($session)
    Event $stage @{expected=$want;actual=$actual;pid=$app.Id}
    if(![Text.Json.Nodes.JsonNode]::DeepEquals([Text.Json.Nodes.JsonNode]::Parse($want),[Text.Json.Nodes.JsonNode]::Parse($actual))){throw "Wrong full session $stage"}
}
function Restart {
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'unseeded restart'
    [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
}
function Show-Source([string]$want) {
    # Use the only filename in this vault. A different vault contains the
    # identical name with distinct text. Do not rely on the selected row path.
    Key '^p'
    Start-Sleep -Milliseconds 500
    Key '{ENTER}'
    Start-Sleep -Milliseconds 300
    Copy-All $want
    Event 'live-source' @{text=$want;pid=$app.Id}
}
function Observe-Picker([string]$path, [string]$expected, [bool]$deny) {
    Key '^o'
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'folder picker'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
    Key '^l'
    [Windows.Forms.Clipboard]::SetText($path);Key '^v';Key '{ENTER}'
    Start-Sleep -Milliseconds 800
    # Read back the navigated address, not the string used to drive Paste.
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^l';Key '^a';Key '^c'
    Wait-Until {Test-ClipboardText $path} 'folder readback'
    Event 'requested-and-selected' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
    $btn=[NativeSmoke]::GetDlgItem($dlg,1)
    $label=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$label,256)
    if($label.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
    $watch=[B08Publication]::new($session)
    try{
        [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
        Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'picker completion'
        $ack=$true
        try {Wait-Until {$watch.Consume() -and (Test-PublishedSwitch $session $expected)} 'switch persisted'}
        catch {if(!$deny -or $_.Exception.Message -cne '15 s watchdog: switch persisted'){throw};$ack=$false}
        Event 'publication' @{ack=$ack;denied=$deny}
        if($ack -eq $deny){throw 'Unexpected publication verdict'}
    }finally{$watch.Dispose()}
}
$v=(New-Item -ItemType Directory "$root/old Ω").FullName
$n=(New-Item -ItemType Directory "$root/requested 東京").FullName
$note="$v/Probe.md"
$hold=$null
try{
    if($Case -eq 'startup'){
        foreach($size in 10,100,1024,4096){
            $prefix="OPEN-$size"
            $block="## Heading`n`nOrdinary words with **emphasis** and a [link](#heading).`n`n| a | b |`n| --- | --- |`n| x | y |`n`n"
            $text="$prefix`n`n"+$block*[Math]::Floor(1KB*$size/$block.Length)
            [IO.File]::WriteAllText($note,$text)
            $hash=(Get-FileHash $note).Hash
            $want=Expect $v @('Probe.md') 0 @()
            for($i=0;$i -lt 3;$i++) {
                Guard
                [IO.File]::WriteAllText($session,$want)
                [Windows.Forms.Clipboard]::SetText('unseen')
                $clock=[Diagnostics.Stopwatch]::StartNew()
                Restart
                $hwndMs=$clock.Elapsed.TotalMilliseconds
                Key '^{HOME}';Key '+{END}';Key '^c'
                Wait-Until {Test-ClipboardText $prefix} 'first exact source line'
                $ready=$clock.Elapsed.TotalMilliseconds
                $app.Refresh()
                Event 'startup-copy' @{size=$size;trial=$i;bytes=(Get-Item $note).Length;hash=$hash;hwnd_ms=$hwndMs;ready_ms=$ready;pid=$app.Id;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;peak_working=$app.PeakWorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count}
                Verify "startup-$size" $want
                Close-App
                if((Get-FileHash $note).Hash -cne $hash){throw 'Changed source'}
            }
        }
        return
    }
    [IO.File]::WriteAllText($note,'old vault source')
    [IO.File]::WriteAllText("$n/Probe.md",'new vault source')
    $slot=(New-Item -Type Directory "$profile/recovery-v1/doc-study" -Force).FullName
    [IO.File]::WriteAllBytes("$slot/lease",[byte[]]@())
    $text='protected Ω'
    $sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
    @{draft=@{version=1;vault=$v;note='Probe.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$sha} | ConvertTo-Json -Depth 6 | Set-Content "$slot/draft.json" -Encoding utf8NoBOM
    function Proof { (@($note,"$n/Probe.md","$slot/draft.json","$slot/lease")|ForEach-Object {(Get-FileHash $_).Hash}) -join '/' }
    $initial=Proof
    Event 'initial' $initial
    $old=Expect $v @('Probe.md') 0 @()
    $switched=Expect $n @() 0 @($n)
    $opened=Expect $n @('Probe.md') 0 @($n)
    Open-App $v @('Probe.md')
    Copy-All 'old vault source'
    Verify 'old' $old
    $deny=$Case -eq 'denied-switch'
    if($deny){$hold=[IO.File]::Open($session,'Open','Read',[IO.FileShare]::ReadWrite)}
    Observe-Picker $n $switched $deny
    Verify 'after-picker' $(if($deny){$old}else{$switched})
    Show-Source 'new vault source'
    Verify 'after-open' $(if($deny){$old}else{$opened})
    Close-App
    if($hold){$hold.Dispose();$hold=$null}
    Restart
    if($deny){Copy-All 'old vault source';Verify 'restart' $old}
    else{Copy-All 'new vault source';Verify 'restart' $opened}
    Close-App
    if((Proof) -cne $initial){throw 'Manifest changed'}
    Event 'complete' (Proof)
} finally {
    if($hold){$hold.Dispose()}
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}

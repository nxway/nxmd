param([string]$Case)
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
    if ((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Restart hash mismatch'}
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
        if($Case -eq 'switch-transient'){
            Wait-Until { (Failures) -ge 1 } 'first denied switch'
            Release-Holder
        }
        $ack=$true
        try {Wait-Until {$watch.Consume() -and (Test-PublishedSwitch $session $expected)} 'switch persisted'}
        catch {if(!$deny -or $_.Exception.Message -cne '15 s watchdog: switch persisted'){throw};$ack=$false}
        Event 'publication' @{ack=$ack;denied=$deny}
        if($ack -eq $deny){throw 'Unexpected publication verdict'}
    }finally{$watch.Dispose()}
}

$env:NXMD_DIAGNOSTICS='verbose'
$watch=$null
$held=$null
$draftHold=$null
$caseClock=[Diagnostics.Stopwatch]::StartNew()
function Failures {
    $out=Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log"
    if(!$out){return 0}
    return @((Read-SmokeSnapshot $out.FullName) -split '\r?\n' | Where-Object {$_ -match 'Workspace generation [0-9]+ unpublished'}).Count
}
function Check-Lease([string]$record) {
    $stream=[IO.File]::Open("$record/lease",'Open','ReadWrite',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try {
        if($stream.Length -ne 0){throw 'Changed lease bytes'}
        $code=0
        try { $stream.Lock(0,1); $stream.Unlock(0,1) }
        catch { $code=$_.Exception.GetBaseException().HResult -band 65535 }
        Event 'lock' @{code=$code;pid=$app.Id;record=$record}
        if($code -ne 33){throw "No competing lock violation, code $code"}
    } finally { $stream.Dispose() }
}
function Hold([IO.FileShare]$sharing) {
    $script:held=[IO.File]::Open($session,'Open','Read',$sharing)
    Event 'hold' @{share=$sharing.ToString();ms=$caseClock.Elapsed.TotalMilliseconds;handle=$held.SafeFileHandle.DangerousGetHandle().ToInt64()}
}
function Release-Holder {
    $held.Dispose()
    $script:held=$null
    Event 'release' @{ms=$caseClock.Elapsed.TotalMilliseconds}
}
function Frame([string]$name) {
    $bounds=[Windows.Forms.Screen]::PrimaryScreen.Bounds
    $b=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $g=[Drawing.Graphics]::FromImage($b)
    try{
       $g.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$bounds.Size)
       $b.Save("$results/$name.png",[Drawing.Imaging.ImageFormat]::Png)
    }finally{$g.Dispose();$b.Dispose()}
}
function Exit-Prompt([string]$answer,[bool]$exits) {
    $main=$app.MainWindowHandle
    [void][F4Window]::PostMessage($main,16,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'workspace close prompt'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [B08Text]::Button($dlg,'Keep open') -ne 0} 'workspace prompt foreground'
    $labels=@('Keep open','Retry','Close without saving workspace')
    $buttons=@()
    foreach($id in $labels){
        $hwnd=[B08Text]::Button($dlg,$id)
        $text=[B08Text]::Caption($hwnd)
        if($text.Replace('&','') -cne $labels[$buttons.Count]){Frame 'unexpected';throw "Unexpected prompt action $id $hwnd $text"}
        $buttons+=$hwnd
    }
    Event 'decision' @{answer=$answer;dlg=$dlg.ToInt64();pid=$app.Id;fg=[NativeSmoke]::GetForegroundWindow().ToInt64();buttons=$labels;failures=(Failures)}
    Frame "decision-$answer-$($caseClock.ElapsedMilliseconds)"
    if($Case -eq 'prompt-late'){
        Release-Holder
        Start-Sleep -Milliseconds 1200
        if($watch.Consume() -or (Get-FileHash $session).Hash -cne $preHash){throw 'Publication ran during decision'}
        Event 'paused' @{pid=$app.Id;elapsed=$operate.Elapsed.TotalMilliseconds}
    }
    if($answer -eq 'escape'){Key '{ESC}'}
    elseif($answer -eq 'default'){Key '{ENTER}'}
    else{
        $index=[Array]::IndexOf($labels,$answer)
        if($index -lt 0){throw "unknown decision $answer"}
        [void][NativeSmoke]::SendMessage($buttons[$index],0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    }
    if($exits){
        if(!$app.WaitForExit(15000) -or $app.ExitCode -ne 0){throw 'Expected accepted close and successful exit'}
        Event 'exit' $app.Id
        $app.Dispose()
        $script:app=$null
    }else{
        Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [NativeSmoke]::IsWindowEnabled($main) -and [NativeSmoke]::GetForegroundWindow() -eq $main} 'vetoed close returns foreground'
    }
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class B08Text {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,StringBuilder p);
 delegate bool Visitor(IntPtr h, IntPtr u);
 [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Visitor cb, IntPtr arg);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder name,int n);
 public static IntPtr Button(IntPtr dialog, string label){
    var match=IntPtr.Zero;
    EnumChildWindows(dialog,(h,u)=>{
        var kind=new StringBuilder(128);
        GetClassName(h,kind,kind.Capacity);
        if(string.Equals(kind.ToString(),"Button",StringComparison.OrdinalIgnoreCase) && Caption(h).Replace("&","")==label){match=h;return false;}
        return true;
    },IntPtr.Zero);
    return match;
 }
 [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out Rect r);
 struct Rect {public int x,y,w,h;}
 public static int[] Size(IntPtr h){ Rect r; if (!GetClientRect(h,out r)) throw new InvalidOperationException();return new[]{r.w,r.h}; }
 public static string Caption(IntPtr h){var b=new StringBuilder(512);if(h!=IntPtr.Zero) SendMessage(h,13,(IntPtr)512,b);return b.ToString();}
}
'@
function Status-Ink {
    $wh=[B08Text]::Size($app.MainWindowHandle)
    $pos=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,0,($wh[1]-24))
    $bmp=[Drawing.Bitmap]::new($wh[0],24)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $xlist=@()
    try {
        $g.CopyFromScreen($pos[0],$pos[1],0,0,$bmp.Size)
        for($x=170;$x -lt $bmp.Width;$x++){
            for($y=0;$y -lt 24;$y++){
                $c=$bmp.GetPixel($x,$y)
                if($c.R -gt 150 -and $c.R-$c.G -gt 52){ $xlist+=$x; break }
            }
        }
        Event 'status-paint' @{width=$wh[0];height=$wh[1];ink=$xlist.Count;last=$xlist[-1]}
        return ,$xlist
    }finally{$g.Dispose();$bmp.Dispose()}
}
function Stop-Exact {
    Event 'terminate' @{pid=$app.Id;failed=(Failures);ms=$caseClock.Elapsed.TotalMilliseconds}
    $app.Kill()
    $app.WaitForExit()
    $app.Dispose()
    $script:app=$null
}
function Launch-Again($expected,[string]$source) {
    Verify 'pre-restart' $expected
    Restart
    Copy-All $source
    Event 'unseeded' @{pid=$app.Id;main=$app.MainWindowHandle.ToInt64();fg=[NativeSmoke]::GetForegroundWindow().ToInt64();source=$source}
    Verify 'restart' $expected
    if($Case -ne 'replaced-profile'){Check-Lease $slot}
    Close-App
}
function Wait-Payload([string]$wanted) {
    Wait-Until {$watch.Consume() -and (Test-PublishedSwitch $session $wanted)} 'complete six-field replacement'
    if($operate.Elapsed.TotalSeconds -ge 15){throw '15s original deadline exceeded'}
    Event 'positive' @{ms=$operate.Elapsed.TotalMilliseconds;failures=(Failures)}
    Verify 'published' $wanted
}
$v=(New-Item -Type Directory "$root/old Ω").FullName
$n=(New-Item -Type Directory "$root/requested 東京").FullName
$note="$v/Probe.md"
[IO.File]::WriteAllText($note,'old vault source')
[IO.File]::WriteAllText("$v/Other.md",'second note.')
[IO.File]::WriteAllText("$n/Probe.md",'new vault source')
# A held recovery lease would itself deny renaming the parent on NTFS.
# In this case create the intact record after the startup scan, before the move.
$fixtureRoot=if($Case -eq 'replaced-profile'){$root}else{$profile}
$slot=(New-Item -Type Directory "$fixtureRoot/recovery-v1/doc-study" -Force).FullName
[IO.File]::WriteAllBytes("$slot/lease",[byte[]]@())
$text='protected Ω'
$sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='Probe.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$sha} | ConvertTo-Json -Depth 6 | Set-Content "$slot/draft.json" -Encoding utf8NoBOM
function Proof { (@($note,"$v/Other.md","$n/Probe.md","$slot/draft.json","$slot/lease")|ForEach-Object {(Get-FileHash -LiteralPath $_).Hash}) -join '/' }
$initial=Proof
Event 'input' @{hashes=$initial;case=$Case;script=(Get-FileHash $PSCommandPath).Hash}
$old=Expect $v @('Probe.md','Other.md') 1 @()
$one=Expect $v @('Probe.md') 0 @()
$switched=Expect $n @() 0 @($n)
$opened=Expect $n @('Probe.md') 0 @($n)
$foreign=Expect $v @('Other.md','Probe.md') 1 @($v)
$discard='Close without saving workspace'
try{
    if($Case -like 'focus-*'){
        Open-App $v @('Probe.md','Other.md') 1
        Copy-All 'second note.'
        Verify 'pre' $old
        Check-Lease $slot
        if(![F4Window]::MoveWindow($app.MainWindowHandle,10,10,985,640,$true)){throw 'resize failure'}
        Start-Sleep -Milliseconds 400
        $wh=[B08Text]::Size($app.MainWindowHandle)
        $watch=[B08Publication]::new($session)
        if($Case -eq 'focus-retry'){
            Hold 'ReadWrite'
            $preHash=(Get-FileHash $session).Hash
        }
        Key '^w'
        Copy-All 'old vault source'
        if($Case -eq 'focus-retry'){
            Wait-Until {(Failures) -eq 6} 'exhaustion'
            Exit-Prompt 'default' $false
            Copy-All 'old vault source'
            Release-Holder
            Start-Sleep -Milliseconds 500
            if($watch.Consume() -or (Status-Ink).Count -lt 45){throw 'missing warning'}
        }else{
            Wait-Until {$watch.Consume() -and (Test-PublishedSwitch $session $one)} 'healthy close'
        }
        Frame 'focused-before'
        $x=849
        $y=$wh[1]-14
        Event 'click' @{x=$x;y=$y;fg=[NativeSmoke]::GetForegroundWindow().ToInt64();pid=$app.Id}
        $operate=[Diagnostics.Stopwatch]::StartNew()
        [NativeSmoke]::Click($app.MainWindowHandle,$x,$y)
        if($Case -eq 'focus-retry'){Wait-Payload $one}
        # Record the full original copy oracle first. Explicit refocus is a separate control.
        $sentinel=[Guid]::NewGuid().ToString()
        [Windows.Forms.Clipboard]::SetText($sentinel)
        Key '^a';Key '^c'
        $verdict='PASS'
        try {Wait-Until {Test-ClipboardText 'old vault source'} 'exact clipboard source'}
        catch {if($_.Exception.Message -cne '15 s watchdog: exact clipboard source'){throw};$verdict='FAIL'}
        $payload=[Windows.Forms.Clipboard]::GetText()
        Event 'implicit-copy' @{verdict=$verdict;expected='old vault source';sentinel=$sentinel;actual=$payload;fg=[NativeSmoke]::GetForegroundWindow().ToInt64()}
        if($payload -cne $sentinel -and $payload -cne 'old vault source'){throw 'unexpected clipboard payload'}
        Frame 'after-implicit'
        if((Status-Ink).Count){throw 'stale warning'}
        [NativeSmoke]::Click($app.MainWindowHandle,350,137)
        Copy-All 'old vault source'
        Event 'explicit-copy' @{actual=[Windows.Forms.Clipboard]::GetText();pid=$app.Id;fg=[NativeSmoke]::GetForegroundWindow().ToInt64()}
        Frame 'after-explicit'
        Verify 'confirmed' $one
        Stop-Exact
        Launch-Again $one 'old vault source'
    }elseif($Case -like 'switch-*'){

        $old=$one
        Open-App $v @('Probe.md')
        Copy-All 'old vault source'
        Verify 'pre' $old
        Check-Lease $slot
        Hold 'ReadWrite'
        $deny=$Case -eq 'switch-discard'
        Observe-Picker $n $switched $deny
        Verify 'after-picker' $(if($deny){$old}else{$switched})
        Show-Source 'new vault source'
        Verify 'after-open' $(if($deny){$old}else{$opened})
        if($deny){
            if((Failures) -ne 6){throw 'Expected six attempts'}
            Exit-Prompt $discard $true
            Release-Holder
            Launch-Again $old 'old vault source'
        }else{
            Stop-Exact
            Launch-Again $opened 'new vault source'
        }
    }else{
        Open-App $v @('Probe.md','Other.md') 1
        Copy-All 'second note.'
        Verify 'before' $old
        if($Case -ne 'replaced-profile'){Check-Lease $slot}
        if($Case -eq 'status'){
            if(![F4Window]::MoveWindow($app.MainWindowHandle,10,10,985,640,$true)){throw 'resize failure'}
            Start-Sleep -Milliseconds 400
            Frame 'clean'
            if((Status-Ink).Count){throw 'unexpected initial warning'}
        }
        $prior=[IO.File]::ReadAllBytes($session)
        $preHash=(Get-FileHash $session).Hash
        Event 'baseline' @{actual=$preHash;pid=$app.Id;hwnd=$app.MainWindowHandle.ToInt64();fg=[NativeSmoke]::GetForegroundWindow().ToInt64()}
        switch($Case){
            'modified' { [IO.File]::WriteAllText($session,$foreign) }
            'substitution' { [IO.File]::Move($session,"$root/original");[IO.File]::WriteAllBytes($session,$prior) }
            'deletion' { [IO.File]::Delete($session) }
            'replaced-profile' {
                [IO.Directory]::Move($slot,"$profile/recovery-v1/doc-study")
                $slot=(Get-Item "$profile/recovery-v1/doc-study").FullName
                if((Proof) -cne $initial){throw 'bad moved profile preimage'}
                [IO.Directory]::Move($profile,"$root/original")
                $slot=(Get-Item "$root/original/recovery-v1/doc-study").FullName
                [IO.Directory]::CreateDirectory($profile) | Out-Null
                [IO.File]::Move("$root/original/session.json",$session)
            }
            'delete-sharing' { Hold ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete) }
            default { Hold 'ReadWrite' }
        }
        $external=$Case -in 'modified','deletion','substitution','replaced-profile'
        $before=if(Test-Path $session){(Get-FileHash $session).Hash}else{'absent'}
        $watch=[B08Publication]::new($session)
        $operate=[Diagnostics.Stopwatch]::StartNew()
        Key '^w'
        Copy-All 'old vault source'
        Event 'after-tab' @{ms=$operate.Elapsed.TotalMilliseconds;fg=[NativeSmoke]::GetForegroundWindow().ToInt64();text='old vault source';errors=(Failures)}
        if($Case -eq 'status'){
            Wait-Until {(Failures) -gt 0} 'denial'
            Frame 'retrying'
            Wait-Until {(Failures) -eq 6} 'exhaustion'
            Exit-Prompt 'default' $false
            Copy-All 'old vault source'
            Release-Holder
            Start-Sleep -Milliseconds 500
            Frame 'stopped'
            $ink=Status-Ink
            if($ink.Count -lt 45 -or $watch.Consume()){throw 'missing warning or unexpected automatic renewal'}
            $wh=[B08Text]::Size($app.MainWindowHandle)
            $operate.Restart()
            [NativeSmoke]::Click($app.MainWindowHandle,($ink[-1]-7),($wh[1]-14))
            Wait-Payload $one
            Copy-All 'old vault source'
            Start-Sleep -Milliseconds 300
            Frame 'saved'
            if((Status-Ink).Count){throw 'stale warning'}
            Stop-Exact
            Launch-Again $one 'old vault source'
        }elseif($Case -eq 'delete-sharing'){
            Release-Holder
            Wait-Payload $one
            Stop-Exact
            Launch-Again $one 'old vault source'
        }elseif($external){
            Wait-Until {(Failures) -eq 1} 'conflict'
            Exit-Prompt 'Retry' $false
            Copy-All 'old vault source'
            Exit-Prompt $discard $true
            $after=if(Test-Path $session){(Get-FileHash $session).Hash}else{'absent'}
            Event 'foreign-post' @{before=$before;after=$after}
            if($before -cne $after -or $watch.Consume()){throw 'Unexpected publication across conflict'}
            if($Case -eq 'deletion'){
                Restart
                Frame 'no-session'
                if(Test-Path $session){throw 'Deleted session replaced at restart'}
                Event 'unseeded' @{pid=$app.Id;absent=$true}
                Stop-Exact
            }elseif($Case -eq 'modified'){Launch-Again $foreign 'old vault source'}
            else{Launch-Again $old 'second note.'}
        }elseif($Case -eq 'prompt-late'){
            Wait-Until {(Failures) -gt 0} 'denial'
            Exit-Prompt 'Keep open' $false
            Wait-Payload $one
            Copy-All 'old vault source'
            Stop-Exact
            Launch-Again $one 'old vault source'
        }elseif($Case -eq 'kill'){
            if((Failures) -lt 1){throw 'Missing denial'}
            Stop-Exact
            Release-Holder
            if((Get-FileHash $session).Hash -cne $preHash){throw 'Changed denied state'}
            Launch-Again $old 'second note.'
        }elseif($Case -eq 'dirty'){
            [IO.File]::WriteAllText($note,'foreign')
            Key '^{END}'; Key 'q'
            Copy-All 'old vault sourceq'
            [void][F4Window]::PostMessage($app.MainWindowHandle,16,[IntPtr]::Zero,[IntPtr]::Zero)
            Wait-Until { @(Get-ChildItem "$profile/recovery-v1/*/draft.json" | Where-Object {$_.DirectoryName -ne $slot}).Count -eq 1 } 'dirty checkpoint'
            Copy-All 'old vault sourceq'
            if([NativeSmoke]::Dialog($app.Id) -ne 0 -or [IO.File]::ReadAllText($note) -cne 'foreign'){throw 'dirty veto'}
            $other=Get-ChildItem "$profile/recovery-v1/*/draft.json" | Where-Object {$_.DirectoryName -ne $slot}
            $rec=[IO.File]::ReadAllText($other.FullName)|ConvertFrom-Json
            if($rec.draft.text -cne 'old vault sourceq' -or $rec.draft.note -cne 'Probe.md'){throw 'checkpoint contents'}
            Check-Lease $other.DirectoryName
            Event 'dirty-veto' $rec
            $beforeDraft=(Get-FileHash $other.FullName).Hash
            $draftHold=[IO.File]::Open($other.FullName,'Open','Read','ReadWrite')
            Key 'r'
            Copy-All 'old vault sourceqr'
            [void][F4Window]::PostMessage($app.MainWindowHandle,16,[IntPtr]::Zero,[IntPtr]::Zero)
            Wait-Until { @((Read-SmokeSnapshot (Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log").FullName) -split '\r?\n' | Where-Object {$_ -match 'Window close blocked by unsaved note'}).Count -ge 2 } 'checkpoint veto'
            Copy-All 'old vault sourceqr'
            if([NativeSmoke]::Dialog($app.Id) -ne 0 -or (Get-FileHash $other.FullName).Hash -cne $beforeDraft){throw 'draft lost or close prompt bypassed dirty veto'}
            Event 'protected-veto' $beforeDraft
            Frame 'denied-checkpoint'
            $draftHold.Dispose()
            $draftHold=$null
            Key '^s'
            Wait-Until { ((Read-SmokeSnapshot $other.FullName)|ConvertFrom-Json).draft.text -ceq 'old vault sourceqr' } 'new checkpoint after release'
            if([IO.File]::ReadAllText($note) -cne 'foreign'){throw 'dirty overwrite'}
            Event 'converged-draft' ([IO.File]::ReadAllText($other.FullName)|ConvertFrom-Json)
            Stop-Exact
            Release-Holder
            $proof2=Proof
            if($proof2.Substring(64) -cne $initial.Substring(64)){throw 'other bytes changed'}
            $initial=$proof2
        }else{
            Wait-Until {(Failures) -eq 6} 'bounded failed attempts'
            if($operate.Elapsed.TotalSeconds -gt 15){throw 'budget overrun'}
            Verify 'exhaustion' $old
            Frame 'exhaustion'
            if($Case -eq 'retry'){
                $next=$one|ConvertFrom-Json
                $next.sidebar_visible=$false
                $one=$next|ConvertTo-Json -Compress
                Event 'newer-after-exhaustion' $one
                Key '^+l'
                Copy-All 'old vault source'
            }
            Exit-Prompt 'Keep open' $false
            Copy-All 'old vault source'
            Exit-Prompt 'escape' $false
            Release-Holder
            Start-Sleep -Milliseconds 1150
            if((Failures) -ne 6 -or $watch.Consume() -or (Get-FileHash $session).Hash -cne $preHash){throw 'Exhaustion renewed'}
            if($Case -eq 'retry'){
                Exit-Prompt 'Retry' $true
                if(!$watch.Consume()){throw 'No explicit publication'}
                Launch-Again $one 'old vault source'
            }else{
                Exit-Prompt $discard $true
                if($watch.Consume()){throw 'Unexpected discard publication'}
                Launch-Again $old 'second note.'
            }
        }
    }
    if((Proof) -cne $initial){throw 'Note, draft or lease changed'}
    Event 'complete' (Proof)
}catch{
    Event 'fault' @{message=$_.Exception.Message;detail=$_.ScriptStackTrace}
    Frame 'fault'
    throw
}finally{
    if($draftHold){$draftHold.Dispose()}
    if($held){$held.Dispose()}
    if($watch){$watch.Dispose()}
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}

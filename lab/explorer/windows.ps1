param([string]$Case)
. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
function Restart {
    if ((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Restart hash mismatch'}
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'unseeded restart'
    [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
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

        Wait-Until {$watch.Consume() -and (Current).vault.current -ceq $path} 'switch persisted'
        Event 'switched' (Current)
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
 public static string Caption(IntPtr h){var b=new StringBuilder(512);if(h!=IntPtr.Zero) SendMessage(h,13,(IntPtr)512,b);return b.ToString();}
}
'@
function Stop-Exact {
    Event 'terminate' @{pid=$app.Id;failed=(Failures);ms=$caseClock.Elapsed.TotalMilliseconds}
    $app.Kill()
    $app.WaitForExit()
    $app.Dispose()
    $script:app=$null
}
function Log-Text {
    if(!$script:trace){
        $script:trace=(Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log").FullName
    }
    if($trace){return (Read-SmokeSnapshot $trace)}
    return ''
}
function Wait-Tree([int]$rows,[int]$expanded,[int]$epoch=1,[int]$unreadable=0){
    $pattern="Explorer catalog epoch=VaultId\($epoch\) revision=\d+ ready=true unreadable=$unreadable rows=$rows expanded=$expanded\b"
    Wait-Until {(Log-Text) -match $pattern} "ready tree $pattern"
    Event 'ready' @{pid=$app.Id;rows=$rows;expanded=$expanded;epoch=$epoch;unreadable=$unreadable}
    Start-Sleep -Milliseconds 180
}
function Touch-Row([int]$index,[int]$rows,[string]$state='true'){
    $prior=[regex]::Matches((Log-Text),'explorer toggle:').Count
    $clockToggle=[Diagnostics.Stopwatch]::StartNew()
    [NativeSmoke]::Click($app.MainWindowHandle,100,(119+30*$index))
    $sent=$clockToggle.Elapsed.TotalMilliseconds
    do{
        $lines=[regex]::Matches((Log-Text),'explorer toggle: [^\r\n]+')
        if($lines.Count -gt $prior){break}
        Start-Sleep -Milliseconds 4
    }while($clockToggle.ElapsedMilliseconds -lt 15000)
    $elapsed=$clockToggle.Elapsed.TotalMilliseconds
    $line=$lines[$prior].Value
    Event 'toggle' @{pid=$app.Id;line=$line;row=$index;sent_ms=$sent;observed_ms=$elapsed}
    if($lines.Count -ne ($prior+1) -or $line -notmatch "rows=$rows elapsed_us=\d+" -or ($state -and $line -notmatch "ready=$state\b")){throw "wrong toggle at row $index expected $rows $state, got $line"}
}
function Inspect-Tree($label){
    $s=Current
    Event $label $s
    if($s.version -ne 2 -or $s.tabs.Count -ne 0 -or $s.active -ne 0 -or $s.sidebar_width -ne 256 -or !$s.sidebar_visible -or !$s.vault.current){throw 'unexpected core workspace'}
    $s
}
function Paths($s,$at,[string]$expect){
    $rec=@($s.vault.explorer | Where-Object {$_.root -ceq $at})
    if($expect -eq 'absent'){if($rec.Count){throw "unexpected record $at"};return}
    if($rec.Count -ne 1 -or $rec[0].identity -cnotmatch '^[a-f0-9]{64}$' -or ($rec[0].expanded -join '|') -cne $expect){throw "wrong $at record expected $expect"}
}
function Fresh-Tree($dir){
    New-Item -ItemType Directory -Force "$dir/Parent/Child"|Out-Null
    [IO.File]::WriteAllText("$dir/Parent/Child/hidden.md", "Ω $dir")
    [IO.File]::WriteAllText("$dir/Probe.md", "top $dir")
}
function Start-Tree([string]$label='new'){
    $script:trace=$null
    if((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Start hash mismatch'}
    $timer=[Diagnostics.Stopwatch]::StartNew()
    if($label -eq 'new'){
        $script:app=Start-Process $exe -ArgumentList $va -WorkingDirectory $root -PassThru
        Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'main window'
        [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
        Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'new foreground'
    }else{Restart}
    $timer.Stop()
    Event 'startup' @{kind=$label;sha=$env:F4_LC_PACKAGE_HASH;ms=$timer.Elapsed.TotalMilliseconds;pid=$app.Id;hwnd=$app.MainWindowHandle.ToInt64()}
    if($app.MainWindowTitle -cne 'NXMD'){throw 'wrong main title'}
}
function Sample-Tree([string]$stage){
    $app.Refresh()
    Event 'resources' @{stage=$stage;pid=$app.Id;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count;user=[TreeWindow]::GetGuiResources($app.Handle,1);gdi=[TreeWindow]::GetGuiResources($app.Handle,0)}
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class TreeWindow {
 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr h, uint mode);
 [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, [Out] int[] rect);
 public static int Height(IntPtr h){var a=new int[4];if(!GetClientRect(h,a))throw new Exception();return a[3];}
}
'@
function Check-Bytes {
    foreach($dir in @($va,$vb)){
        foreach($sample in @(@{file="$dir/Parent/Child/hidden.md";body="Ω $dir"},@{file="$dir/Probe.md";body="top $dir"})){
            $expected=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($sample.body)))
            if((Get-FileHash $sample.file).Hash -cne $expected){throw 'source bytes'}
            Event 'exact' @{file=$sample.file;sha256=$expected}
        }
        if([IO.File]::ReadAllText("$dir/Parent/Child/hidden.md") -cne "Ω $dir" -or [IO.File]::ReadAllText("$dir/Probe.md") -cne "top $dir"){throw 'note change'}
    }
    $records=@(Get-ChildItem "$profile/recovery-v1" -File -Recurse)
    if($records.Count){throw 'unexpected recovery or lease record'}
    Event 'intact' @{hiddenA=(Get-FileHash "$va/Parent/Child/hidden.md").Hash;hiddenB=(Get-FileHash "$vb/Parent/Child/hidden.md").Hash;recoveryFiles=$records.Count}
}
function Upgrade-UI($answer){
    $y=[TreeWindow]::Height($app.MainWindowHandle)-28-19
    $pt=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,76,$y)
    Event 'footer' @{clientY=$y;screen=$pt}
    Frame "target-$answer"
    Start-Sleep -Milliseconds 180
    [NativeSmoke]::Click($app.MainWindowHandle,76,$y)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'upgrade question'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    Wait-Until {[B08Text]::Button($dlg,$answer) -ne 0} 'upgrade choice'
    Frame "upgrade-$answer"
    [void][NativeSmoke]::SendMessage([B08Text]::Button($dlg,$answer),0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0} 'upgrade response'
    Start-Sleep -Milliseconds 260
}
Guard
$va=Join-Path $root 'A'
$vb=Join-Path $root 'B'
Fresh-Tree $va
Fresh-Tree $vb
try{
if($Case -eq 'dirty'){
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
$workspace=[ordered]@{version=2;vault=[ordered]@{current=$v;explorer=@()};recent=@();tabs=@('Probe.md','Other.md');active=1;sidebar_width=256.0;sidebar_visible=$true}
[IO.File]::WriteAllText($session,($workspace|ConvertTo-Json -Depth 6))
Start-Tree 'protected'
Copy-All 'second note.'
Check-Lease $slot
$prior=(Get-FileHash $session).Hash
Hold 'ReadWrite'
Key '^w'
Copy-All 'old vault source'
Wait-Until {(Failures) -ge 1} 'denied protected tab closure'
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

if((Get-FileHash $session).Hash -cne $prior){throw 'denied protected session replaced'}
Capture-Lab
}elseif($Case -eq 'upgrade'){
    $src=([ordered]@{vault=$va;recent=@($va);tabs=@();active=0;sidebar_width=256.0;sidebar_visible=$true}|ConvertTo-Json -Depth 4)
    [IO.File]::WriteAllText($session,$src)
    $backup=Join-Path $profile 'session.v1.backup.json'
    Start-Tree 'legacy'
    Wait-Tree 2 0
    Touch-Row 0 3
    Upgrade-UI 'Cancel'
    if((Test-Path $backup) -or [IO.File]::ReadAllText($session) -cne $src){throw 'not cancelled'}
    Upgrade-UI 'Upgrade workspace'
    Wait-Until { (Current).version -eq 2 } 'explicit migration'
    if([IO.File]::ReadAllText($backup) -cne $src){throw 'wrong backup'}
    Close-App
    Paths (Inspect-Tree 'upgraded') $va 'Parent'
    Start-Tree 'restart'
    Wait-Tree 3 1
    Close-App
}elseif($Case -eq 'cost'){
    for($i=0;$i -lt 100;$i++){[IO.File]::WriteAllText("$va/Parent/n$i.md",'prose')}
    for($i=0;$i -lt 900;$i++){[IO.File]::WriteAllText("$va/Parent/Child/n$i.md",'nested')}
    $v2=$env:F4_LC_PACKAGE_HASH
    $v1='140495fe0e38d47f1f73b45aa857fb465407b98a72d2b01c6e31bb5af7030354'
    foreach($variant in @('main','new','new','main')){
        $env:F4_LC_PACKAGE_HASH=if($variant -eq 'new'){$v2}else{$v1}
        $appDir=(mkdir "$root/$variant-$([guid]::NewGuid())").FullName
        $exe=(Copy-Item "$variant/nxmd.exe" $appDir -PassThru).FullName
        $profile=Join-Path $appDir 'data/profile'
        $session=Join-Path $profile 'session.json'
        Start-Tree
        Start-Sleep -Milliseconds 1500
        if($variant -eq 'new'){Wait-Tree 2 0; $want='true'}else{$want=''}
        Sample-Tree 'start'
        for($i=0;$i -lt 12;$i++){
            Touch-Row 0 103 $want
            Start-Sleep -Milliseconds 160
            Touch-Row 0 2 $want
            Start-Sleep -Milliseconds 160
            if($i -in 0,5,11){Sample-Tree "pair-$i"}
        }
        Start-Sleep -Seconds 5
        Sample-Tree 'idle'
        Close-App
        Copy-Item "$appDir/data/logs/*.log" $results
        if($variant -eq 'new'){Paths (Inspect-Tree 'bench') $va ''}
        elseif((Current).vault -cne $va){throw 'main vault'}
    }
}else{
    Start-Tree
    Wait-Tree 2 0
    Paths (Inspect-Tree 'no-state') $va 'absent'
    if($Case -in 'retry','discard'){
        $preHash=(Get-FileHash $session).Hash
        Hold 'ReadWrite'
        Touch-Row 0 3
        Wait-Until {(Failures) -ge 6} 'bounded retries'
        Exit-Prompt 'Keep open' $false
        Touch-Row 1 4
        Start-Sleep -Milliseconds 700
        if((Failures) -ne 6 -or (Get-FileHash $session).Hash -ne $preHash){throw 'renewed budget'}
        if($Case -eq 'retry'){
            Release-Holder
            Exit-Prompt 'Retry' $true
            Paths (Inspect-Tree 'retried') $va 'Parent|Parent\Child'
            Start-Tree 'restart'
            Wait-Tree 4 2
        }else{
            Exit-Prompt 'Close without saving workspace' $true
            Release-Holder
            if((Get-FileHash $session).Hash -ne $preHash){throw 'discard changed file'}
            Start-Tree 'restart'
            Wait-Tree 2 0
        }
        Close-App
    }else{
        if($Case -eq 'switch'){ Hold 'ReadWrite' }
        Touch-Row 0 3
        Start-Sleep -Milliseconds 170
        Touch-Row 1 4
        if($Case -eq 'switch'){
            if((Failures) -lt 1){throw 'no denial'}
            Release-Holder
            Wait-Until {(Current).vault.explorer[0].expanded.Count -eq 2} 'latest complete after transient'
        }
        Paths (Inspect-Tree 'both') $va 'Parent|Parent\Child'
        Frame 'parent-and-child'
        if($Case -eq 'switch'){Stop-Exact}else{Close-App}
        switch($Case){
            'switch' {
                Start-Tree 'restart'
                Wait-Tree 4 2
                Touch-Row 0 2
                Paths (Inspect-Tree 'collapsed-parent') $va 'Parent\Child'
                Frame 'collapsed-parent'
                Close-App
                Start-Tree 'restart'
                Wait-Tree 2 1
                Touch-Row 0 4
                Frame 'children-back'
                Observe-Picker $vb
                Wait-Tree 2 0 2
                $s=Inspect-Tree 'B'
                Paths $s $va 'Parent|Parent\Child'
                Paths $s $vb 'absent'
                Touch-Row 0 3
                Start-Sleep -Milliseconds 160
                Touch-Row 0 2
                Paths (Inspect-Tree 'B-collapsed') $vb ''
                Observe-Picker $va
                Wait-Tree 4 2 3
                Frame 'back-A'
                $s=Inspect-Tree 'ABA'
                if($s.vault.current -cne $va -or ($s.recent -join '|') -cne "$va|$vb"){throw 'wrong A session'}
                Paths $s $va 'Parent|Parent\Child'
                Paths $s $vb ''
                Close-App
                Start-Tree 'restart-A'
                Wait-Tree 4 2
                Observe-Picker $vb
                Wait-Tree 2 0 2
                Close-App
                Start-Tree 'restart-B'
                Wait-Tree 2 0
                $s=Inspect-Tree 'B-restarted'
                if($s.vault.current -cne $vb){throw 'wrong B session'}
                Paths $s $vb ''
                Paths $s $va 'Parent|Parent\Child'
                Close-App
            }
            'roots' {
                $saved=(Current).vault.explorer[0].identity
                Move-Item $va "$root/relocated"
                Fresh-Tree $va
                Start-Tree 'substituted'
                Wait-Tree 2 0
                if((Current).vault.explorer[0].identity -cne $saved){throw 'adopted substitution'}
                Touch-Row 0 3
                $s=Inspect-Tree 'rebound'
                if($s.vault.explorer[0].identity -ceq $saved){throw 'root identity failed'}
                Paths $s $va 'Parent'
                Observe-Picker "$root\relocated"
                Wait-Tree 2 0 2
                Paths (Inspect-Tree 'relocated') "$root\relocated" 'absent'
                Close-App
            }
            'missing' {
                $denied="$va\Parent\Child"
                $sid='*'+[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
                icacls $denied /deny ($sid+':(RD)')
                if($LASTEXITCODE){throw 'deny directory listing'}
                try{
                    try{[void][IO.Directory]::GetFiles($denied);throw 'access still granted'}catch [UnauthorizedAccessException]{Event 'permission' 'read denied'}
                    Start-Tree 'inaccessible'
                    Wait-Tree 3 1 1 1
                    Paths (Inspect-Tree 'unreadable') $va 'Parent|Parent\Child'
                    Close-App
                }finally{icacls $denied /remove:d $sid}
                Start-Tree 'accessible'
                Wait-Tree 4 2
                Close-App
                Move-Item $denied "$root/away"
                Start-Tree 'missing'
                Wait-Tree 2 1
                Paths (Inspect-Tree 'confirmed-missing') $va 'Parent'
                Close-App
                Move-Item "$root/away" $denied
                Start-Tree 'recreated'
                Wait-Tree 3 1
                Close-App
            }
            'pending' {
                $bulk=(mkdir "$va/Z").FullName
                for($i=0;$i -lt 86000;$i++){[IO.File]::WriteAllText("$bulk/n$i.md",'')}
                Start-Tree 'bulk'
                Wait-Until {(Log-Text) -match 'ready=false unreadable=0 rows=3'} 'partial catalog'
                Start-Sleep -Milliseconds 125
                Touch-Row 0 3 'false'
                Start-Sleep -Milliseconds 130
                Touch-Row 0 3 'false'
                Wait-Tree 3 1
                Paths (Inspect-Tree 'user-won') $va 'Parent\Child'
                Touch-Row 0 5
                Observe-Picker $vb
                Wait-Tree 2 0 2
                Observe-Picker $va
                Wait-Until {(Log-Text) -match 'VaultId\(3\).*ready=false'} 'third epoch partial'
                Observe-Picker $vb
                Wait-Tree 2 0 4
                Event 'switch-timing' @{completedBeforeReturn=((Log-Text) -match 'VaultId\(3\).*ready=true')}
                if((Log-Text) -match 'VaultId\(3\).*ready=true'){throw 'Third epoch finished before switch'}
                Start-Sleep -Seconds 3
                $s=Inspect-Tree 'retired'
                Paths $s $vb 'absent'
                Paths $s $va 'Parent|Parent\Child'
                if($s.vault.current -cne $vb -or (Log-Text) -match '(?s)VaultId\(4\).*VaultId\(3\)'){throw 'stale completion'}
                Touch-Row 0 3
                Close-App
            }
            default {throw 'unknown test'}
        }
    }
}
if($Case -ne 'dirty'){Check-Bytes}
Event 'pass' $Case
}catch{
    Event 'failure' ($_ | Out-String)
    Frame 'failed'
    throw
}finally{
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    if($held){$held.Dispose()}
    if($draftHold){$draftHold.Dispose()}
    if(Test-Path $session){Copy-Item $session "$results/final.json"}
    Copy-Item "$appDir/data/logs/*.log" $results -Force -ErrorAction Continue
}

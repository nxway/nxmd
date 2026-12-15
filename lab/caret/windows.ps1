param([string]$Case)
. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
function Restart {
    $script:trace=$null
    if ((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Restart hash mismatch'}
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'unseeded restart'
    [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
}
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
function Switch-Vault([string]$vault,[switch]$cancel){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 Key '^o'
 Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'folder picker'
 $dlg=[NativeSmoke]::Dialog($app.Id)
 [void][NativeSmoke]::SetForegroundWindow($dlg)
 Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
 if($cancel){Key '{ESC}'}
 else{
  Key '^l'
  [Windows.Forms.Clipboard]::SetText($vault);Key '^v';Key '{ENTER}'
  Start-Sleep -Milliseconds 800
  $btn=[NativeSmoke]::GetDlgItem($dlg,1)
  $label=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$label,256)
  if($label.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
  [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
 }
 Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [NativeSmoke]::GetForegroundWindow() -eq $app.MainWindowHandle} 'picker completion'
 if(!$cancel){Wait-Until {(Current).vault.current -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'}
 Event 'vault-dialog' @{path=$vault;cancel=[bool]$cancel;ms=$clock.Elapsed.TotalMilliseconds}
}
$env:NXMD_DIAGNOSTICS='verbose'
$caseClock=[Diagnostics.Stopwatch]::StartNew()
$packages=Get-Content probes.json -Raw|ConvertFrom-Json
$install=$appDir
$alpha='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
$beta="Qe$([char]0x301)α東京Xyz`r`n`r`n**שלום**`r`n`r`n| one | two |`r`n| --- | --- |`r`n| foo | bar |`r`n"
$betaPos=[Text.Encoding]::UTF8.GetByteCount($beta.Substring(0,$beta.IndexOf('X')))
Add-Type @'
using System;
using System.IO;
using System.Threading;
public sealed class Writes : IDisposable {
    private readonly FileSystemWatcher dir;
    public volatile bool Lost;
    public int Count;
    public Writes(string path) {
       dir=new FileSystemWatcher(Path.GetDirectoryName(path));
       dir.NotifyFilter=NotifyFilters.FileName;
       dir.Error+=(s,e)=>Lost=true;
       dir.Renamed+=(s,e)=>{if(String.Equals(e.FullPath,path,StringComparison.OrdinalIgnoreCase))Interlocked.Increment(ref Count);};
       dir.EnableRaisingEvents=true;
    }
    public void Dispose(){ dir.Dispose(); }
}
'@
function Seed([string]$build,[string]$label){
    $script:appDir=(mkdir "$root/bin-$label").FullName
    $script:profile=(New-Item -ItemType Directory -Force "$appDir/data/profile").FullName
    $script:session=Join-Path $profile 'session.json'
    $script:exe=(Copy-Item "$build/nxmd.exe" "$appDir/nxmd.exe" -PassThru).FullName
    $env:F4_LC_PACKAGE_HASH=$packages.$build.exe
    $script:va=(mkdir "$root/a-$label").FullName
    $script:vb=(mkdir "$root/b-$label").FullName
    foreach($vault in $va,$vb){[IO.File]::WriteAllText("$vault/Alpha.md",$alpha)}
    [IO.File]::WriteAllText("$va/Beta.md",$beta)
    $state=[ordered]@{version=2;vault=@{current=$va;explorer=@()};recent=@($va);tabs=@('Alpha.md','Beta.md');active=0;sidebar_width=256.0;sidebar_visible=$true}
    [IO.File]::WriteAllText($session,($state|ConvertTo-Json -Depth 6))
    $initial=(Get-FileHash $session).Hash
    if((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'bad install'}
    if($build -in 'C','V'){
        $want=if($build -eq 'C'){5}else{4}
        $up=Start-Process $exe -ArgumentList '--upgrade-session' -PassThru -WorkingDirectory $root
        if(!$up.WaitForExit(15000) -or $up.ExitCode -ne 0 -or (Current).version -ne $want -or (Get-FileHash "$profile/session.v2.backup.json").Hash -ne $initial){throw 'upgrade'}
    }
    Event 'seed' @{label=$label;build=$build;exe=$env:F4_LC_PACKAGE_HASH;bytes=(Get-Item $session).Length;state=(Current)}
}
function Word([string]$glyph){
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '+{RIGHT}';Key '^c'
    Wait-Until {Test-ClipboardText $glyph} "copy [$glyph]"
    Event 'copied' @{glyph=$glyph;pid=$app.Id}
    Key '{LEFT}'
}
function Set-Offset([int]$step){
    Key '^{HOME}'
    Key "{RIGHT $step}"
}
function At-Offset($path,[int]$pos){
    $r=Current
    $a=@($r.carets|Where-Object {$_.path -ceq $path -and $_.offset -eq $pos})
    return $a.Count -eq 1
}
function Require-Offset($path,$pos){
    Wait-Until {At-Offset $path $pos} "published $path at $pos"
    $s=Current
    $r=$s.carets|Where-Object {$_.path -ceq $path -and $_.offset -eq $pos}
    if($r.sha256 -ne (Get-FileHash -LiteralPath (Join-Path $s.vault.current $path)).Hash -or $s.tabs[$s.active] -cne $path){throw 'fingerprint or active tab differs'}
    Event 'offset' @{pid=$app.Id;pos=$pos;bytes=(Get-Item $session).Length;state=$s}
}
function Visible([int]$n) {
    Wait-Until {([regex]::Matches([string](Log-Text),'workspace caret reveal Visible')).Count -ge $n} "reveal $n"
    Event 'visible' @{pid=$app.Id;count=$n}
}
function Ink([int]$row, [int]$from, [int]$width){
    $point=[NativeSmoke]::ScreenPoint($h,$from,112+30*$row)
    $img=[Drawing.Bitmap]::new($width,15)
    $g=[Drawing.Graphics]::FromImage($img)
    try{
        $g.CopyFromScreen($point[0],$point[1],0,0,$img.Size)
        $n=0
        for($x=0;$x -lt $width;$x+=2){
            for($y=0;$y -lt 15;$y++){
                $v=$img.GetPixel($x,$y)
                if($v.R -gt 100 -and $v.G -gt 110 -and $v.B -gt 90){$n++}
            }
        }
        return $n
    }finally{$g.Dispose();$img.Dispose()}
}
function Painted-Vault($epoch,$rows){
    $h=$app.MainWindowHandle
    $pattern="Explorer catalog epoch=VaultId\($epoch\) revision=\d+ ready=true unreadable=0 rows=$rows expanded=0\b"
    Wait-Until {(Log-Text) -match $pattern} 'verify new catalog lifetime before mouse input'
    Wait-Until { (Ink 0 56 50) -ge 9 -and (Ink ($rows-1) 56 50) -ge 9 -and (Ink $rows 56 50) -lt 5 } 'verify distinct painted rows before first click'
    Frame "epoch-$epoch"
    Event 'painted' @{epoch=$epoch;rows=$rows}
}
function Open-Tab([int]$i){
    $file=@('Alpha.md','Beta.md')[$i]
    Click-Row $i $file
}
function Finish {
    $id=$app.Id
    Close-App
    Copy-Item "$appDir/data/logs/*-$id.log" $results
    Copy-Item $session "$results/$id.json"
}
function Validate-Notes([string]$first=$alpha){
    $enc=[Text.UTF8Encoding]::new($false)
    foreach($pair in @(@("$va/Alpha.md",$first),@("$va/Beta.md",$beta),@("$vb/Alpha.md",$alpha))){
        $sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($enc.GetBytes($pair[1])))
        if((Get-FileHash $pair[0]).Hash -cne $sha){throw "Changed bytes $($pair[0])"}
        Event 'exact' @{file=$pair[0];hash=$sha}
    }
    if(@(Get-ChildItem "$profile/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue).Count){throw 'unexpected recovery draft'}
}
function Launch {
    Restart
    Wait-Until {(Log-Text) -match 'Explorer catalog .*ready=true'} 'catalog readiness'
    Start-Sleep -Milliseconds 250
    Event 'restart' @{pid=$app.Id;session=(Current)}
}
Guard
try {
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
$orig=(Get-FileHash $session).Hash
$up=Start-Process $exe -ArgumentList '--upgrade-session' -PassThru -WorkingDirectory $root
if(!$up.WaitForExit(15000) -or $up.ExitCode -ne 0 -or (Current).version -ne 5 -or (Get-FileHash "$profile/session.v2.backup.json").Hash -ne $orig){throw 'upgrade'}
Launch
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
}
 if($Case -eq 'move'){
    Add-Type -Path "$PSScriptRoot/../move/Watch.cs"
    function Record-Move($phase){
        $record=[MoveWatch]::Info($live)
        Event $phase @{held=$record;tree=[MoveWatch]::Tree($va);requested=[MoveWatch]::Raw("$va\Moved.md");state=(Current)}
        if($record.Sha -ne 'd83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636' -or $record.Error){throw 'held source'}
        return $record
    }
    Seed C move
    $live=[MoveWatch]::Open("$va/Beta.md")
    try{
    $original=Record-Move 'seeded-file'
    Launch
    Open-Tab 1
    Set-Offset 5;Require-Offset 'Beta.md' $betaPos
    $before=Get-FileHash "$va/Beta.md"
    [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
    Start-Sleep -Milliseconds 200
    [NativeSmoke]::Click($app.MainWindowHandle,120,202)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'move dialog'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'move ready'
    Start-Sleep -Milliseconds 300
    Key '%n'; Key '^a'
    Key "$va\Moved.md"
    Start-Sleep -Milliseconds 150
    Key '^a'
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^c'
    Wait-Until {Test-ClipboardText "$va\Moved.md"} 'exact typed Move path'
    if(Test-Path "$va/Moved.md"){throw 'preexisting destination'}
    Event 'pre-move' @{destination="$va\Moved.md";source=$before.Hash;entries=@(Get-ChildItem -LiteralPath $va -Force -Name)}
    $null=Record-Move 'before-confirmation'
    Frame 'move'
    $btn=[NativeSmoke]::GetDlgItem($dlg,1)
    if([B08Text]::Caption($btn).Replace('&','') -cne 'Save'){throw 'wrong move dialog'}
    [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and ((Log-Text) -match 'dialog operation failed' -or (Test-Path "$va/Moved.md"))} 'move result'
    Event 'after-move' @{entries=@(Get-ChildItem -LiteralPath $va -Force -Name);failed=((Log-Text) -match 'dialog operation failed')}
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and (Test-Path "$va/Moved.md")} 'move complete'
    Require-Offset 'Moved.md' $betaPos
    if((Test-Path "$va/Beta.md") -or (At-Offset 'Beta.md' $betaPos)){throw 'old path retained'}
    Finish; Launch; Visible 1;Word 'X';Finish
    if((Get-FileHash "$va/Moved.md").Hash -ne $before.Hash){throw 'moved bytes'}
    $named=Record-Move 'confirmed'
    if($named.Id -cne $original.Id -or $named.Volume -cne $original.Volume -or $named.Final -cne "\\?\$va\Moved.md"){throw 'final handle differs'}
    }finally{
        try{$null=Record-Move 'after-finally'}finally{$live.Dispose()}
    }
    Event 'moved' $before.Hash
 }
 if($Case -eq 'pair'){
   foreach($label in 'base','move','next','orig'){
    $build=if($label -in 'base','orig'){'M'}else{'C'}
    $file=if($label -in 'base','move'){'Moved.md'}else{'Moved2.md'}
    Seed $build $label;Launch
    Open-Tab 1
    Set-Offset 5;if($build -eq 'C'){Require-Offset 'Beta.md' $betaPos
    }else{Start-Sleep -Milliseconds 800}
    $before=Get-FileHash "$va/Beta.md"
    [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
    Start-Sleep -Milliseconds 200
    [NativeSmoke]::Click($app.MainWindowHandle,120,202)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'move dialog'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'move ready'
    Start-Sleep -Milliseconds 300
    Key '%n'; Key '^a'
    Key "$va\$file"
    Start-Sleep -Milliseconds 150
    Key '^a'
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^c'
    Wait-Until {Test-ClipboardText "$va\$file"} 'exact typed Move path'
    if(Test-Path "$va/$file"){throw 'preexisting destination'}
    Event 'pre-move' @{destination="$va\$file";source=$before.Hash;entries=@(Get-ChildItem -LiteralPath $va -Force -Name)}
    Frame "pre-$label"
    $btn=[NativeSmoke]::GetDlgItem($dlg,1)
    if([B08Text]::Caption($btn).Replace('&','') -cne 'Save'){throw 'wrong move dialog'}
    [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and ((Log-Text) -match 'dialog operation failed' -or (Test-Path "$va/$file"))} 'move result'
    Event 'after-move' @{entries=@(Get-ChildItem -LiteralPath $va -Force -Name);failed=((Log-Text) -match 'dialog operation failed')}
    $moved=Test-Path "$va/$file"
    $observed=if($moved){$file}else{'Beta.md'}
    $rel=Join-Path $va $observed
    if((Get-FileHash $rel).Hash -ne $before.Hash -or (Test-Path "$va/Beta.md") -eq $moved){throw 'source integrity'}
    if(!$moved -and (Log-Text) -notmatch 'Cannot move note without replacing destination'){throw 'wrong refusal'}
    if($moved){Wait-Until {(Current).tabs[1] -ceq $file} 'move published'}
    if($build -eq 'C'){Require-Offset $observed $betaPos}
    Event 'pair' @{build=$build;name=$file;length="$va\$file".Length;success=$moved;sha=$before.Hash;session=(Current)}
    Finish
    if($build -eq 'C'){Launch;Visible 1;Word 'X';Finish}
   }
 }
 if($Case -eq 'positions'){
    Seed C positions
    Launch
    Set-Offset 4; Require-Offset 'Alpha.md' 4
    Open-Tab 1
    Set-Offset 5; Require-Offset 'Beta.md' $betaPos
    Open-Tab 0; Finish
    Validate-Notes
    Launch; Visible 1
    if(([regex]::Matches([string](Log-Text),'workspace caret placed')).Count -ne 1){throw 'eager secondary'}
    Frame 'restored';Word 'e'
    Open-Tab 1; Visible 2
    Frame 'unicode';Word 'X'
    Open-Tab 0
    Switch-Vault $vb
    Painted-Vault 2 1
    Open-Tab 0; Word 'a'
    Set-Offset 9;Require-Offset 'Alpha.md' 9
    Switch-Vault $va
    Painted-Vault 3 2
    Open-Tab 0;Visible 3
    Word 'e'
    $s=Current
    if(@($s.carets|Where-Object path -eq 'Alpha.md'|Group-Object vault).Count -ne 2){throw 'same name ownership'}
    Finish; Validate-Notes
    Launch;Visible 1;Word 'e'
    Set-Offset 8
    [Windows.Forms.Clipboard]::SetText('!');Key '^v';Key '^s'
    $edited=$alpha.Insert(8,'!')
    Wait-Until {(Read-SmokeSnapshot "$va/Alpha.md") -ceq $edited} 'clean edit'
    # B owns 9, so move to a distinct byte in A first.
    Set-Offset 12; Require-Offset 'Alpha.md' 12
    Finish;Validate-Notes $edited
    Launch;Visible 1; Word 'l'; Finish
    [IO.File]::Move("$va/Alpha.md","$va/stashed.txt")
    [IO.File]::WriteAllText("$va/Alpha.md",$edited)
    Launch;Word 'a'
    if((Log-Text) -match 'workspace caret placed'){throw 'file replacement inherited'}
    Set-Offset 6;Require-Offset 'Alpha.md' 6;Finish
    $modified='Z'+$edited.Substring(1)
    [IO.File]::WriteAllText("$va/Alpha.md",$modified)
    Launch; Word 'Z'
    if((Log-Text) -match 'workspace caret placed'){throw 'same-size external change inherited'}
    Finish;Validate-Notes $modified
    [IO.File]::Move("$va/Alpha.md","$va/absent.txt")
    Launch; Finish
    if(Test-Path "$va/Alpha.md"){throw 'missing file created'}
    if([IO.File]::ReadAllText("$va/absent.txt") -cne $modified){throw 'removed note mutated'}
 }

 if($Case -eq 'denial'){
    Seed C denial
    Launch; Set-Offset 4; Require-Offset 'Alpha.md' 4
    Hold ([IO.FileShare]::ReadWrite)
    Set-Offset 6; Wait-Until {(Failures) -ge 1} 'transient failure'
    Set-Offset 8;Start-Sleep -Milliseconds 200
    Release-Holder
    Require-Offset 'Alpha.md' 8
    Finish; Validate-Notes
    $last=8
    foreach($action in 'Retry','Close without saving workspace'){
        Launch; Visible 1;Word ([string]$alpha[$last])
        $before=(Get-FileHash $session).Hash
        Hold ([IO.FileShare]::ReadWrite)
        Set-Offset 14
        Wait-Until {(Failures) -ge 6} 'bounded episode'
        Exit-Prompt 'Keep open' $false
        $pos=$last+2
        Set-Offset $pos;Start-Sleep -Milliseconds 1200
        if((Failures) -ne 6 -or (Get-FileHash $session).Hash -cne $before){throw 'renewed budget or changed evidence'}
        $id=$app.Id
        if($action -eq 'Retry'){
            Release-Holder
            Exit-Prompt $action $true
            $last=$pos
        }else{
            Exit-Prompt $action $true
            Release-Holder
            if((Get-FileHash $session).Hash -cne $before){throw 'discard changed session'}
        }
        if(!(At-Offset 'Alpha.md' $last)){throw 'wrong final offset'}
        Copy-Item "$appDir/data/logs/*-$id.log" $results
        Event 'closed' @{action=$action;final=(Current)}
        Validate-Notes
    }
    Launch;Visible 1;Word ([string]$alpha[$last]);Finish
 }
 if($Case -in 'reading','scenes'){. "$PSScriptRoot/reading.ps1"}
 if($Case -eq 'cost'){
    foreach($label in '1-V','2-C','3-C','4-V'){
        $build=$label.Split('-')[1]
        Seed $build $label
        Launch
        Set-Offset 4; Open-Tab 1; Set-Offset 5; Open-Tab 0;Finish
        if($build -in @('V','C') -and (!(At-Offset 'Alpha.md' 4) -or !(At-Offset 'Beta.md' $betaPos))){throw 'prerequisite publication'}
        $bytes=(Get-Item $session).Length
        $cost=[Diagnostics.Stopwatch]::StartNew()
        Restart
        $hwnd=$cost.Elapsed.TotalMilliseconds
        Wait-Until {(Log-Text) -match 'Explorer catalog .*ready=true'} 'catalog readiness'
        $ready=$cost.Elapsed.TotalMilliseconds
        if($build -in @('V','C')){Visible 1}
        $caret=$cost.Elapsed.TotalMilliseconds
        if($build -in @('V','C')){Word 'e'}else{Word 'a'}
        $usable=$cost.Elapsed.TotalMilliseconds
        $cost.Restart()
        Open-Tab 1
        $activated=$cost.Elapsed.TotalMilliseconds
        if($build -in @('V','C')){Visible 2}
        $second=$cost.Elapsed.TotalMilliseconds
        if($build -in @('V','C')){Word 'X'}else{Word 'Q'}
        $copy=$cost.Elapsed.TotalMilliseconds
        Open-Tab 0
        Start-Sleep -Milliseconds 900
        $meter=[Writes]::new([IO.Path]::GetFullPath($session))
        try {
            $cost.Restart()
            Key '^{HOME}'
            for($i=0;$i -lt 20;$i++){Key '{RIGHT}';Start-Sleep -Milliseconds 45}
            $burst=$cost.Elapsed.TotalMilliseconds
            if($build -in @('V','C')){Require-Offset 'Alpha.md' 20}
            $publish=$cost.Elapsed.TotalMilliseconds
            Start-Sleep -Milliseconds 750
            $count=$meter.Count
            $app.Refresh()
            Event 'measurement' @{role=$label;pid=$app.Id;bytes=$bytes;window_ms=$hwnd;catalog_ms=$ready;ready_ms=$caret;startup_copy_ms=$usable;tab_published_ms=$activated;tab_ready_ms=$second;tab_copy_ms=$copy;burst_ms=$burst;end_to_publication_observed_ms=if($build -in @('V','C')){$publish-$burst}else{$null};writes=$count;lost=$meter.Lost;handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;state=(Current)}
            if($meter.Lost -or ($build -in @('V','C') -and $count -ne 1) -or ($build -eq 'M' -and $count)){throw 'coalescing failed'}
        }finally{$meter.Dispose()}
        Word 'u'
        Finish;Validate-Notes
    }
 }
 Event 'pass' $Case
} catch {
    Event 'failure' ($_|Out-String)
    Frame 'failed'
    if($session -and (Test-Path $session)){Copy-Item $session "$results/interrupted.json"}
    throw
} finally {
    if($draftHold){$draftHold.Dispose()}
    if($held){$held.Dispose()}
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    if(Test-Path "$appDir/data/logs"){Copy-Item "$appDir/data/logs/*" $results -Force}
}

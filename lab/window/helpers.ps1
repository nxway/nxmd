. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
function Restart {
    if ((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Restart hash mismatch'}
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'unseeded restart'
    [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
}
function Observe-Picker([string]$path) {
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
function Exit-Prompt([string]$answer,[bool]$exits,[int]$move=-1) {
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
    if($move -gt 0){
        # A restore decision is valid for one complete generation only.
        $set=Measure-Move $move
        Event 'moved-during-decision' $set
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
    if($records.Count -and $Case -notin 'mixed','cost'){throw 'unexpected recovery or lease record'}
    if(@($records|Where-Object {$_.Name -ne 'lease' -or $_.Length -ne 0}).Count){throw 'unexpected remaining recovery evidence'}
    Event 'intact' @{hiddenA=(Get-FileHash "$va/Parent/Child/hidden.md").Hash;hiddenB=(Get-FileHash "$vb/Parent/Child/hidden.md").Hash;recoveryFiles=$records.Count}
}
function Upgrade-UI($answer){
    $y=[TreeWindow]::Height($app.MainWindowHandle)-28-19
    $pt=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,76,$y)
    Event 'footer' @{clientY=$y;screen=$pt}
    Frame "target-$answer-$($app.Id)"
    Start-Sleep -Milliseconds 180
    [NativeSmoke]::Click($app.MainWindowHandle,76,$y)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'upgrade question'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    Wait-Until {[B08Text]::Button($dlg,$answer) -ne 0} 'upgrade choice'
    Frame "upgrade-$answer-$($app.Id)"
    [void][NativeSmoke]::SendMessage([B08Text]::Button($dlg,$answer),0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0} 'upgrade response'
    Start-Sleep -Milliseconds 260
}

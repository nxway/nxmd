# Included inside a disposable copy of the historical native smoke entry point.
# The gesture implementation, expected widths, committed bytes and Undo checks are untouched.
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class WidgetCapture {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hwnd,int x,int y,int w,int h,bool paint);
    [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr hProcess, uint flags);
    [DllImport("user32.dll")] static extern bool EnumWindows(Enum cb, IntPtr context);
    delegate bool Enum(IntPtr h, IntPtr ctx);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    public static int WindowCount(int pid) {
        int n=0;
        EnumWindows((h,c)=>{uint p; GetWindowThreadProcessId(h,out p); if(p==pid && IsWindowVisible(h)) n++; return true;},IntPtr.Zero);
        return n;
    }
    public static int[] Pixels(Bitmap b) {
        int magenta=0,cyan=0;
        for(int x=280;x<b.Width;x+=3) for(int y=80;y<Math.Min(700,b.Height);y+=3) {
            var p=b.GetPixel(x,y);
            if(p.R>=244 && p.G<=11 && p.B>=244) magenta++;
            if(p.R<=11 && p.G>=244 && p.B>=244) cyan++;
        }
        return new[]{magenta,cyan};
    }
}
'@
function Await-Widget([scriptblock]$test,[string]$why) {
    $time=[Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-Alive
        if (& $test) {return}
        Start-Sleep -Milliseconds 35
    } while ($time.Elapsed.TotalMilliseconds -lt 15000)
    throw "Widget 15 s watchdog: $why"
}
function Get-Colors {
    $frame=Capture-Images ''
    try {return [WidgetCapture]::Pixels($frame)} finally {$frame.Dispose()}
}
function Test-WidgetClip([string]$text) {
    try {return [Windows.Forms.Clipboard]::GetText() -ceq $text}
    catch [Runtime.InteropServices.ExternalException] {
        if ($_.Exception.GetBaseException().HResult -ne -2147221040) {throw}
        return $false
    }
}
function Send-WidgetKeys([string]$keys) {[Windows.Forms.SendKeys]::SendWait($keys)}
function Copy-WidgetText([string]$text) {
    [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    Send-WidgetKeys '^a'
    Send-WidgetKeys '^c'
    Await-Widget {Test-WidgetClip $text} 'exact complete clipboard text'
}
function Widget-Action([int]$index,[string]$op,[double]$ms) {
    @{index=$index;op=$op;ms=$ms} | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'actions.jsonl')
    if ($ms -gt 15000) {throw "15 s $op watchdog at action $index"}
}
function Widget-Point([int]$index,[int]$seconds) {
    $s=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    $drafts=@(Get-ChildItem (Join-Path $config 'recovery-v1') -Filter draft.json -Recurse).Count
    $win=[WidgetCapture]::WindowCount($process.Id)
    if ($s.vault -ine [NativeSmoke]::LongPath($gestureVault.FullName) -or $s.tabs.Count -ne 1 -or $s.tabs[0] -cne '02 Neutral.md' -or $s.active -ne 0 -or $drafts -ne 0 -or $win -ne 1) {throw "Retained identity/draft/window mismatch at $index"}
    if ((Read-SmokeSnapshot $gestureFile -Hash) -cne $originalHash -or (Read-SmokeSnapshot $neutral -Hash) -cne $neutralHash) {throw 'Matched-state UTF-8 bytes changed'}
    $process.Refresh()
    $p=@{index=$index;idle_s=$seconds;private=$process.PrivateMemorySize64;working=$process.WorkingSet64;threads=$process.Threads.Count;handles=$process.HandleCount;gdi=[WidgetCapture]::GetGuiResources($process.Handle,0);user=[WidgetCapture]::GetGuiResources($process.Handle,1);drafts=$drafts;windows=$win;pid=$process.Id;tick=[Environment]::TickCount64}
    if ($p.gdi -eq 0 -or $p.user -eq 0) {throw 'Missing native resource counter'}
    $p | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'checkpoints.jsonl')
}
$widgetCreatedHashes=@{}
$gestureRoot=New-Item -ItemType Directory -Force (Join-Path $root 'gesture-vault')
$neutral=Join-Path $gestureRoot.FullName '02 Neutral.md'
$neutralText='neutral widget control'
[IO.File]::WriteAllText($neutral,$neutralText)
$neutralHash=(Get-FileHash $neutral).Hash
if (![WidgetCapture]::MoveWindow($mainWindow,0,0,1100,760,$true)) {throw 'Failed to set original gesture viewport'}
[void][NativeSmoke]::SetForegroundWindow($mainWindow)
Wait-SmokeForeground $mainWindow
. "$PSScriptRoot/../windows-gesture-smoke.ps1"
Send-WidgetKeys '^z'
Check-GestureBytes $gestureSource 'Undo final marker after late decode'
$originalHash=(Get-FileHash $gestureFile).Hash
Copy-WidgetText $gestureSource
$asset=Join-Path $gestureVault.FullName 'asset.png'
$late=Join-Path $gestureVault.FullName 'late.png'
$imageHashes=@($widgetCreatedHashes['asset.png'],$widgetCreatedHashes['late.png'])
if ($widgetCreatedHashes.Count -ne 2 -or (Get-FileHash $asset).Hash -cne $imageHashes[0] -or (Get-FileHash $late).Hash -cne $imageHashes[1]) {throw 'Image attachment bytes changed during the original gestures'}
Open-EditorFixture 1 '02 Neutral.md'
Open-EditorFixture 0 '01 Gestures.md'
Send-WidgetKeys '^w'
Await-Widget {(Active-ImagePath) -ceq '02 Neutral.md'} 'initial neutral tab'
for ($i=-2;$i -lt 20;$i++) {
    Await-Widget { $rgb=Get-Colors; $rgb[0] -eq 0 -and $rgb[1] -eq 0 } 'neutral cleared image pixels'
    $watch=[Diagnostics.Stopwatch]::StartNew()
    [NativeSmoke]::Click($mainWindow,100,119)
    Await-Widget { (Active-ImagePath) -ceq '01 Gestures.md' } 'clicked the expected catalog row'
    $persisted=$watch.Elapsed.TotalMilliseconds
    Await-Widget { $rgb=Get-Colors; $rgb[0] -gt 200 -and $rgb[1] -gt 200 } 'magenta and cyan decoded ink in the same frame'
    $presented=$watch.Elapsed.TotalMilliseconds
    Widget-Action $i 'click-to-session' $persisted
    Widget-Action $i 'click-to-both-images' $presented
    if ($i -in -1,19) {$frame=Capture-Images "warm-open-$i.png";$frame.Dispose()}
    $watch.Restart(); Copy-WidgetText $gestureSource
    Widget-Action $i 'widget-source-copy' $watch.Elapsed.TotalMilliseconds
    Send-WidgetKeys '^w'
    Await-Widget { (Active-ImagePath) -ceq '02 Neutral.md' } 'closed image note'
    if ($i -in -1,9,19) {
        Start-Sleep -Seconds 5; Widget-Point $i 5
    }
}
Start-Sleep -Seconds 25; Widget-Point 19 30
Start-Sleep -Seconds 90; Widget-Point 19 120
if ((Get-FileHash $asset).Hash -cne $imageHashes[0] -or (Get-FileHash $late).Hash -cne $imageHashes[1]) {throw 'Image attachment bytes changed'}
Copy-WidgetText $neutralText
if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000) -or $process.ExitCode -ne 0) {throw 'Clean window exit failed'}
@{commit=$env:F4_LC_PACKAGE_SHA;exe=(Get-FileHash $exe).Hash.ToLowerInvariant();fixture_sha=$originalHash.ToLowerInvariant();pid=$process.Id;exit_code=$process.ExitCode;neutral_sha=$neutralHash;png_hashes=$imageHashes;geometry=$g;machine=$env:COMPUTERNAME} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $resultDir 'widget.json')

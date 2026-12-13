# Reference only. One first action in a disposable profile.
param([ValidateSet("portable","rgb","ime","wire","import","denied")][string]$Mode,
      [int]$ProcessId,[string]$DataDir,[string]$TestVault)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class WV {
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w,int how);
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w,int x,int y,int width,int height,bool repaint);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out RECT r);
 [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
 [DllImport("user32.dll",EntryPoint="GetClassLongPtrW")] public static extern IntPtr GetIcon(IntPtr w,int i);
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref PT p);
 [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,int data,UIntPtr extra);
 [DllImport("user32.dll")] public static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr extra);
 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr h, uint kind);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 public struct PT {public int x,y;}
 public struct RECT { public int l,t,r,b; }
}
'@
[void][WV]::SetThreadDpiAwarenessContext([IntPtr](-4))
$out=(New-Item -ItemType Directory -Force snapshots).FullName

$out=(New-Item -ItemType Directory -Force (Join-Path $out $Mode)).FullName
$display=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$width=[Math]::Min(1100, $display.Width-10)
$height=[Math]::Min(854, $display.Height-10)
[Windows.Forms.Cursor]::Position=[Drawing.Point]::new($display.Right-2,$display.Bottom-2)
function Frame($suffix) {
  Start-Sleep -Milliseconds 480
  if ([WV]::GetForegroundWindow() -ne $hwnd) {throw "Foreground changed at $suffix"}
  $r=New-Object 'WV+RECT'
  if (![WV]::GetWindowRect($hwnd,[ref]$r)) {throw 'No window bounds'}
  $img=[Drawing.Bitmap]::new($r.r-$r.l,$r.b-$r.t)
  $g=[Drawing.Graphics]::FromImage($img)
  try {
    $g.CopyFromScreen($r.l,$r.t,0,0,$img.Size)
    $img.Save((Join-Path $out "$label-$suffix.png"), [Drawing.Imaging.ImageFormat]::Png)
    $proc.Refresh()
    $row=[ordered]@{
      archive=$archive; preset=$label; frame=$suffix; timestamp=[DateTime]::UtcNow.ToString('o')
      dpi=[WV]::GetDpiForWindow($hwnd); width=$img.Width; height=$img.Height; pid=$proc.Id
      hwnd=$hwnd.ToInt64(); icon=([WV]::GetIcon($hwnd,-14)).ToInt64(); title=$proc.MainWindowTitle
      private=$proc.PrivateMemorySize64; ws=$proc.WorkingSet64; peak_ws=$proc.PeakWorkingSet64
      cpu_ms=$proc.TotalProcessorTime.TotalMilliseconds; handles=$proc.HandleCount; threads=$proc.Threads.Count
      user=[WV]::GetGuiResources($proc.Handle,1); gdi=[WV]::GetGuiResources($proc.Handle,0); executable_sha256=$hash
    }
    $row|ConvertTo-Json -Compress|Tee-Object -FilePath "$out/observations.jsonl" -Append
  } finally {$g.Dispose();$img.Dispose()}
}
function Keys([string]$s) {
  if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Lost foreground'}
  [Windows.Forms.SendKeys]::SendWait($s)
  Start-Sleep -Milliseconds 130
}
$events="$out/events.txt"
function Record($t){$t|Tee-Object -FilePath $events -Append|Write-Host}
function Gear-Shortcut {
    if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Shortcut lost focus'}
    [WV]::keybd_event(17,0,0,[UIntPtr]::Zero); [WV]::keybd_event(188,0,0,[UIntPtr]::Zero);[WV]::keybd_event(188,0,2,[UIntPtr]::Zero);[WV]::keybd_event(17,0,2,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 165
}
function Click-At([int]$x,[int]$y) {
    if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Pointer lost focus'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x,$y)
    Start-Sleep -Milliseconds 68
    if($script:checkClick){Confirm-Seed 'beforeAction'}
    [WV]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 38
    [WV]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 110
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($display.Right-2,$display.Bottom-2)
}
function Pick($x,$y){ Click-At ($left+$dp*$x) ($top+$dp*$y) }
function Canvas {
    $bmp=[Drawing.Bitmap]::new(1,1)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try{
       $g.CopyFromScreen([int]($org.x+$cw-32*$dp),[int]($org.y+$ch-64*$dp),0,0,$bmp.Size)
       return $bmp.GetPixel(0,0).Name.Substring(2).ToUpper()
    } finally {$g.Dispose();$bmp.Dispose()}
}
function Paper([string]$color) {
    $actual=Canvas
    Record "expected $color observed $actual"
    if($color -cne $actual){throw "Unexpected canvas $actual expected $color"}
}
function Selected {
    [Windows.Forms.Clipboard]::SetText('s52-sentinel')
    Keys '^c'
    $s=[Windows.Forms.Clipboard]::GetText()
    if (!$s -or $s -ceq 's52-sentinel'){throw 'No clipboard publication'}
    return $s
}
function Snapshot-Settings($name){
    if (!(Test-Path $prefs)) {throw 'No settings file'}
    Copy-Item $prefs "$out/$name.json"
    $state=Get-Content $prefs -Raw|ConvertFrom-Json
    if ($state.version -ne 1 -or @($state.custom.psobject.Properties).Count -ne 61) {throw 'Schema'}
    Record "disk $name $($state.theme) canvas=$($state.custom.canvas)"
    return $state
}
function Verify-Settings($expected,$name){
    $s=Snapshot-Settings $name
    if ($s.theme -cne $expected){throw "Expected $expected, got $($s.theme)"}
}
if ($Mode -eq 'portable') {
    $proc=Get-Process -Id $ProcessId
    $hwnd=$proc.MainWindowHandle
    $hash=(Get-FileHash $proc.MainModule.FileName).Hash
    if($hash -ne $pin){throw 'PID image mismatch'}
    $prefs=Join-Path $DataDir 'settings.json'
    $vault=$TestVault
    [void][WV]::ShowWindow($hwnd,9)
    [void][WV]::SetForegroundWindow($hwnd)
    [void][WV]::MoveWindow($hwnd,3,3,$width,$height,$true)
    Start-Sleep -Milliseconds 1400
    $r=New-Object 'WV+RECT'
    $pt=New-Object 'WV+PT'
    if (![WV]::GetClientRect($hwnd,[ref]$r) -or ![WV]::ClientToScreen($hwnd,[ref]$pt)) {throw 'Client coordinates'}
    $script:dp=[WV]::GetDpiForWindow($hwnd)/96
    $script:org=$pt
    $script:cw=$r.r
    $script:ch=$r.b
    $script:left=[int]($pt.x+($cw-840*$dp)/2)
    $script:top=[int]($pt.y+($ch-580*$dp)/2)
    Record "launch $($proc.Id) override=$override client=$cw x $ch dpi=$dp org=$($pt.x),$($pt.y) panel=$left,$top"
    if ($cw/$dp -lt 864 -or $ch/$dp -lt 604) {throw 'Client too small for desktop control'}

    if(Test-Path $prefs){throw 'Unexpected file'}
    Gear-Shortcut
    Pick 738 138
    Keys '^s'
    $s=Snapshot-Settings 'initial'
    if($s.theme -cne 'custom' -or $s.custom.canvas -cne '#171717'){throw 'Custom save'}
    $initial=(Get-FileHash $prefs).Hash
    Gear-Shortcut
    Pick 735 137
    $file=Join-Path $vault 'explicit.json'
    $theme=Get-Content "$PSScriptRoot/ia-graphite.json" -Raw|ConvertFrom-Json
    $theme.colors.canvas='#243728'
    $theme.colors.selection_rgba='#9370EC6A'
    $new=Join-Path $vault 'incoming.json'
    $theme|ConvertTo-Json -Depth 6|Set-Content $new -Encoding utf8NoBOM
    Copy-Item $new "$out/import.json"
    $inputHash=(Get-FileHash $new).Hash
    $saving=$Route -eq 'export'
    $leaf=if($saving){'explicit.json'}else{'incoming.json'}
    if(Test-Path $file){throw 'Unexpected export destination'}
    $script:checkClick=$true
    if($saving){Pick 698 201}else{Pick 596 201}
    $script:checkClick=$false
    Exercise-Modal $proc.Id $hwnd $vault $leaf $saving $Decision
    if((Get-FileHash $prefs).Hash -ne $initial){throw 'Premature write'}
    if($saving -and $Decision -eq 'confirm'){
        Copy-Item $file "$out/export.json"
        $exported=Get-Content $file -Raw|ConvertFrom-Json
        if ($exported.version -ne 1 -or $exported.base -cne $s.base -or @($exported.colors.psobject.Properties).Count -ne 61) {throw 'theme export'}
        foreach($k in $s.custom.psobject.Properties.Name){if($s.custom.$k -cne $exported.colors.$k){throw "export mismatch $k"}}
    } elseif(Test-Path $file){throw 'Unexpected export'}
    if(!$saving -and $Decision -eq 'confirm'){
        Mark-Zone 'beforeCommit'
        Keys '^s'
        $status=Snapshot-Settings 'imported'
        foreach($k in $s.custom.psobject.Properties.Name){if($status.custom.$k -cne $theme.colors.$k){throw "import mismatch $k"}}
        Frame 'applied'
        Paper '243728'
    } else {
        Mark-Zone 'beforeDismiss'
        Keys '{ESC}'
        Frame 'dismissed'
        Paper '171717'
        if((Get-FileHash $prefs).Hash -ne $initial){throw 'Changed settings on dismissal'}
    }
    if((Get-FileHash $new).Hash -ne $inputHash){throw 'Import touched file'}
    Receipt 'verified' @{palette=61;destination=(Test-Path $file);input=$inputHash;settings=(Get-FileHash $prefs).Hash}
}

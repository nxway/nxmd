param([string]$Override='', [switch]$SavedDark)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/windows-snapshot.ps1"
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Aux {
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int m,IntPtr wp,IntPtr lp);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hwnd,System.Text.StringBuilder result,int n);
}
'@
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
function Launch-App([string]$override) {
    if ((Get-FileHash $exe).Hash -ne $hash) {throw 'Executable changed'}
    $params=@{FilePath=$exe;WorkingDirectory=$scratch;PassThru=$true}
    if ($override) {$params.ArgumentList="--theme=$override"}
    $script:proc=Start-Process @params
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do {
      Start-Sleep -Milliseconds 80
      $proc.Refresh()
      if ($proc.HasExited -or $watch.Elapsed.TotalSeconds -gt 20) {throw 'Launch failed'}
      $script:hwnd=$proc.MainWindowHandle
    } until ($hwnd -ne 0 -and $proc.MainWindowTitle -eq 'nxmd')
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
}
function Finish-App {
    if (!$proc.HasExited){[void]$proc.CloseMainWindow(); if(!$proc.WaitForExit(10000)){throw 'Closing timed out'}}
    if ($proc.ExitCode -ne 0){throw "exit $($proc.ExitCode)"}
    $session=Get-Content "$config/session.json" -Raw |ConvertFrom-Json
    $after=(Get-FileHash $note).Hash
    Record "before=$before after=$after active=$($session.tabs[$session.active])"
    if ($session.tabs[$session.active] -cne 'Ridge survey.md' -or $after -ne $before) {throw 'Final source or session mismatch'}
}
function Gear-Shortcut {
    if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Shortcut lost focus'}
    [WV]::keybd_event(17,0,0,[UIntPtr]::Zero); [WV]::keybd_event(188,0,0,[UIntPtr]::Zero);[WV]::keybd_event(188,0,2,[UIntPtr]::Zero);[WV]::keybd_event(17,0,2,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 165
}
function Click-At([int]$x,[int]$y) {
    if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Pointer lost focus'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x,$y)
    Start-Sleep -Milliseconds 68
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

$initial=if($Override -eq 'dark'){'202020'}else{'171717'}
if ($SavedDark -and !$Override) { $initial='202020' }
$label="close-$initial"
if ($SavedDark) { $label="saved-$initial" }
$out=(New-Item -ItemType Directory -Force "snapshots/$label").FullName
$events="$out/events.txt"
$archive='candidate'
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$install=(New-Item -ItemType Directory "$scratch/app").FullName
$vault=(New-Item -ItemType Directory "$scratch/vault").FullName
$config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
$prefs="$install/data/settings.json"
$exe="$install/nxmd.exe"
Copy-Item 'candidate/nxmd.exe' $exe
$hash=(Get-FileHash $exe).Hash
if($hash -ne (Get-Content 'candidate/package.json' -Raw |ConvertFrom-Json).executable_sha256){throw 'Wrong executable'}
$note="$vault/Ridge survey.md"
[IO.File]::WriteAllText($note,'original')
@{vault=$vault;tabs=@('Ridge survey.md');active=0;recent=@()}|ConvertTo-Json|Set-Content "$config/session.json" -Encoding utf8NoBOM
function Wait-Condition($msg,[scriptblock]$test){
    $watch=[Diagnostics.Stopwatch]::StartNew()
    while(!(&$test)) {
        if($proc.HasExited -or $watch.Elapsed.TotalSeconds -gt 10){throw $msg}
        Start-Sleep -Milliseconds 70
    }
}
function Focus-H([IntPtr]$h) {
    if(![Aux]::IsWindowVisible($h)){throw "HWND not visible $h"}
    [void][WV]::SetForegroundWindow($h)
    Wait-Condition "Focus $h" { [WV]::GetForegroundWindow() -eq $h }
    Start-Sleep -Milliseconds 200
}
function Close-H([IntPtr]$h) {
    if(![Aux]::PostMessage($h,0x10,[IntPtr]::Zero,[IntPtr]::Zero)){throw "WM_CLOSE $h"}
}
function Capture-Aux($suffix) {
    Wait-Condition "Missing auxiliary $suffix" {
        $h=[WV]::GetForegroundWindow()
        [uint32]$owner=0
        [void][WV]::GetWindowThreadProcessId($h,[ref]$owner)
        $title=[Text.StringBuilder]::new(256)
        [void][Aux]::GetWindowText($h,$title,256)
        $owner -eq $proc.Id -and $title.ToString().EndsWith($suffix)
    }
    $h=[WV]::GetForegroundWindow()
    Record "PID=$($proc.Id) aux=$h $suffix"
    [void][WV]::MoveWindow($h,7,9,735,460,$true)
    return $h
}
function Check-Aux([IntPtr]$h,$step) {
    Focus-H $h
    $hwnd=$h
    Frame $step | Out-Host
    $rect=New-Object 'WV+RECT'
    if(![WV]::GetClientRect($h,[ref]$rect)){throw 'No client'}
    $point=New-Object 'WV+PT'
    if(![WV]::ClientToScreen($h,[ref]$point)){throw 'No origin'}
    $img=[Drawing.Bitmap]::new(1,1)
    $g=[Drawing.Graphics]::FromImage($img)
    try{
        $g.CopyFromScreen($point.x+390,$point.y+$rect.b-50,0,0,$img.Size)
        $pixel=$img.GetPixel(0,0).Name.Substring(2).ToUpper()
    }finally{$g.Dispose();$img.Dispose()}
    Record "$step hwnd=$h canvas=$pixel"
    return $pixel
}
function Draft {
    $files=@(Get-ChildItem "$config/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue)
    if($files.Count -eq 1){return $files[0].FullName}
}
function Check-Preferences($stage) {
    if($SavedDark) {
        if((Read-SmokeSnapshot $prefs -Hash) -ne $savedHash){throw "Preferences changed at $stage"}
        Record "$stage preserved $savedHash"
    } elseif(Test-Path $prefs){throw "Unrequested preference publication at $stage"}
}
try{
    if($SavedDark) {
        Launch-App ''
        Paper '171717'
        Gear-Shortcut
        Pick 425 138
        Keys '^s'
        Frame 'saved'
        Paper '202020'
        $savedHash=Read-SmokeSnapshot $prefs -Hash
        if((Read-SmokeSnapshot $prefs | ConvertFrom-Json).theme -cne 'dark'){throw 'Expected saved Dark'}
        Record "Saved Dark $savedHash"
        if(!$proc.CloseMainWindow() -or !$proc.WaitForExit(10000) -or $proc.ExitCode -ne 0){throw 'First process exit'}
        if((Read-SmokeSnapshot $note) -cne 'original'){throw 'Initial note changed'}
        Check-Preferences 'first exit'
    }
    Launch-App $Override
    Record "main=$hwnd"
    Paper $initial
    Keys '^{END}'
    [Windows.Forms.SendKeys]::SendWait('x')
    [IO.File]::WriteAllText($note,'external')
    Keys '^s'
    Wait-Condition 'No draft' { (Draft) -and ((Read-SmokeSnapshot (Draft) | ConvertFrom-Json).draft.text -ceq 'originalx') }
    $external=(Read-SmokeSnapshot $note -Hash)
    Frame 'conflict'
    Click-At ($org.x+300) ($org.y+$ch-51)
    $disk=Capture-Aux 'Disk version'
    if((Check-Aux $disk 'disk-base') -cne $initial){throw 'initial disk color'}
    Focus-H $hwnd
    Gear-Shortcut
    Pick 581 138
    Close-H $hwnd
    Wait-Condition 'Veto message absent' {
        @(Get-ChildItem "$install/data/logs" -File -ErrorAction SilentlyContinue | Where-Object { (Read-SmokeSnapshot $_.FullName) -match 'Window close blocked' }).Count -gt 0
    }
    Frame 'veto'
    Check-Preferences 'veto'
    if((Check-Aux $disk 'disk-veto') -cne 'FAFAFA'){throw 'Veto lost preview'}
    Focus-H $hwnd
    Keys '{ESC}'
    if((Check-Aux $disk 'disk-cancel') -cne $initial){throw 'Cancel failed'}
    Check-Preferences 'cancel'
    Focus-H $hwnd
    Click-At ($org.x+545) ($org.y+$ch-51)
    Frame 'reloaded'
    Keys '^a'
    if((Selected) -cne 'external'){throw 'Reload failed'}
    Keys '^+r'
    $review=Capture-Aux 'Recovered draft'
    if($review -eq $disk){throw 'Missing independent identity'}
    if((Check-Aux $review 'review-base') -cne $initial){throw 'initial recovery color'}
    $draftPath=Draft
    $checkpoint=Read-SmokeSnapshot $draftPath -Hash
    if((Read-SmokeSnapshot $draftPath | ConvertFrom-Json).draft.text -cne 'originalx'){throw 'Unexpected retained draft'}
    Focus-H $hwnd
    Gear-Shortcut
    Pick 581 138
    Frame 'preview'
    Check-Preferences 'preview'
    $a=Check-Aux $review 'review-preview'
    $b=Check-Aux $disk 'disk-preview'
    if($a -cne 'FAFAFA' -or $b -cne 'FAFAFA'){throw 'Preview was not applied'}
    Focus-H $hwnd
    Close-H $hwnd
    Wait-Condition 'Workspace did not retire' { ![Aux]::IsWindowVisible($hwnd) }
    $afterDisk=Check-Aux $disk 'disk-surviving'
    $afterReview=Check-Aux $review 'review-surviving'
    Check-Preferences 'surviving'
    Record "after workspace close expected=$initial disk=$afterDisk recovery=$afterReview"
    Close-H $disk
    Wait-Condition 'Disk retained' { ![Aux]::IsWindowVisible($disk) }
    Close-H $review
    if(!$proc.WaitForExit(8000) -or $proc.ExitCode -ne 0){throw 'Exit'}
    Record "exit=$($proc.ExitCode) note=$external draft=$checkpoint"
    if((Read-SmokeSnapshot $note -Hash) -ne $external -or (Read-SmokeSnapshot $note) -cne 'external' -or
       (Read-SmokeSnapshot $draftPath -Hash) -ne $checkpoint){throw 'Source or checkpoint changed'}
    Check-Preferences 'exit'
    Record 'Exact external source and draft preserved, preference state unchanged'
    if($afterDisk -cne $initial -or $afterReview -cne $initial){throw 'Unpublished preview survived owner'}
    Record 'PASS'
}finally{
    if($proc -and !$proc.HasExited){
        try { Frame 'last' } catch {Record "capture $_"}
        $proc.Kill();$proc.WaitForExit()
    }
    Remove-Item -Recurse -Force -LiteralPath $scratch
}

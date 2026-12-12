# Stage 1 validation branch only. Native window captures of the archived S5.2 package.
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
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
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
$archive='candidate'
$label='settings'
  $root=New-Item -ItemType Directory (Join-Path $scratch $label)
  $vault=(New-Item -ItemType Directory (Join-Path $root 'Fieldwork')).FullName
  $install=(New-Item -ItemType Directory (Join-Path $root 'app')).FullName
  $exe=Join-Path $install 'nxmd.exe'
  Copy-Item "$archive/nxmd.exe" $exe
  $hash=(Get-FileHash $exe).Hash
  $meta=Get-Content "$archive/package.json" -Raw|ConvertFrom-Json
  if ($hash -ne $meta.executable_sha256) {throw "Wrong build $label"}
  if ($true) {
    $config=New-Item -ItemType Directory -Force "$install/data/profile"
    $note=Join-Path $vault 'Ridge survey.md'
    foreach ($folder in 'Archive','Expeditions','Reference','Trails') {
      [void](New-Item -ItemType Directory "$vault/$folder")
      [IO.File]::WriteAllText("$vault/$folder/Index.md","## $folder")
    }
    foreach ($name in 'Camp log','East pass','Equipment','Route notes','Weather') {
      [IO.File]::WriteAllText("$vault/$name.md","# $name")
    }
    Copy-Item "$PSScriptRoot/s52-ridge.png" "$vault/Trails/s52-ridge.png"
    $text=@(
      '# Ridge survey',
      'North approach · [Route notes](Route%20notes.md) · **12 October**',
      '',
      '![Ridge](Trails/s52-ridge.png)',
      '',
      '## Waypoints',
      '| Station | Elevation | Route |',
      '| --- | --- | --- |',
      '| Pine saddle | 1,840 m | North trail |',
      '| East pass | 2,165 m | Upper ridge |',
      '',
      '- Check the route before sunrise.',
      '- Bring the field notebook.',
      '',
      'See [[Weather]] for wind reports.'
    ) -join "`r`n"
    [IO.File]::WriteAllText($note,$text)
    $before=(Get-FileHash $note).Hash
    @{vault=$vault;tabs=@('Ridge survey.md','Weather.md');active=0;recent=@()}|ConvertTo-Json|Set-Content "$config/session.json" -Encoding utf8NoBOM
  }
$prefs=Join-Path $install 'data/settings.json'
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
function Top-Swatch {
    # Identify the first 18px framed Custom swatch by its left border.
    $bmp=[Drawing.Bitmap]::new(840,580)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try {
        $g.CopyFromScreen($left,$top,0,0,$bmp.Size)
        for ($y=240;$y -lt 345;$y++){
            for ($x=180;$x -lt 197;$x++){
                if ($bmp.GetPixel($x,$y).Name -eq 'ff494949' -and
                    $bmp.GetPixel($x+17,$y).Name -eq 'ff494949' -and
                    $bmp.GetPixel($x,$y+17).Name -eq 'ff494949' -and
                    $bmp.GetPixel($x+8,$y+8).Name -eq 'ff171717'){
                    Record "canvas swatch $x $y"
                    return $y+8
                }
            }
        }
        throw 'Missing canvas swatch'
    }finally{$g.Dispose();$bmp.Dispose()}
}
function Enter-Hex {
    # Locate the 110 x 32 HEX input by the rendered border
    $bmp=[Drawing.Bitmap]::new(840,580)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try {
      $g.CopyFromScreen($left,$top,0,0,$bmp.Size)
      for($y=260;$y -lt 380;$y++){
        for($x=176;$x -lt 189;$x++){
           if($bmp.GetPixel($x,$y).Name -eq 'ff343434' -and
              $bmp.GetPixel($x+109,$y).Name -eq 'ff343434' -and
              $bmp.GetPixel($x,$y+31).Name -eq 'ff343434' -and
              $bmp.GetPixel($x+109,$y+31).Name -eq 'ff343434'){
               Record "HEX input $x $y"
               Pick ($x+36) ($y+14)
               [Windows.Forms.Clipboard]::SetText('#182634')
               Keys '^a'; Keys '^v'
               return
           }
        }
      }
      throw 'Missing color field'
    }finally{$g.Dispose();$bmp.Dispose()}
}
function App-Dialog([string]$path){
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do{
        Start-Sleep -Milliseconds 60
        $modal=[WV]::GetForegroundWindow()
        [uint32]$owner=0
        [void][WV]::GetWindowThreadProcessId($modal,[ref]$owner)
        if($watch.Elapsed.TotalSeconds -gt 6){throw 'No application-owned dialog'}
    }until($modal -ne $hwnd -and $owner -eq $proc.Id)
    Start-Sleep -Milliseconds 440
    if([WV]::GetForegroundWindow() -ne $modal){throw 'Modal lost foreground'}
    [Windows.Forms.Clipboard]::SetText($path)
    foreach($keys in '%n','^a','^v','{ENTER}'){
        [Windows.Forms.SendKeys]::SendWait($keys)
        Start-Sleep -Milliseconds 160
    }
    $watch.Restart()
    while([WV]::GetForegroundWindow() -ne $hwnd){
        if($watch.Elapsed.TotalSeconds -gt 7){throw 'Dialog completion missing'}
        Start-Sleep -Milliseconds 70
    }
    Start-Sleep -Milliseconds 360
    Record "dialog returned $path"
}
function Export-Import {
    Gear-Shortcut
    Pick 735 137
    Frame 'before-export'
    $file=Join-Path $scratch 'NXMD-settings-export.json'
    Pick 698 201
    App-Dialog $file
    if(!(Test-Path $file)){throw 'Missing export'}
    Copy-Item $file "$out/export.json"
    $theme=Get-Content $file -Raw|ConvertFrom-Json
    if ($theme.version -ne 1 -or $theme.colors.canvas -cne '#182634' -or @($theme.colors.psobject.Properties).Count -ne 61) {throw 'theme export'}
    $theme.colors.canvas='#243728'
    $theme.colors.selection_rgba='#9370EC6A'
    $new=Join-Path $scratch 'NXMD-settings-import.json'
    $theme|ConvertTo-Json -Depth 6|Set-Content $new -Encoding utf8NoBOM
    Copy-Item $new "$out/import.json"
    Pick 596 201
    App-Dialog $new
    Frame 'after-import'
    Keys '^s'
    $status=Snapshot-Settings 'imported'
    if ($status.custom.canvas -cne '#243728' -or $status.custom.selection_rgba -cne '#9370EC6A'){throw 'Imported palette mismatched'}
    Frame 'imported-note'
    Paper '243728'
}
try {
    Launch-App ''
    Keys '^{HOME}';Keys '{DOWN}{DOWN}'
    Frame 'graphite-note'
    Paper '171717'
    Keys '{UP}{HOME}+{END}'
    $original=Selected
    Gear-Shortcut
    Frame 'appearance'
    Pick 425 138
    Frame 'dark'
    Pick 581 138
    Frame 'bright'
    Pick 67 106
    Frame 'shortcuts'
    Pick 67 144
    Frame 'about'
    Keys '{ESC}'
    if((Selected) -cne $original){throw 'Lost original selection'}
    if(Test-Path $prefs){throw 'Preview wrote a file'}
    Record "ESC restored selection $original and left settings absent"
    Keys '{LEFT}'
    Keys '^+l'
    Click-At ($org.x+$cw-66*$dp) ($org.y+22*$dp)
    Frame 'gear-explorer-hidden'
    Pick 425 138
    Keys '^s'
    Frame 'dark-note'
    Verify-Settings 'dark' 'dark'
    Paper '202020'
    Keys '^+l'
    Gear-Shortcut
    Pick 581 138
    Keys '^s'
    Frame 'bright-note'
    Verify-Settings 'bright' 'bright'
    Paper 'FAFAFA'
    Gear-Shortcut
    Pick 738 138
    Frame 'custom'
    $y=Top-Swatch
    Pick 228 $y
    Frame 'picker'
    Pick 548 261
    Pick 682 163
    Frame 'picker-plane'
    Enter-Hex
    Frame 'hex'
    Verify-Settings 'bright' 'before-save'
    Keys '^s'
    Frame 'custom-note'
    $s=Snapshot-Settings 'custom'
    if($s.theme -cne 'custom' -or $s.custom.canvas -cne '#182634'){throw 'Custom did not commit exact HEX'}
    Paper '182634'
    Finish-App

    $prefHash=(Get-FileHash $prefs).Hash
    Launch-App 'bright'
    Frame 'launch-bright'
    Paper 'FAFAFA'
    Gear-Shortcut
    Frame 'launch-override'
    Keys '^s'
    Finish-App
    if((Get-FileHash $prefs).Hash -ne $prefHash){throw 'Override changed saved preference'}

    Launch-App ''
    Frame 'clean-restart'
    Paper '182634'
    [void][WV]::MoveWindow($hwnd,3,3,570,550,$true)
    Start-Sleep -Milliseconds 310
    Gear-Shortcut
    Frame 'compact'
    Keys '{ESC}'
    [void][WV]::MoveWindow($hwnd,3,3,$width,$height,$true)
    Start-Sleep -Milliseconds 480
    foreach($i in 1..30){
        Gear-Shortcut
        Pick 425 138
        Pick 581 138
        Keys '{ESC}'
        if($i -in 1,10,20,30) {Frame "cycle-$i"; Paper '182634'}
    }
    Start-Sleep -Seconds 5
    Frame 'idle-5s'
    if((Get-FileHash $prefs).Hash -ne $prefHash){throw 'Preview loop changed settings'}
    Export-Import
    Finish-App

    [IO.File]::WriteAllText($prefs,'{"version":123,"colors":"unexpected"}')
    $invalidHash=(Get-FileHash $prefs).Hash
    Launch-App ''
    Paper '171717'
    Gear-Shortcut
    Pick 425 138
    Frame 'malformed'
    Keys '^s'
    Keys '{ESC}'
    Finish-App
    if((Get-FileHash $prefs).Hash -ne $invalidHash){throw 'Malformed preferences were overwritten'}
    Record 'PASS'
} catch {
    Record "$($_.Exception.Message) $($_.ScriptStackTrace)"
    if ($hwnd -and [WV]::GetForegroundWindow() -eq $hwnd){ Frame 'exception' }
    throw
} finally {
    if($proc -and !$proc.HasExited){
        if([WV]::GetForegroundWindow() -eq $hwnd){[void]$proc.CloseMainWindow()}
        if(!$proc.WaitForExit(3500)){$proc.Kill()}
    }
}

# Stage 1 validation branch only. Native window captures of the two identified archives.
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
      executable_sha256=$hash
    }
    $row|ConvertTo-Json -Compress|Tee-Object -FilePath "$out/observations.jsonl" -Append
  } finally {$g.Dispose();$img.Dispose()}
}
function Keys([string]$s) {
  if ([WV]::GetForegroundWindow() -ne $hwnd) {throw 'Lost foreground'}
  [Windows.Forms.SendKeys]::SendWait($s)
  Start-Sleep -Milliseconds 130
}
function Shot($label,$archive,[switch]$Welcome) {
  $root=New-Item -ItemType Directory (Join-Path $scratch $label)
  $vault=(New-Item -ItemType Directory (Join-Path $root 'Fieldwork')).FullName
  $install=(New-Item -ItemType Directory (Join-Path $root 'app')).FullName
  $exe=Join-Path $install 'nxmd.exe'
  Copy-Item "$archive/nxmd.exe" $exe
  $hash=(Get-FileHash $exe).Hash
  $meta=Get-Content "$archive/package.json" -Raw|ConvertFrom-Json
  if ($hash -ne $meta.executable_sha256) {throw "Wrong build $label"}
  if (!$Welcome) {
    $config=New-Item -ItemType Directory -Force "$install/data/profile"
    $note=Join-Path $vault 'Ridge survey.md'
    foreach ($folder in 'Archive','Expeditions','Reference','Trails') {
      [void](New-Item -ItemType Directory "$vault/$folder")
      [IO.File]::WriteAllText("$vault/$folder/Index.md","## $folder")
    }
    foreach ($name in 'Camp log','East pass','Equipment','Route notes','Weather') {
      [IO.File]::WriteAllText("$vault/$name.md","# $name")
    }
    Copy-Item "$PSScriptRoot/ridge.png" "$vault/Trails/ridge.png"
    $text=@(
      '# Ridge survey',
      'North approach · [Route notes](Route%20notes.md) · **12 October**',
      '',
      '![Ridge](Trails/ridge.png)',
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
  $params=@{FilePath=$exe;WorkingDirectory=$scratch;PassThru=$true}
  if ($label -in 'bright','dark') {$params.ArgumentList="--theme=$label"}
  $proc=Start-Process @params
  try {
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do {
      Start-Sleep -Milliseconds 80
      $proc.Refresh()
      if ($proc.HasExited -or $watch.Elapsed.TotalSeconds -gt 20) {throw 'Launch failed'}
      $hwnd=$proc.MainWindowHandle
    } until ($hwnd -ne 0 -and $proc.MainWindowTitle -eq 'nxmd')
    [void][WV]::ShowWindow($hwnd,9)
    [void][WV]::SetForegroundWindow($hwnd)
    [void][WV]::MoveWindow($hwnd,3,3,$width,$height,$true)
    Start-Sleep -Milliseconds 1400
    if ($Welcome) {Frame 'start';return}
    Keys '^{HOME}'
    Keys '{DOWN}{DOWN}'
    Frame 'note'
    Keys '{UP}{HOME}+{END}'
    Frame 'selection'
    Keys '^f'
    Keys 'route'
    Frame 'find'
    Keys '{ESC}'
    Keys '^{HOME}'
    Keys '{DOWN}{DOWN}'
    Keys '^p'
    Keys 'e'
    Frame 'quick'
    Keys '{ESC}'
    [void][WV]::MoveWindow($hwnd,3,3,700,$height,$true)
    Frame 'narrow'
    [void][WV]::MoveWindow($hwnd,3,3,$width,$height,$true)
    Start-Sleep -Milliseconds 420
    for ($i=0;$i -lt 10;$i++) { Keys '^f';Keys '{ESC}' }
    Frame 'ten-dismissals'
    Start-Sleep -Seconds 5
    Frame 'idle'
    if ((Get-FileHash $note).Hash -ne $before) {throw 'Markdown changed'}
    if ($archive -eq 'candidate' -and ([WV]::GetIcon($hwnd,-14) -eq [IntPtr]::Zero -or $proc.MainWindowTitle -cne 'NXMD')) {throw 'Icon or title missing'}
  } finally {
    if (!$proc.HasExited) { [void]$proc.CloseMainWindow(); if (!$proc.WaitForExit(5000)) { $proc.Kill(); throw "Close timeout $label" } }
    if (!$Welcome) {
      $session=Get-Content "$config/session.json" -Raw|ConvertFrom-Json
      $after=(Get-FileHash $note).Hash
      @{name=$label;before=$before;after=$after;tabs=$session.tabs;active=$session.active}|ConvertTo-Json|Set-Content "$out/$label.json"
      if ($session.tabs[$session.active] -cne 'Ridge survey.md' -or $after -ne $before) {throw 'Final source or session mismatch'}
    }
  }
}
$failures=@()
foreach ($theme in 'graphite','previous','dark','bright','welcome') {
  try {
    if ($theme -eq 'previous') { Shot $theme 'baseline' }
    elseif ($theme -eq 'welcome') { Shot $theme 'candidate' -Welcome }
    else { Shot $theme 'candidate' }
  } catch {
    $failures+="$theme $($_.Exception.Message) $($_.ScriptStackTrace)"
    Write-Warning $failures[-1]
  }
}
if ($failures.Count) {throw ($failures -join "`n")}

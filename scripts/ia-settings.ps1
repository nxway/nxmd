# Stage 2 controls for archived 20db44f only, never issue a production build.
param([ValidateSet("portable","rgb","ime","wire","import","denied")][string]$Mode,
      [int]$ProcessId,[string]$DataDir,[string]$TestVault)
$ErrorActionPreference='Stop'
$script:dialogAction=$null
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
    if($script:dialogAction -eq 'export'){Start-ExportObservation}
    elseif($script:dialogAction -eq 'import'){Mark-Zone 'beforeImportMouseDown'}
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
    Mark-Zone ($script:dialogAction+'Modal')
    [Windows.Forms.Clipboard]::SetText($path)
    foreach($keys in '%n','^a','^v','{ENTER}'){
        if($keys -eq '{ENTER}'){Mark-Zone ($script:dialogAction+'Confirm')}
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
# Run in the foreground nxmd test window. Send physical letter keys through the
# installed Japanese IME. Record persistence independently of editor events.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ImeProbe {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string name, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint tid);
    [DllImport("imm32.dll")] public static extern IntPtr ImmGetDefaultIMEWnd(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr hwnd,uint msg,IntPtr wp,IntPtr lp);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte scan,uint flags,UIntPtr extra);
    public static void Key(byte vk) {
        keybd_event(vk,0,0,UIntPtr.Zero);
        keybd_event(vk,0,2,UIntPtr.Zero);
    }
}
'@
if ($Mode -eq "ime") { $record = [ordered]@{ languages=@((Get-WinUserLanguageList).LanguageTag); status="UNVERIFIED"; reason="Japanese IME activation unverified" } }
function Record-Ime {
    $record | ConvertTo-Json -Depth 5 | Tee-Object (Join-Path $resultDir 'ime-observation.json')
}
function Enable-JapaneseInput {
    if ([WV]::GetForegroundWindow() -ne $mainWindow){throw 'IME lost focus'}
    [uint32]$owner = 0
    $tid = [WV]::GetWindowThreadProcessId($mainWindow,[ref]$owner)
    $ime = [ImeProbe]::ImmGetDefaultIMEWnd($mainWindow)
    $layouts = @(Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts' |
        Where-Object { $_.PSChildName -match '0411$' -and $_.GetValue('Ime File') } | ForEach-Object PSChildName)
    foreach ($layout in @($layouts) + @('00000411')) {
        $hkl = [ImeProbe]::LoadKeyboardLayout($layout,0)
        if ($hkl -eq [IntPtr]::Zero) { continue }
        [void][ImeProbe]::SendMessage($mainWindow,0x50,[IntPtr]::Zero,$hkl)
        if (([ImeProbe]::GetKeyboardLayout($tid).ToInt64() -band 0xffff) -eq 0x411) { break }
    }
    $record.keyboardLayout = [ImeProbe]::GetKeyboardLayout($tid).ToInt64()
    if (($record.keyboardLayout -band 0xffff) -ne 0x411 -or $ime -eq [IntPtr]::Zero) {
        Record-Ime
        throw 'Japanese input profile unavailable on this runner'
    }
    [void][ImeProbe]::SendMessage($ime,0x283,[IntPtr]6,[IntPtr]1)
    [void][ImeProbe]::SendMessage($ime,0x283,[IntPtr]2,[IntPtr]25)
    $record.openStatus = [ImeProbe]::SendMessage($ime,0x283,[IntPtr]5,[IntPtr]::Zero).ToInt64()
}
function Type-Ka {
    [ImeProbe]::Key(0x4b)
    Start-Sleep -Milliseconds 200
    [ImeProbe]::Key(0x41)
    Start-Sleep -Milliseconds 1800
}

$label=$Mode
$archive='candidate'
$pin='bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
if((Get-FileHash candidate/nxmd.exe).Hash -ne $pin){throw 'Candidate mismatch'}
$colors=(Get-Content 'scripts/ia-graphite.json' -Raw | ConvertFrom-Json).colors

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
    $script:dialogAction='export'
    Pick 698 201
    App-Dialog $file
    Mark-Zone 'afterExport'
    $script:dialogAction=$null
    Copy-Item $file "$out/export.json"
    $theme=Get-Content $file -Raw|ConvertFrom-Json
    if ($theme.version -ne 1 -or $theme.base -cne $s.base -or @($theme.colors.psobject.Properties).Count -ne 61) {throw 'theme export'}
    foreach($k in $s.custom.psobject.Properties.Name){if($s.custom.$k -cne $theme.colors.$k){throw "export mismatch $k"}}
    $theme.colors.canvas='#243728'
    $theme.colors.selection_rgba='#9370EC6A'
    $new=Join-Path $vault 'incoming.json'
    $theme|ConvertTo-Json -Depth 6|Set-Content $new -Encoding utf8NoBOM
    Copy-Item $new "$out/import.json"
    $inputHash=(Get-FileHash $new).Hash
    $script:dialogAction='import'
    Mark-Zone 'beforeImport'
    Pick 596 201
    App-Dialog $new
    Mark-Zone 'afterImport'
    $script:dialogAction=$null
    if((Get-FileHash $prefs).Hash -ne $initial){throw 'Premature write'}
    Keys '^s'
    $status=Snapshot-Settings 'imported'
    foreach($k in $s.custom.psobject.Properties.Name){if($status.custom.$k -cne $theme.colors.$k){throw "import mismatch $k"}}
    if((Get-FileHash $new).Hash -ne $inputHash){throw 'Import touched file'}
    Frame 'applied'
    Paper '243728'
    return
}
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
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
function Unwritten {
    if(Test-Path $prefs){throw 'Unexpected preference write'}
    if((Get-FileHash $note).Hash -ne $before){throw 'Unexpected source write'}
    if(@(Get-ChildItem "$config/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue).Count){throw 'Unexpected draft'}
}
function Expect-Copy($want) {
    Keys '^a'
    $got=Selected
    Record "clipboard actual=[$got] expected=[$want]"
    if($got -cne $want){throw 'Unexpected clipboard'}
}
try {
    if ($Mode -eq 'wire') {
        $colors.canvas='#123456'
        $wire='[1,"custom","graphite",'+($colors|ConvertTo-Json -Compress)+']'
        [IO.File]::WriteAllText($prefs,$wire)
        Copy-Item $prefs "$out/before.json"
    }
    Launch-App ''
    if ($Mode -eq 'wire') {
        Frame 'initial'
        Record "initial canvas $(Canvas)"
        Paper '171717'
        if([IO.File]::ReadAllText($prefs) -cne $wire){throw 'Automatic overwrite'}
        Gear-Shortcut
        Pick 425 138
        Frame 'before-save'
        if([IO.File]::ReadAllText($prefs) -cne $wire){throw 'Preview overwrite'}
        Keys '^s'
        Frame 'save'
        Copy-Item $prefs "$out/after.json"
        if((Get-FileHash "$out/before.json").Hash -ne (Get-FileHash "$out/after.json").Hash){throw 'Publication replaced bytes'}
        Keys '{ESC}'
        Frame 'dismissed'
        Paper '171717'
        Finish-App
        Record "after save canvas (prior capture recorded), before=$((Get-FileHash "$out/before.json").Hash) after=$((Get-FileHash $prefs).Hash)"
        if([IO.File]::ReadAllText($prefs) -cne $wire){throw 'Save replaced invalid settings'}
    } elseif ($Mode -eq 'import') {
        $colors.canvas='#123456'
        $path=Join-Path $scratch 'invalid.json'
        $wire='[1,"graphite",'+($colors|ConvertTo-Json -Compress)+']'
        [IO.File]::WriteAllText($path,$wire)
        Copy-Item $path "$out/import.json"
        Gear-Shortcut
        Pick 738 138
        Frame 'prior'
        Pick 596 201
        App-Dialog $path
        Frame 'imported'
        # Read the actual draft through an independent explicit export without committing.
        $file=Join-Path $scratch 'draft.json'
        Pick 698 201
        App-Dialog $file
        Copy-Item $file "$out/draft.json"
        $theme=Get-Content $file -Raw|ConvertFrom-Json
        Record "draft canvas $($theme.colors.canvas)"
        $prior=Get-Content 'scripts/ia-graphite.json' -Raw | ConvertFrom-Json
        if($theme.version -ne 1 -or $theme.base -cne $prior.base -or @($theme.colors.psobject.Properties).Count -ne 61){throw 'Draft shape or base changed'}
        foreach($item in $prior.colors.psobject.Properties) {
            if ($theme.colors.($item.Name) -cne $item.Value){throw "Changed $($item.Name)"}
        }
        Record "All 61 colors plus base preserved"
        Keys '{ESC}'
        Unwritten
        Finish-App
        if($theme.colors.canvas -cne '#171717'){throw 'Invalid theme changed the draft'}
    } elseif ($Mode -eq 'denied') {
        Gear-Shortcut
        Pick 425 138
        Keys '^s'
        Verify-Settings 'dark' 'baseline'
        $initial=(Get-FileHash $prefs).Hash
        Gear-Shortcut
        Pick 581 138
        $hold=[IO.File]::Open($prefs,'Open','Read','Read')
        try {
            Keys '^s'
            Frame 'denied'
            if((Get-FileHash $prefs).Hash -ne $initial){throw 'Changed denied destination'}
        }finally{$hold.Dispose()}
        Keys '{ESC}'
        Frame 'cancelled'
        Paper '202020'
        Finish-App
        if((Get-FileHash $prefs).Hash -ne $initial){throw 'Settings changed after cancellation'}
    } else {
        Keys '^{HOME}';Keys '{DOWN}{DOWN}';Keys '{UP}{HOME}+{END}'
        $orig=Selected
        Gear-Shortcut
        Pick 738 138
        Pick 228 290
        Frame 'picker'
        if ($Mode -eq 'rgb') {
            Pick 325 318; Keys '^a'; Keys '256'
            Keys '^s'
            Frame 'invalid'
            Unwritten
            Pick 325 318; Keys '^a'; Keys '18'
            Pick 391 318; Keys '^a'; Keys '34'
            Pick 459 318; Keys '^a'; Keys '56'
            Frame 'rgb'
            Pick 217 318
            Expect-Copy '#122238'
            Unwritten
            Keys '^s'
            Frame 'committed'
            $s=Snapshot-Settings 'rgb'
            if($s.custom.canvas -cne '#122238' -or $s.theme -cne 'custom'){throw 'Incorrect color'}
            Paper '122238'
            if((Selected) -cne $orig){throw 'Changed source selection'}
            Finish-App
            Launch-App ''
            Frame 'restart'
            Paper '122238'
            Finish-App
        } else {
            Pick 325 318
            Expect-Copy '23'
            $mainWindow=$hwnd
            $resultDir=$out
            Enable-JapaneseInput
            Type-Ka
            Frame 'preedit'
            Unwritten
            [ImeProbe]::Key(0x0d)
            Start-Sleep -Milliseconds 500
            Frame 'committed-input'
            Expect-Copy 'か'
            Keys '^s'
            Unwritten
            Frame 'invalid'
            Keys '^z'
            Expect-Copy '23'
            Type-Ka
            [ImeProbe]::Key(0x1b)
            Start-Sleep -Milliseconds 200
            [ImeProbe]::Key(0x1b)
            Start-Sleep -Milliseconds 950
            Frame 'after-cancel'
            Expect-Copy '23'
            Keys '{ESC}'
            Frame 'dismissed'
            if((Selected) -cne $orig){throw 'Changed underlying note selection'}
            Unwritten
            Finish-App
            $record.status='PASS'
            $record.reason='Numeric field commit, invalid save, undo and preedit cancel, unchanged underlying selection and bytes'
            Record-Ime
        }
    }
    Record "PASS $Mode"
} finally {
    if ($proc -and !$proc.HasExited){
        try { Frame 'last' } catch {Record "frame error $_"}
        $proc.Kill(); $proc.WaitForExit()
    }
    if ($record -and $resultDir){Record-Ime}
    Record "source before=$before final=$((Get-FileHash $note).Hash)"
    Remove-Item -LiteralPath $scratch -Recurse -Force
}

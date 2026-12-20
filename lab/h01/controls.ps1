# Windows-only. All vault and profile bytes are disposable. No driver writes a session.
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$evidence="$root/evidence"
$pin=Get-Content "$evidence/pin.json" -Raw | ConvertFrom-Json
$env:NXMD_DIAGNOSTICS='verbose'
$smokeFile='scripts/windows-smoke.ps1'
if ((git hash-object --path=$smokeFile $smokeFile) -cne '6ef574e0b34db875356ca4e926f7fd1d25ad3b10'){throw 'unexpected smoke helper'}
$raw=[IO.File]::ReadAllText((Resolve-Path $smokeFile).Path)
$start=$raw.IndexOf('Add-Type -AssemblyName System.Windows.Forms')
$end=$raw.IndexOf('function Wait-DialogClosed')
if($start -lt 0 -or $end -lt $start){throw 'helper boundaries'}
$helpers=$raw.Substring($start,$end-$start).Replace('$PSScriptRoot/windows-snapshot.ps1','./scripts/windows-snapshot.ps1')
. ([scriptblock]::Create($helpers))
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

function Event($kind,$fields){
  @{kind=$kind;at=[DateTime]::UtcNow.ToString('o');case=$testcase;phase=$phase;detail=$fields} |
    ConvertTo-Json -Compress -Depth 10 |Add-Content "$evidence/events.jsonl"
}
function Trace {
  $tracePath=(Get-ChildItem $logDir -Filter "*-$($process.Id).log").FullName
  if ($tracePath) { return Read-SmokeSnapshot $tracePath }
  return ''
}
function Current {
  $data=Read-SmokeSnapshot $session
  if ($data) {return ($data|ConvertFrom-Json)}
  return $null
}
function Check-Session($tabs,$index){
  $s=Current
  if (!$s -or $s.version -ne 5 -or $s.window -ne $null -or $s.carets -isnot [array] -or !$s.vault.current -or
      [NativeSmoke]::LongPath($s.vault.current) -ine [NativeSmoke]::LongPath($vault) -or
      ($s.tabs -join '|') -cne $tabs -or $s.active -ne $index) {throw "unexpected session, wanted $tabs, active $index"}
  Event 'session' $s
}
function Enter-App([string]$name) {
  $script:phase=$name
  if ((Get-FileHash $exe).Hash -ine $pin.exe) {throw 'Wrong target'}
  $argsForLaunch=@{FilePath=$exe;PassThru=$true}
  if ($name -eq 'prepare') {$argsForLaunch.ArgumentList="`"$vault`""}
  $script:process=Start-Process @argsForLaunch
  Wait-ImageCondition {$process.MainWindowHandle -ne 0 -and $process.MainWindowTitle -ceq 'NXMD'} 'NXMD startup'
  $script:mainWindow=$process.MainWindowHandle
  Wait-SmokeForeground $mainWindow
  Wait-ImageCondition {(Trace) -match 'Explorer catalog .*ready=true'} 'catalog did not become ready'
  Event 'launch' @{pid=$process.Id;hwnd=$mainWindow.ToInt64();name=$name;argument=($name -eq 'prepare');path=$exe;hash=(Get-FileHash $exe).Hash}
}
function Leave-App {
  $id=$process.Id
  if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000) -or $process.ExitCode -ne 0) {throw 'No clean exit'}
  Event 'exit' @{pid=$id;code=$process.ExitCode}
  $process.Dispose()
  $script:process=$null
}
function Color-Frame([string]$name) {
  $frame=Capture-Images ''
  $count=0
  try {
    if ($name) {$frame.Save((Join-Path $resultDir.FullName "$name.png"),[Drawing.Imaging.ImageFormat]::Png)}
    for ($x=286;$x -lt ($frame.Width - 20);$x+=4) {
      for ($y=80;$y -lt [Math]::Min(700,$frame.Height);$y+=4) {
        $p=$frame.GetPixel($x,$y)
        if ([Math]::Abs($p.R-20) -lt 12 -and [Math]::Abs($p.G-190) -lt 12 -and [Math]::Abs($p.B-230) -lt 12) {$count++}
      }
    }
  } finally { $frame.Dispose() }
  return $count
}
function Observe-Paint {
  $watch=[Diagnostics.Stopwatch]::StartNew()
  $observations=@()
  do {
    Assert-Alive
    $decoded=(Trace) -match 'image decoded: .*ZGraphic.png'
    $pixels=Color-Frame ''
    $observations+=@{ms=$watch.ElapsedMilliseconds;decodes=[bool]$decoded;pixels=$pixels}
    if($decoded -and $pixels -gt 150){break}
    Start-Sleep -Milliseconds 120
  } while($watch.Elapsed.TotalSeconds -lt 7)
  $final=Color-Frame "$phase-view"
  $ok=$decoded -and $pixels -gt 150 -and $final -gt 150
  Event 'paint' @{observations=$observations;finalPixels=$final;present=$ok;foreground=([NativeSmoke]::GetForegroundWindow() -eq $mainWindow);responding=$process.Responding}
  return $ok
}
function Check-Bytes([bool]$removed) {
  $found=@(Get-ChildItem -LiteralPath $vault -Force -Recurse -File)
  $original=@($found |Where-Object Name -eq 'ABravo.md')
  if ($original.Count -ne 1 -or $found.Count -ne (2+[int]$embedded)){throw 'unexpected inventory'}
  if ($removed) {
    if ((Test-Path $note) -or $original[0].Directory.Parent.FullName -ine (Join-Path $vault '.nxmd-trash')){throw 'Wrong Trash path'}
  } elseif ($original[0].FullName -ine $note) {throw 'lost active note'}
  if ((Get-FileHash $original[0].FullName).Hash -cne $noteHash -or (Get-FileHash $png).Hash -cne $pngHash){throw 'original payload altered'}
  if ($embedded -and (Get-FileHash $survivorPath).Hash -cne $mdHash){throw 'embedded source altered'}
  if (@(Get-ChildItem "$config/recovery-v1" -File -Force -Recurse).Count) {throw 'unexpected recovery records'}
  Event 'bytes' @($found | ForEach-Object { @{file=$_.FullName;length=$_.Length;sha256=(Get-FileHash $_.FullName).Hash} })
}
function Check-Focus($expected) {
  if ([NativeSmoke]::GetForegroundWindow() -ne $mainWindow) {throw 'keyboard focus lost'}
  [Windows.Forms.Clipboard]::SetText([guid]::NewGuid().ToString())
  Assert-EditorText $expected
  Event 'clipboard' @{exact=$expected}
}
function Remove-ByTrash {
  [NativeSmoke]::RightClick($mainWindow,80,119)
  Start-Sleep -Milliseconds 300
  [void](Color-Frame 'menu')
  [NativeSmoke]::Click($mainWindow,120,236)
  $dialog=Wait-Dialog
  Wait-SmokeForeground $dialog
  Wait-ImageCondition {[B08Text]::Button($dialog,'Move to trash') -ne 0 -and [B08Text]::Button($dialog,'Cancel') -ne 0} 'expected exact native prompt'
  [void](Color-Frame 'confirm')
  [void][NativeSmoke]::SendMessage([B08Text]::Button($dialog,'Move to trash'),0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
  Wait-ImageCondition {([NativeSmoke]::Dialog($process.Id) -eq 0) -and [NativeSmoke]::IsWindowEnabled($mainWindow) -and (Trace) -match 'dialog trash completed'} 'Trash callback missing'
}

Event 'host' @{image=$env:ImageVersion;OS=[Environment]::OSVersion.Version.ToString();screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString();pin=$pin}
$issues=@()
foreach ($testcase in 'viewer-close','viewer-trash','embedded-close','embedded-trash') {
  $phase='fixture'
  $process=$null
  $resultDir=New-Item -ItemType Directory -Path "$evidence/$testcase"
  $embedded=$testcase.StartsWith('embedded')
  $trash=$testcase.EndsWith('trash')
  $dir=Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString())
  $vault=(New-Item -ItemType Directory -Path "$dir/Vault" -Force).FullName
  $env:LOCALAPPDATA=(New-Item -ItemType Directory -Path "$dir/profile").FullName
  $install=(New-Item -ItemType Directory -Path "$dir/portable").FullName
  $exe="$install/nxmd.exe"; Copy-Item "$root/archive/nxmd.exe" $exe
  $config="$install/data/profile"
  $session="$config/session.json"; $logDir="$install/data/logs"
  $note=Join-Path $vault 'ABravo.md'
  $noteText="Original ABravo`r`n東京 · café`r`nLast"
  [IO.File]::WriteAllText($note,$noteText,[Text.UTF8Encoding]::new($false))
  $noteHash=(Get-FileHash $note).Hash
  $png=Join-Path $vault 'ZGraphic.png'
  $bmp=[Drawing.Bitmap]::new(168,96);$g=[Drawing.Graphics]::FromImage($bmp)
  $g.Clear([Drawing.Color]::FromArgb(20,190,230));$g.Dispose();$bmp.Save($png,[Drawing.Imaging.ImageFormat]::Png);$bmp.Dispose()
  $pngHash=(Get-FileHash $png).Hash
  $survivor=if($embedded){'Companion.md'}else{'ZGraphic.png'}
  $survivorPath=Join-Path $vault $survivor
  if ($embedded) {
    $source="Survivor 東京`r`n`r`n![](ZGraphic.png)`r`n`r`nEnd of survivor"
    [IO.File]::WriteAllText($survivorPath,$source)
    $mdHash=(Get-FileHash $survivorPath).Hash
  }
  try {
    Event 'fixture' @{image=$pngHash;note=$noteHash;embedded=$embedded;trash=$trash}
    Enter-App 'prepare'
    Open-EditorFixture 1 $survivor
    if (!(Observe-Paint)) {throw 'fixture failed to display its marker'}
    Open-EditorFixture 0 'ABravo.md'
    Check-Focus $noteText
    Leave-App
    Check-Session "$survivor|ABravo.md" 1
    Check-Bytes $false
    Enter-App 'cold'
    Check-Session "$survivor|ABravo.md" 1
    Check-Focus $noteText
    $before=Color-Frame 'cold-before'
    if ($before -gt 0 -or (Trace) -match 'image (decoded|unavailable):') {throw 'cold ownership precondition failed'}
    Event 'cold' @{pid=$process.Id;pixels=$before;trace=(Trace)}
    if ($trash) { Remove-ByTrash } else { [Windows.Forms.SendKeys]::SendWait('^w') }
    Wait-ImageCondition {$s=Current; $s.tabs.Count -eq 1 -and $s.tabs[0] -ceq $survivor -and $s.active -eq 0} 'expected surviving tab'
    Check-Session $survivor 0
    Check-Bytes $trash
    $visible=Observe-Paint
    if (!$visible) {
      Event 'missing-presentation' @{pid=$process.Id;operation=$testcase}
      $issues+="$testcase presentation"
    } else {
      if ($embedded) { Check-Focus $source }
      else {
        if ([NativeSmoke]::GetForegroundWindow() -ne $mainWindow) {throw 'viewer foreground lost'}
        foreach ($show in $false,$true) {
          [Windows.Forms.SendKeys]::SendWait('^+l')
          Wait-ImageCondition {$s=Current;$s -and $s.sidebar_visible -eq $show} 'workspace focus command'
          Event 'sidebar' @{visible=$show}
        }
      }
    }
    Leave-App
    Check-Session $survivor 0
    Enter-App 'restart'
    if (!(Observe-Paint)) {throw 'unseeded survivor restart failed'}
    Check-Session $survivor 0
    Leave-App
    Check-Bytes $trash
    Event 'arm-complete' @{presented=$visible}
  } catch {
    $issues+="$testcase $($_.Exception.Message)"
    Event 'failure' @{message=$_.Exception.Message;detail=$_.ScriptStackTrace}
    try {[void](Color-Frame 'failure')}catch{}
  } finally {
    if($process -and !$process.HasExited){$process.Kill();$process.WaitForExit();$process.Dispose()}
    if(Test-Path $logDir){Copy-Item $logDir $resultDir.FullName -Recurse}
    if(Test-Path $session){Copy-Item $session $resultDir.FullName}
    Copy-Item $vault $resultDir.FullName -Recurse -Force
  }
}
Event 'complete' @{issues=$issues}
if ($issues.Count) {throw ($issues -join ' | ')}

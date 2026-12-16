$ErrorActionPreference='Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $PSVersionTable.PSVersion -lt [version]'7.4'){throw 'Only hosted disposable Windows'}
$pins=Get-Content review/packages.json -Raw|ConvertFrom-Json
Copy-Item v5 package -Recurse
$env:F4_LC_PACKAGE_SHA=$pins.v5.source
$env:F4_LC_PACKAGE_HASH=$pins.v5.exe
. "$PSScriptRoot/../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../scripts/audit/f4-interaction.ps1"
. "$PSScriptRoot/native.ps1"
$env:NXMD_DIAGNOSTICS='verbose'
$top=$results
$observer=Get-Process -Id $PID
$versions=@{}
foreach($name in 'gdi32','gdi32full','comdlg32','user32','shell32','shcore','explorerframe','dwmapi'){
  $p=Join-Path $env:SystemRoot "System32/$name.dll"
  if(Test-Path $p){$versions[$name]=(Get-Item $p).VersionInfo.FileVersion}
}
Event 'versions' @{windows=(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'|Select-Object CurrentBuild,UBR,DisplayVersion);components=$versions;driver=$env:GITHUB_SHA;observer=$PID;order=@('v5','v4','v4','v5')}
function Read-ProbeLog {return (Read-SmokeSnapshot $trace)}
function Get-ProbePoint([string]$stage){
  $app.Refresh()
  if($app.HasExited -or $app.Id -eq $PID){throw 'Exited or wrong PID'}
  $point=[ordered]@{
    stage=$stage;operation=$op;index=$index;role=$role
    tick=[Diagnostics.Stopwatch]::GetTimestamp();pid=$app.Id
    gdi=[B13Native]::GetGuiResources($app.Handle,0)
    user=[B13Native]::GetGuiResources($app.Handle,1)
    handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64
    observer=$PID;observer_gdi=[B13Native]::GetGuiResources($observer.Handle,0)
    foreground=[F4Window]::GetForegroundWindow().ToInt64()
  }
  $s=Read-ProbeLog
  $point.callbacks=[regex]::Matches($s,'dialog open-vault completed').Count
  $point.initial=[regex]::Matches($s,'catalog \d+ initial').Count
  $point.retired=[regex]::Matches($s,'catalog \d+ retired').Count
  if ($stage -in 'base','idle','settled','quiet'){
    $alt=Get-Process -Id $app.Id
    try {
      if($alt.StartTime -ne $app.StartTime -or $alt.Path -ine $exe){throw 'wrong process'}
      $point.alt_gdi=[B13Native]::GetGuiResources($alt.Handle,0)
      $point.alt_user=[B13Native]::GetGuiResources($alt.Handle,1)
    }finally{$alt.Dispose()}
  }
  Event 'point' $point
  if(!$point.gdi -or !$point.user -or $point.gdi -gt 1000 -or $point.handles -gt 3000){throw 'invalid counters or stop threshold'}
}
function Expected-Session {
  return ([ordered]@{version=$format;window=$null;carets=@();vault=@{current=$current;explorer=@()};recent=$recent;tabs=@();active=0;sidebar_width=256.0;sidebar_visible=$true}|ConvertTo-Json -Depth 7 -Compress)
}
function Verify-Probe([string]$stage){
  $observed=Read-SmokeSnapshot $session
  $want=Expected-Session
  Event 'session' @{stage=$stage;actual=$observed;expected=$want}
  if(!$observed -or ![Text.Json.Nodes.JsonNode]::DeepEquals([Text.Json.Nodes.JsonNode]::Parse($want),[Text.Json.Nodes.JsonNode]::Parse($observed))){throw "session $stage"}
  foreach($d in @($va,$vb)){
    if([Convert]::ToHexString([IO.File]::ReadAllBytes("$d/Probe.md")) -cne [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes("Ω $d")) -or (Get-ChildItem $d -Force|Measure-Object).Count -ne 1){throw 'fixture mutation'}
  }
  if((Test-Path "$profile/recovery-v1") -and @(Get-ChildItem "$profile/recovery-v1" -File -Recurse).Count){throw "unexpected draft or lease $stage"}
}
function Test-Catalog {
  $s=Read-ProbeLog
  return (([regex]::Matches($s,'catalog \d+ initial').Count -eq $epoch) -and ([regex]::Matches($s,'catalog \d+ retired').Count -eq ($epoch-1)) -and ($s -match "VaultId\($epoch\).*ready=true unreadable=0 rows=1 expanded=0"))
}
function Set-DialogLocation([IntPtr]$dlg,[string]$path){
  Key '^l'
  [Windows.Forms.Clipboard]::SetText($path);Key '^v';Key '{ENTER}'
  Start-Sleep -Milliseconds 800
  [Windows.Forms.Clipboard]::SetText('sentinel')
  Key '^l';Key '^a';Key '^c'
  Wait-Until {Test-ClipboardText $path} 'folder readback'
  Event 'requested-and-selected' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
  $btn=[NativeSmoke]::GetDlgItem($dlg,1)
  $text=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$text,256)
  if($text.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
  [B13Native]::Folder($dlg,$btn)
  [Windows.Forms.Clipboard]::SetText($path)
  Key '^a';Key '^v'
  Wait-Until {[B13Native]::FocusText($dlg) -ceq $path} 'Folder edit value'
  [Windows.Forms.Clipboard]::SetText('sentinel-folder')
  Key '^a';Key '^c'
  Wait-Until {Test-ClipboardText $path} 'absolute Folder field readback'
  Event 'folder' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
}
$roles=@('v5','v4','v4','v5')
for($n=0;$n -lt 4;$n++){
  $version=$roles[$n];$format=[int]$version.Substring(1)
  $role="$n-$version"
  $results=(mkdir "$top/$role").FullName
  Guard
  $appDir=Join-Path $root $role
  Copy-Item $version $appDir -Recurse
  $exe=Join-Path $appDir 'nxmd.exe'
  $profile=Join-Path $appDir 'data/profile'
  $session=Join-Path $profile 'session.json'
  $env:LOCALAPPDATA=(mkdir "$root/local-$role").FullName
  $va=(mkdir "$root/A-$role").FullName
  $vb=(mkdir "$root/B-$role").FullName
  foreach($d in @($va,$vb)){[IO.File]::WriteAllText("$d/Probe.md","Ω $d")}
  if((Get-FileHash $exe).Hash -ine $pins.$version.exe -or (Test-Path $profile)){throw 'archive or pre-existing data'}
  $app=$null;$trace=$null;$epoch=1;$index=0;$op='initial'
  $recent=@();$current=$va
  $ops=@('cancel','cancel','nav-cancel','same','switch','switch')
  if($n -ge 2){$ops=@('same','switch','switch','cancel','cancel','nav-cancel')}
  try {
    $app=Start-Process $exe -ArgumentList $va -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'main window'
    $h=$app.MainWindowHandle
    [void][F4Window]::SetForegroundWindow($h)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $h} 'foreground'
    $trace=(Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log").FullName
    Event 'identity' @{pid=$app.Id;exe=(Get-FileHash $exe).Hash;commit=$pins.$version.source;path=$app.Path;host=$env:ImageVersion;created=$app.StartTime.ToUniversalTime().ToString('o');hwnd=$h.ToInt64();qpf=[Diagnostics.Stopwatch]::Frequency}
    Wait-Until {Test-Catalog} 'ready'
    Start-Sleep -Milliseconds 1500
    Get-ProbePoint 'base'; Verify-Probe 'base'
    Start-Sleep -Milliseconds 1500
    Get-ProbePoint 'idle'
    foreach($op in $ops){
      $index++
      $other=if($current -eq $va){$vb}else{$va}
      $path=if($op -eq 'same'){$current}else{$other}
      $cancel=$op.EndsWith('cancel')
      $priorHash=Read-SmokeSnapshot $session -Hash
      Get-ProbePoint 'before'
      Key '^o'
      Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'picker'
      $dlg=[NativeSmoke]::Dialog($app.Id)
      [void][NativeSmoke]::SetForegroundWindow($dlg)
      Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
      Get-ProbePoint 'open'
      if($op -ne 'cancel'){
        Set-DialogLocation $dlg $path
        Get-ProbePoint 'navigated'
      }
      if($op -eq 'nav-cancel'){
        # Escape while editing Folder did not dismiss this dialog in 49746472179.
        $cancelButton=[NativeSmoke]::GetDlgItem($dlg,2)
        $label=[Text.StringBuilder]::new(256)
        [void][NativeSmoke]::GetWindowText($cancelButton,$label,256)
        if(!$cancelButton -or $label.ToString().Replace('&','') -cne 'Cancel'){throw 'unexpected Cancel control'}
        if(![F4Window]::PostMessage($cancelButton,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'cancel failed'}
      }
      elseif($cancel){Key '{ESC}'}
      else{
        $btn=[NativeSmoke]::GetDlgItem($dlg,1)
        if(![F4Window]::PostMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'confirmation failed'}
      }
      Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0} 'dialog closed'
      Get-ProbePoint 'dialog-gone'
      Wait-Until {[regex]::Matches((Read-ProbeLog),'dialog open-vault completed').Count -eq $index -and [F4Window]::GetForegroundWindow() -eq $h -and [NativeSmoke]::IsWindowEnabled($h)} 'callback'
      Get-ProbePoint 'callback'
      if(!$cancel){
        $current=$path
        $recent=@($current)+@($recent|Where-Object {$_ -ne $current})
        $epoch++
        Wait-Until {(Current).vault.current -eq $current -and (Current).recent[0] -eq $current} 'published'
        Get-ProbePoint 'publication-observed'
      }
      Wait-Until {Test-Catalog} 'catalog settled'
      Get-ProbePoint 'catalog'
      Start-Sleep -Milliseconds 1500
      Get-ProbePoint 'settled'
      Verify-Probe "$op-$index"
      if($cancel -and (Read-SmokeSnapshot $session -Hash) -cne $priorHash){throw 'changed session on cancel'}
    }
    Start-Sleep -Milliseconds 15000
    Get-ProbePoint 'quiet'
    Verify-Probe 'end'
    Close-App
    if([regex]::Matches((Read-ProbeLog),'catalog \d+ retired').Count -ne $epoch){throw 'missing retirement'}
    Verify-Probe 'closed'
    Event 'pass' $role
  }catch{
    Event 'failed' @{error=($_|Out-String);stack=$_.ScriptStackTrace}
    throw
  }finally{
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    if($trace){Copy-Item $trace $results}
  }
}

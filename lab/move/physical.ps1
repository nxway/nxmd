$ErrorActionPreference='Stop'
$parts=([IO.File]::ReadAllText("$PSScriptRoot/../caret/windows.ps1") -replace "`r","").Split("`nGuard`n")
if($parts.Count -ne 2){throw 'helper boundary'}
[IO.File]::WriteAllText("$PSScriptRoot/helpers.ps1",$parts[0])
. "$PSScriptRoot/helpers.ps1"
Add-Type -Path "$PSScriptRoot/Watch.cs"
Guard
$fixture='d83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636'
if($env:TEST_CASE -eq 'challenge'){
  $diag=Get-Content 'evidence/challenge.json' -Raw | ConvertFrom-Json
  if($diag.source -cne '250d7ba281ff57190ea2019ad688c30f5381baeb' -or $diag.driver -cne $env:GITHUB_SHA -or (Get-FileHash 'lab-install/C/nxmd.exe').Hash -ne $diag.sha256){throw 'source'}
  $packages.C.exe=$diag.sha256
  Event 'diagnostic-only' $diag
  Set-Location lab-install
}
function Snap($tag){
   $held=[MoveWatch]::Info($live)
   $files=[MoveWatch]::Tree($va)
   $record=@{name=$tag;dest=$dest;raw=[MoveWatch]::Raw($dest);tree=$files;held=$held;at=[DateTime]::UtcNow}
   if($session -and (Test-Path $session)){Copy-Item $session "$results/$tag.json" -Force}
   Event 'witness' $record
   if($app){
      Frame $tag
      Copy-Item "$appDir/data/logs/*.log" "$results/" -Force
   }
   if($held.Error -or $held.Sha -ne $fixture -or !@($files|Where-Object {$_.Sha -eq $fixture -and $_.Volume -eq $pre.Volume -and $_.Id -eq $pre.Id}).Count){throw "physical integrity gate $tag"}
}
Event 'environment' @{name=[Environment]::OSVersion.VersionString;ntfs=[IO.DriveInfo]::new($root.Substring(0,3)).DriveFormat;hostBuild=(Get-Item "$env:windir/System32/kernelbase.dll").VersionInfo.FileVersion;driver=$env:GITHUB_SHA}
if($env:TEST_CASE -eq 'physical'){
  foreach($n in 61,62,63){
    foreach($mode in 'zero','pad-Q','pad-question','nul-Q'){
      $tag="probe-$n-$mode"
      $va=(mkdir (Join-Path $root ([guid]::NewGuid().ToString('N').Substring(0,$n-56)))).FullName
      $dest=Join-Path $va 'Moved.md'
      if($dest.Length -ne $n){throw "$dest $n"}
      $src=Join-Path $va 'Beta.md'
      [IO.File]::WriteAllText($src,$beta)
      $live=[MoveWatch]::Open($src)
      $pre=[MoveWatch]::Info($live)
      try{
        Snap "$tag-before"
        Event $tag ([MoveWatch]::Probe($src,$dest,$mode))
      }finally{try{Snap "$tag-after"}finally{$live.Dispose()}}
    }
  }
}
function Exercise($build,$idx,$n,$mode){
  $tag="$build-$idx-$n-$mode"
  $label=("$build$idx"+"more").Substring(0,($n-58))
  if($build -eq 'C' -and $n -eq 62 -and $mode -eq 'raw'){$label='move'}
  $env:MOVE_CONTROL=$mode
  Seed $build $label
  $dest=Join-Path $va 'Moved.md'
  $src=Join-Path $va 'Beta.md'
  if($dest.Length -ne $n -or $betaPos -ne 12){throw "wrong dimensions $dest"}
  $live=[MoveWatch]::Open($src)
  $pre=[MoveWatch]::Info($live)
  try{
    Launch; Open-Tab 1;Set-Offset 5
    if($build -eq 'C'){Require-Offset 'Beta.md' $betaPos}else{Word 'X'}
    Snap "$tag-before"
    [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
    Start-Sleep -Milliseconds 200
    [NativeSmoke]::Click($app.MainWindowHandle,120,202)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'move dialog'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'move ready'
    Start-Sleep -Milliseconds 300
    Key '%n'; Key '^a';Key $dest
    Start-Sleep -Milliseconds 150
    Key '^a'
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^c'
    Wait-Until {Test-ClipboardText $dest} 'exact typed Move path'
    if(Test-Path $dest){throw 'preexisting destination'}
    Snap "$tag-dialog"
    $btn=[NativeSmoke]::GetDlgItem($dlg,1)
    if([B08Text]::Caption($btn).Replace('&','') -cne 'Save'){throw 'wrong move dialog'}
    [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and ((Log-Text) -match 'dialog operation failed' -or !(Test-Path $src))} 'physical outcome'
    if($mode -ne 'stale-editor'){Start-Sleep -Milliseconds 1300}
    $log=Log-Text
    if($mode -eq 'raw'){
        if(!(Test-Path $dest) -or $log -notmatch 'NATIVE_RESULT .*"result":1'){throw 'successful control'}
        Require-Offset 'Moved.md' $betaPos
    }else{
        if($log -notmatch 'dialog operation failed' -or (Current).tabs -contains 'Moved.md'){throw 'stale or disputed destination'}
        if($mode -in 'postcheck','prior-name'){
          if($log -notmatch 'injected loss' -or $log -notmatch 'NATIVE_RESULT .*"result":1' -or (Test-Path $src) -or !(Test-Path $dest)){throw 'not reached'}
          $draft=@(Get-ChildItem "$profile/recovery-v1" -File -Recurse -Filter draft.json)
          if($draft.Count -ne 1 -or (Get-Content $draft[0].FullName -Raw|ConvertFrom-Json).draft.text -cne $beta){throw 'draft'}
          $dsha=(Get-FileHash $draft[0].FullName).Hash
          Check-Lease (Split-Path -Parent $draft[0].FullName)
          Key '^s';Key '%{F4}'
          Wait-Until {(Log-Text) -match 'Window close blocked'} 'close veto'
          if($app.HasExited -or (Test-Path $src) -or (Get-FileHash $draft[0].FullName).Hash -cne $dsha){throw 'veto failed'}
          Copy-Item $draft[0].FullName "$results/$mode-draft.json"
          if($mode -eq 'prior-name'){
            # Deliberate external challenge only after the harness has proved the
            # actual name, identity and bytes independently of the failed observer.
            $pos=[MoveWatch]::Info($live)
            if($pos.Final -cne "\\?\$dest" -or $pos.Id -ne $pre.Id -or $pos.Sha -ne $fixture -or (Test-Path $src)){throw 'unsafe challenge preimage'}
            New-Item -ItemType HardLink -Path $src -Target $dest -ErrorAction Stop | Out-Null
            $other=[MoveWatch]::Open($src)
            try{
                $link=[MoveWatch]::Info($other)
                if($link.Id -ne $pre.Id -or $link.Sha -ne $fixture){throw 'wrong external actor'}
                Event 'external-link' $link
            }finally{$other.Dispose()}
            Key '{F5}'
            Wait-Until {(Log-Text) -match 'rows=3.*ready=true|ready=true.*rows=3'} 'both valid names visible'
            [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
            Start-Sleep -Milliseconds 200
            [NativeSmoke]::Click($app.MainWindowHandle,120,202)
            Wait-Until {([regex]::Matches([string](Log-Text),'APP_MOVE .*"phase":"before"')).Count -eq 2} 'second user command'
            Key '^s'
            if([NativeSmoke]::Dialog($app.Id) -ne 0 -or ([regex]::Matches([string](Log-Text),'NATIVE_INPUT')).Count -ne 1 -or (Get-FileHash $draft[0].FullName).Hash -cne $dsha -or (Current).tabs -contains 'Moved.md'){throw 'ownership restored after uncertainty'}
          }
        }elseif($mode -eq 'race'){
          if($log -notmatch 'NATIVE_RESULT .*"result":0' -or [IO.File]::ReadAllText($dest) -cne 'other app' -or !(Test-Path $src)){throw 'concurrent destination not preserved'}
        }elseif((Test-Path $dest) -or !(Test-Path $src) -or $log -match 'NATIVE_INPUT'){throw 'stale dispatch'}
    }
    Event 'observed' @{name=$tag;pid=$app.Id;atDestination=(Test-Path $dest);source=(Test-Path $src);failed=((Log-Text) -match 'dialog operation failed');session=(Current)}
  }catch{Event 'incomplete' @{name=$tag;error="$_";stack=$_.ScriptStackTrace};$script:errors++}
  finally{
    try{Snap "$tag-after"}finally{
      $live.Dispose()
      if($app -and !$app.HasExited){Stop-Exact}
    }
  }
}
$script:errors=0
$idx=0
foreach($mode in 'raw','postcheck','race','stale-editor','stale-vault','prior-name'){
  $idx++
  Exercise C $idx 62 $mode
}
if($errors){throw "$errors incomplete"}

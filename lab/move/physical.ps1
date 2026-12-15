$ErrorActionPreference='Stop'
$parts=([IO.File]::ReadAllText("$PSScriptRoot/../caret/windows.ps1") -replace "`r","").Split("`nGuard`n")
if($parts.Count -ne 2){throw 'helper boundary'}
[IO.File]::WriteAllText("$PSScriptRoot/helpers.ps1",$parts[0])
. "$PSScriptRoot/helpers.ps1"
Add-Type -Path "$PSScriptRoot/Watch.cs"
Guard
$fixture='d83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636'
if($env:TEST_CASE -eq 'trace'){
  foreach($v in 'C','M'){
    $type=if($v -eq 'C'){'candidate'}else{'baseline'}
    $expected=if($v -eq 'C'){$packages.C.source}else{'d51b2bb42e6d5e7c142ecb58083ae95bffaf204d'}
    $t=Get-Content "diagnostic/$type.json" -Raw|ConvertFrom-Json
    if($t.driver -cne '79fd65c6fc8e9d3c5023e6def2ddcc020368b379' -or $t.source -cne $expected -or (Get-FileHash "diagnostic/$type.diff").Hash -ne $t.diff -or (Get-FileHash "diagnostic/$type.exe").Hash -ne $t.sha256){throw 'bad trace identity'}
    New-Item -ItemType Directory "lab-install/$v" -Force | Out-Null
    Copy-Item "diagnostic/$type.exe" "lab-install/$v/nxmd.exe"
    $packages.$v.exe=$t.sha256
    Event 'instrumented-only' $t
  }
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
    Start-Sleep -Milliseconds 2400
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
foreach($build in 'M','C'){Exercise $build 1 62 raw}
foreach($build in 'C','M'){Exercise $build 2 61 raw}
foreach($build in 'M','C'){Exercise $build 3 63 raw}
if($env:TEST_CASE -eq 'trace'){
  foreach($build in 'C','M'){Exercise $build 4 62 guard; Exercise $build 5 62 terminated}
}
if($errors){throw "$errors incomplete"}

$ErrorActionPreference='Stop'
$parts=([IO.File]::ReadAllText("$PSScriptRoot/../caret/windows.ps1") -replace "`r","").Split("`nGuard`n")
if($parts.Count -ne 2){throw 'helper boundary'}
[IO.File]::WriteAllText("$PSScriptRoot/helpers.ps1",$parts[0])
. "$PSScriptRoot/helpers.ps1"
Add-Type -Path "$PSScriptRoot/Watch.cs"
Guard
$fixture='d83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636'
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
   if($held.Error -or $held.Sha -ne $wantedHash -or !@($files|Where-Object {$_.Sha -eq $wantedHash -and $_.Volume -eq $pre.Volume -and $_.Id -eq $pre.Id}).Count){throw "physical integrity gate $tag"}
}
Event 'environment' @{name=[Environment]::OSVersion.VersionString;ntfs=[IO.DriveInfo]::new($root.Substring(0,3)).DriveFormat;hostBuild=(Get-Item "$env:windir/System32/kernelbase.dll").VersionInfo.FileVersion;driver=$env:GITHUB_SHA}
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
  $wantedHash=$fixture
  $blocker=$null
  try{
    Launch; Open-Tab 1;Set-Offset 5
    if($build -eq 'C'){Require-Offset 'Beta.md' $betaPos}else{Word 'X'}
    if($mode -eq 'cross'){
       $null=mkdir "$va/資料"
       $dest=Join-Path $va '資料\試験 📚.md'
    }
    $rel=[IO.Path]::GetRelativePath($va,$dest)
    $success=$mode -in 'raw','cross'
    $oldKey=((Current).carets|Where-Object {$_.path -ceq 'Beta.md'}).file
    if(!$oldKey){throw 'original location not recorded'}
    Snap "$tag-before"
    [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
    Start-Sleep -Milliseconds 200
    [NativeSmoke]::Click($app.MainWindowHandle,120,202)
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'move dialog'
    $dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'move ready'
    Start-Sleep -Milliseconds 300
    Key '%n'; Key '^a'
    if($mode -eq 'cross'){[Windows.Forms.Clipboard]::SetText($dest);Key '^v'}else{Key $dest}
    Start-Sleep -Milliseconds 150
    Key '^a'
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^c'
    Wait-Until {Test-ClipboardText $dest} 'exact typed Move path'
    if(Test-Path $dest){throw 'preexisting destination'}
    Snap "$tag-dialog"
    $btn=[NativeSmoke]::GetDlgItem($dlg,1)
    if([B08Text]::Caption($btn).Replace('&','') -cne 'Save'){throw 'wrong move dialog'}
    switch($mode){
       'identical' {
          [IO.File]::Move($src,"$va/preserved.md")
          [IO.File]::WriteAllText($src,$beta)
          $copy=[MoveWatch]::Open($src)
          try{$comp=[MoveWatch]::Info($copy)}finally{$copy.Dispose()}
          if($comp.Id -eq $pre.Id -or $comp.Sha -ne $fixture){throw 'replacement not independent'}
       }
       'edit' {
          $foreign=$beta+'changed'
          [IO.File]::WriteAllText($src,$foreign)
          $wantedHash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($foreign)))
       }
       'exists' { [IO.File]::WriteAllText($dest,'other occupant') }
       'sharing' { $blocker=[IO.File]::Open($src,'Open','Read',[IO.FileShare]::ReadWrite) }
    }
    Snap "$tag-action"
    if($mode -eq 'cancel'){Key '{ESC}'}
    else{
        if(![F4Window]::PostMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'dispatch failed'}
        if($mode -eq 'exists'){
            Wait-Until {[NativeSmoke]::GetForegroundWindow() -ne $dlg} 'replace question or callback'
            $confirm=[NativeSmoke]::GetForegroundWindow()
            if($confirm -ne $app.MainWindowHandle){
                [uint32]$ownerPid=0
                [void][F4Window]::GetWindowThreadProcessId($confirm,[ref]$ownerPid)
                if($ownerPid -ne $app.Id){throw 'wrong owner'}
                Wait-Until {[B08Text]::Button($confirm,'Yes') -ne 0} 'confirm button'
                Frame "$tag-shell"
                [void][F4Window]::PostMessage([B08Text]::Button($confirm,'Yes'),0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
            }
        }
    }
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and (Log-Text) -match 'dialog Move completed'} 'dialog callback'
    if($success){
       Wait-Until {Test-Path $dest} 'moved file'
       Require-Offset $rel $betaPos
       $s=Current
       if($s.tabs.Count -ne 2 -or $s.tabs[0] -cne 'Alpha.md' -or $s.active -ne 1 -or $s.tabs[1] -cne $rel -or @($s.carets|Where-Object {$_.path -ceq 'Beta.md'}).Count -ne 0 -or ($s.carets|Where-Object {$_.path -ceq $rel}).file -cne $oldKey){throw 'moved caret identity or stale record'}
       if((Test-Path $src) -or (Log-Text) -match 'dialog operation failed'){throw 'Move failed'}
       $proof=[MoveWatch]::Info($live)
       if($proof.Final -cne "\\?\$dest" -or $proof.Id -cne $pre.Id -or $proof.Sha -ne $fixture){throw "unexpected final path $($proof.Final)"}
       Snap "$tag-committed"
       Word 'X'
       if($n -eq 62){
         Key '^%{LEFT}';Wait-Until {(Current).active -eq 0} 'history departure'
         Key '^%{RIGHT}';Wait-Until {(Current).active -eq 1} 'history return'
         Require-Offset $rel 12
         Word 'X'
       }
       Finish
       $stamp=(Get-FileHash $session).Hash
       Launch; Visible 1;Word 'X'
       Require-Offset $rel 12
       Event 'unseeded' @{name=$tag;preimage=$stamp;pid=$app.Id;session=(Current)}
    }else{
       if($mode -ne 'cancel'){Wait-Until {(Log-Text) -match 'dialog operation failed'} 'explicit refusal'}
       elseif((Log-Text) -match 'dialog operation failed'){throw 'failed cancellation'}
       if(!(Test-Path $src) -or ((Current).tabs -join ',') -cne 'Alpha.md,Beta.md' -or (Current).active -ne 1 -or !(At-Offset 'Beta.md' 12)){throw 'refusal changed identity'}
       if($mode -eq 'exists'){
         if([IO.File]::ReadAllText($dest) -cne 'other occupant'){throw 'lost occupant'}
       }elseif(Test-Path $dest){throw 'unexpected destination'}
       if($mode -eq 'identical' -and (Get-FileHash $src).Hash -ne $fixture){throw 'replacement changed'}
       Word 'X'
    }
    if([IO.File]::ReadAllText("$va/Alpha.md") -cne $alpha -or @(Get-ChildItem "$profile/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue).Count){throw 'other document or draft changed'}
    Snap "$tag-verified"
    Finish
    Event 'pass' $tag
  }catch{Event 'incomplete' @{name=$tag;error="$_";stack=$_.ScriptStackTrace};$script:errors++}
  finally{
    try{Snap "$tag-after"}finally{
      if($blocker){$blocker.Dispose()}
      $live.Dispose()
      if($app -and !$app.HasExited){Stop-Exact}
    }
  }
}
$script:errors=0
$idx=0
if($env:TEST_CASE -eq 'edges'){
  foreach($n in 61,62,63){$idx++;Exercise C $idx $n raw}
  Exercise C 4 62 cross
}else{
  foreach($mode in 'identical','edit','sharing','exists','cancel'){$idx++;Exercise C $idx 62 $mode}
}
if($errors){throw "$errors incomplete"}

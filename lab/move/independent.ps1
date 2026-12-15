# Validation-only native challenge. Reuse tested driver functions without its workload.
$ErrorActionPreference='Stop'
$prev=Join-Path $PSScriptRoot '../caret/windows.ps1'
if((git hash-object --path=lab/caret/windows.ps1 $prev) -cne '65bbd41fc11e1041a8adba87c0bf5fe1439e1534'){throw 'Reviewer driver mismatch'}
$intro=([IO.File]::ReadAllText($prev) -split '(?m)^Guard\r?$',2)[0]
if(!$intro.Contains('function Launch {') -or !$intro.Contains("if(`$build -eq 'C')")){throw 'driver setup boundary'}
$intro=$intro.Replace("if(`$build -eq 'C')","if(`$build -in 'C','R')")
[IO.File]::WriteAllText("$PSScriptRoot/_retained.ps1",$intro)
. "$PSScriptRoot/_retained.ps1"
Add-Type -Path "$PSScriptRoot/Watch.cs"
Add-Type -Path "$PSScriptRoot/Independent.cs"
Guard
$fixtureHex=[Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes($beta))
if([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Convert]::FromHexString($fixtureHex))) -ne 'd83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636'){throw 'fixture mismatch'}
if($betaPos -ne 12 -or [IO.DriveInfo]::new($root.Substring(0,3)).DriveFormat -ne 'NTFS'){throw 'NTFS and offset precondition'}
Event 'environment' @{image=$env:ImageVersion;kernelbase=(Get-Item "$env:SystemRoot/System32/kernelbase.dll").VersionInfo.FileVersion;driver=$env:GITHUB_SHA;run=$env:GITHUB_RUN_ID;version=[Environment]::OSVersion.Version.ToString();dotnet=[Environment]::Version.ToString();powershell=$PSVersionTable.PSVersion.ToString();source_hex=$fixtureHex;offset=$betaPos}
function Observe([string]$name){
    $snap=@{entry=$name;role=$role;case=$test;request=$target;units=[MoveWatch]::Raw($target);tree=[MoveWatch]::Tree($va)}
    if($src){$snap.handle=[MoveWatch]::Info($src)}
    if($role -ne 'mechanism'){
        try{$snap.session=Current}catch{$snap.sessionError=$_.Exception.Message}
        if($app){$snap.pid=$app.Id}
        $snap.recovery=@(Get-ChildItem "$profile/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue|ForEach-Object{(Get-FileHash $_.FullName).Hash})
    }
    Event 'witness' $snap
    return $snap
}
function RequireIdentity($before,$after){
    if($before.Error -or $after.Error -or !$before.Id -or !$before.Volume -or !$before.Sha -or $before.BytesHex -cne $fixtureHex -or $after.BytesHex -cne $fixtureHex -or $before.Id -cne $after.Id -or $before.Volume -cne $after.Volume -or $before.Sha -cne $after.Sha){throw 'STOP - identity, bytes or complete witness violated'}
}
function RequireName($snap,[string]$path){
    $onDisk=@($snap.tree | Where-Object {$_.Name -ceq $path})
    if($onDisk.Count -ne 1 -or $snap.handle.Final -cne "\\?\$path"){throw "Final name disagrees with $path"}
    RequireIdentity $snap.handle $onDisk[0]
}
function Expected([string]$name){
    $r=Current
    if($r.tabs.Count -ne 2 -or $r.tabs[0] -cne 'Alpha.md' -or $r.active -ne 1 -or $r.tabs[1] -cne $name -or $r.vault.current -cne $va){throw 'Unexpected active document'}
    $mark=@($r.carets|Where-Object {$_.path -ceq $name})
    if($mark.Count -ne 1 -or $mark[0].offset -ne 12 -or !$mark[0].file -or $mark[0].sha256 -ne $old.handle.Sha){throw 'Caret witness differs'}
    if($name -cne 'Beta.md' -and @($r.carets|Where-Object {$_.path -ceq 'Beta.md'}).Count){throw 'Old caret key survived'}
    if($mark[0].file -cne @($old.session.carets|Where-Object {$_.path -ceq 'Beta.md'})[0].file){throw 'Caret identity changed'}
}
function Require-Selection([string]$why) {
    # The earlier observer attempted to open a shared clipboard as soon as
    # SendWait returned. Gate that read on the sequence before reading content.
    [Windows.Forms.Clipboard]::SetText('sentinel')
    $prior=[EditWitness]::GetClipboardSequenceNumber()
    Key '^a'
    Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [EditWitness]::Inspect($dlg,$target)} 'native filename Edit selection exact'
    $field=[EditWitness]::Inspect($dlg,$target)
    if(!$field){throw 'filename state changed'}
    Key '^c'
    Wait-Until {[EditWitness]::GetClipboardSequenceNumber() -ne $prior -and (Test-ClipboardText $target)} $why
    Event 'edit-witness' @{field=$field;before=$prior;after=[EditWitness]::GetClipboardSequenceNumber();copy=[Windows.Forms.Clipboard]::GetText()}
}
# Same requested destination, equal-sized name and public API input length.
# The ONLY changed byte in each pair is a bounded first code unit after the counted name.
if($env:REVIEW_BUILD -eq 'mechanism'){
$role='mechanism'
$vc=Join-Path $root 'p'
$va=(mkdir ($vc+('x'*(53-$vc.Length)))).FullName
$target="$va\Moved.md"
if($target.Length -ne 62){throw 'Wrong path length'}
foreach($plusTwo in $false,$true){
 foreach($nul in $false,$true){
    $test="guard-$nul-$plusTwo"
    $source="$va\Beta.md"
    [IO.File]::WriteAllText($source,$beta)
    $src=[MoveWatch]::Open($source)
    try{
       $old=Observe 'before'
       $result=[CountControl]::Probe($source,$target,$nul,$plusTwo)
       Event 'call' $result
       $current=Observe 'after'
       RequireIdentity $old.handle $current.handle
       if(!$result.ok){throw "Probe refused $($result.error)"}
       $resolved=if($nul){$target}else{"${target}TZ"}
       RequireName $current $resolved
       # Distinct output fixture per control after reading the complete result.
       $src.Dispose(); $src=$null
       [IO.File]::Move($resolved,(Join-Path $va "$test.retained"))
    } finally {
       if($src){[void](Observe 'interrupted');$src.Dispose();$src=$null}
    }
 }
}
} else {
# Packaged Ctrl+Home → five Right, typed Move path read back, Explorer and session,
# then independent, unseeded restart. Test failure modes in separate profiles.
$role=$env:REVIEW_BUILD
if($role -notin 'C','R'){throw 'role'}
$tests=if($role -eq 'R'){@('cross','cancel','replace','share')}else{@('move')}
foreach($test in $tests){
    $label=$test.Substring(0,4)
    if($test -eq 'move'){$label='move'}
    $src=$null;$held=$null;$old=$null
    Seed $role $label
    $source="$va\Beta.md"
    $dest=if($test -eq 'cross'){'folder\移動🙂.md'}else{'Moved.md'}
    $target="$va\$dest"
    if($test -eq 'move' -and $target.Length -ne 62){throw "Wrong length $($target.Length)"}
    $src=[MoveWatch]::Open($source)
    try{
       [void](Observe 'setup')
       Launch
       Open-Tab 1
       Set-Offset 5
       Require-Offset 'Beta.md' 12
       $old=Observe 'before'
       RequireName $old $source
       Expected 'Beta.md'
       [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
       Start-Sleep -Milliseconds 200
       [NativeSmoke]::Click($app.MainWindowHandle,120,202)
       Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'Move dialog'
       $dlg=[NativeSmoke]::Dialog($app.Id)
       [void][NativeSmoke]::SetForegroundWindow($dlg)
       Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'interactive picker'
       Start-Sleep -Milliseconds 300
       if($test -eq 'cross'){New-Item -ItemType Directory -Path "$va/folder"|Out-Null}
       if($test -eq 'replace'){
           [IO.File]::Move($source,"$va\original.version")
           [IO.File]::WriteAllText($source,$beta)
       }
       if($test -eq 'share'){
           $held=[IO.File]::Open($source,'Open','Read','Read')
       }
       Key '%n';Key '^a'
       if($test -eq 'cross'){[Windows.Forms.Clipboard]::SetText($target);Key '^v'}
       else{Key $target}
       Start-Sleep -Milliseconds 150
       Require-Selection 'exact typed Move path'
       $pre=Observe 'before-picker-completion'
       RequireIdentity $old.handle $pre.handle
       if(Test-Path -LiteralPath $target){throw 'destination already exists'}
       if($test -eq 'replace'){
           $alternate=@($pre.tree|Where-Object {$_.Name -ceq $source})
           if($alternate.Count -ne 1 -or $alternate[0].Id -ceq $old.handle.Id -or $alternate[0].BytesHex -cne $fixtureHex){throw 'replacement witness'}
       }
       Frame "$test-confirm"
       $button=[NativeSmoke]::GetDlgItem($dlg,1)
       if([B08Text]::Caption($button).Replace('&','') -cne 'Save'){throw 'wrong dialog'}
       if($test -eq 'cancel'){Key '{ESC}'}
       else{[void][NativeSmoke]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)}
       Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and (Log-Text) -match 'dialog Move completed'} 'authenticated callback'
       if($test -ne 'cancel'){
           Wait-Until {(Log-Text) -match 'dialog operation failed' -or (Current).tabs[1] -ceq $dest} 'failure or retarget'
       }
       if($held){$held.Dispose();$held=$null}
       $out=Observe 'after'
       RequireIdentity $old.handle $out.handle
       Frame "$test-after"
       if($out.recovery.Count -or (Get-FileHash "$va/Alpha.md").Hash -ne @($old.tree|Where-Object {$_.Name -ceq "$va\Alpha.md"})[0].Sha){throw 'recovery or other note changed'}
       $failed=(Log-Text) -match 'dialog operation failed'
       if($role -eq 'C'){
           # Classify old symptoms without requiring a particular allocator tail.
           if(!$out.handle.Final.StartsWith("\\?\$va\",[StringComparison]::Ordinal)){throw 'STOP - old path containment'}
           $actual=$out.handle.Final.Substring(4)
           RequireName $out $actual
           Event 'original' @{actual=$actual;scope=$role;failed=$failed;requested=$target;retargeted=((Current).tabs[1] -ceq $dest)}
           Finish
           continue
       }
       if($test -in 'share','cancel','replace'){
           if($failed -ne ($test -ne 'cancel') -or (Test-Path -LiteralPath $target)){throw 'unsafe refusal'}
           if($test -eq 'replace'){
               RequireName $out "$va\original.version"
               $now=@($out.tree|Where-Object {$_.Name -ceq $source})
               if($now.Count -ne 1 -or $now[0].Id -cne $alternate[0].Id -or $now[0].BytesHex -cne $fixtureHex){throw 'replacement changed'}
           }else{RequireName $out $source}
           Expected 'Beta.md'
           if($test -eq 'replace'){
               # Only after a definite refusal. Preserve both originals throughout.
               if(!(Log-Text).Contains('Source file was replaced while choosing the destination')){throw 'Wrong refusal reason'}
               [IO.File]::Move($source,"$va\other.version")
               [IO.File]::Move("$va\original.version",$source)
               $back=Observe 'before-retry'
               RequireIdentity $old.handle $back.handle
               RequireName $back $source
               Expected 'Beta.md'
               [NativeSmoke]::RightClick($app.MainWindowHandle,80,149)
               Start-Sleep -Milliseconds 200
               [NativeSmoke]::Click($app.MainWindowHandle,120,202)
               Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'fresh Move dialog'
               $dlg=[NativeSmoke]::Dialog($app.Id)
               [void][NativeSmoke]::SetForegroundWindow($dlg)
               Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $dlg -and [NativeSmoke]::GetDlgItem($dlg,1) -ne 0} 'interactive picker after restoration'
               Start-Sleep -Milliseconds 300
               Key '%n';Key '^a';Key $target
               Start-Sleep -Milliseconds 150
               Require-Selection 'exact typed Move path on a deliberate retry'
               if(Test-Path -LiteralPath $target){throw 'destination already exists on retry'}
               $button=[NativeSmoke]::GetDlgItem($dlg,1)
               if([B08Text]::Caption($button).Replace('&','') -cne 'Save'){throw 'wrong dialog on retry'}
               [void][NativeSmoke]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
               Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [regex]::Matches((Log-Text),'dialog Move completed').Count -eq 2 -and (Current).tabs[1] -ceq $dest} 'deliberate retry after restoration'
               $verified=Observe 'after-retry'
               RequireIdentity $old.handle $verified.handle
               RequireName $verified $target
               Require-Offset $dest 12
               Expected $dest
               $preserved=@($verified.tree|Where-Object {$_.Name -ceq "$va\other.version"})
               if($preserved.Count -ne 1 -or (Test-Path -LiteralPath $source)){throw 'competing version retention'}
               RequireIdentity $alternate[0] $preserved[0]
               Frame 'retry'
               Event 'deliberate-retry' $dest
           }
           Finish
       }else{
           if($failed -or (Test-Path -LiteralPath $source)){throw 'Move failed'}
           RequireName $out $target
           Require-Offset $dest 12
           Expected $dest
           Finish
           $sBefore=(Get-FileHash $session).Hash
           [void](Observe 'published')
           Launch
           Visible 1
           Expected $dest
           Word 'X'
           Event 'restart-at-X' @{sessionBefore=$sBefore;case=$test}
           Frame "$test-restarted"
           Finish
       }
       $last=Observe 'closed'
       RequireIdentity $old.handle $last.handle
       if($last.recovery.Count){throw 'draft appeared on close'}
       Event 'accepted-control' $test
    }catch{
       Event 'failure' ($_|Out-String)
       try{Event 'observer-error' @{value=[Windows.Forms.Clipboard]::GetText();seq=[EditWitness]::GetClipboardSequenceNumber();selection=[EditWitness]::Inspect($dlg,$target)}}catch{}
       Frame "$test-failed"
       throw
    }finally{
       if($held){$held.Dispose()}
       try{[void](Observe 'finally')}finally{
          if($src){$src.Dispose();$src=$null}
          if($app -and !$app.HasExited){$app.Kill(); $app.WaitForExit()}
          if(Test-Path "$appDir/data/logs"){Copy-Item "$appDir/data/logs/*" $results -Force}
          if(Test-Path $session){Copy-Item $session "$results/$test-session.json"}
       }
    }
}
}
Event 'finished' $env:REVIEW_BUILD

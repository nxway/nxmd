param([int]$Mode,[switch]$SwitchCase)
. "$PSScriptRoot/../f4-lab.ps1"
. "$PSScriptRoot/../f4-interaction.ps1"
$v=(New-Item -Type Directory (Join-Path $root 'old-vault')).FullName
$newVault=(New-Item -Type Directory (Join-Path $root 'requested-vault')).FullName
[IO.File]::WriteAllText("$v/00.md",'neutral')
[IO.File]::WriteAllText("$v/01.md",'second note.')
[IO.File]::WriteAllText("$newVault/00.md",'requested vault note')
$slot=(New-Item -Type Directory (Join-Path $profile 'recovery-v1/doc-b08') -Force).FullName
[IO.File]::WriteAllBytes("$slot/lease",[byte[]]@())
$draft='untouched recovery Ω'
$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($draft))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='00.md';generation=17;baseline=(Get-FileHash "$v/00.md").Hash.ToLowerInvariant();text=$draft;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$hash} | ConvertTo-Json -Depth 6 | Set-Content "$slot/draft.json" -Encoding utf8NoBOM
$files=@("$v/00.md","$v/01.md","$newVault/00.md","$slot/draft.json")
function Manifest { ($files | ForEach-Object {(Get-FileHash -LiteralPath $_).Hash}) -join '/' }
function Snapshot([string]$tag) {
 # Quiescent evidence copy outside the action, never used to poll an in-flight write.
 [IO.File]::WriteAllBytes("$results/$tag.json",[IO.File]::ReadAllBytes($session))
 Event $tag @{bytes=(Get-Item "$results/$tag.json").Length;hash=(Get-FileHash "$results/$tag.json").Hash;manifest=(Manifest)}
}
function Open-First([string]$vault) {
 # HWND and on-disk session can precede publication of the asynchronous catalog.
 Wait-Until {
  $pt=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,54,112)
  $bmp=[Drawing.Bitmap]::new(76,16);$g=[Drawing.Graphics]::FromImage($bmp)
  try {
   $g.CopyFromScreen($pt[0],$pt[1],0,0,$bmp.Size);$n=0
   for($y=0;$y -lt 16;$y++){for($x=0;$x -lt 76;$x++){if($bmp.GetPixel($x,$y).G -gt 130){$n++}}}
   return $n -gt 18
  }finally{$g.Dispose();$bmp.Dispose()}
 } 'first catalog row painted'
 Click-Row 0 '00.md'
 Copy-All ([IO.File]::ReadAllText("$vault/00.md"))
}
$leaseHash=(Get-FileHash "$slot/lease").Hash
$initial=Manifest
$held=$null
try{
 Open-App $v @('00.md','01.md') 1
 Copy-All 'second note.'
 Snapshot before
 Event 'access' @{file=(Get-Acl $session).Sddl;directory=(Get-Acl $profile).Sddl;attributes=(Get-Item $session).Attributes.ToString();observer=$PID;app=$app.Id;mode=$Mode}
 if($Mode -eq 5){
  # Bound the unforced historical observer test. Stop at the first discrepancy.
  $old=$v
  for($j=1;$j -le 40;$j++){
   $dest=if($old -eq $v){$newVault}else{$v}
   Snapshot "natural-before-$j"
   try{Switch-Vault $dest}
   catch{
    if($_.Exception.Message -cne '15 s watchdog: switch persisted'){throw}
    Snapshot natural_denied
    if((Get-FileHash "$results/natural-before-$j.json").Hash -ne (Get-FileHash "$results/natural_denied.json").Hash){throw 'Mismatch other than retained session'}
    $oldState=Current
    $app.Kill();$app.WaitForExit();$script:app=$null
    Start-RetainedSession $old $oldState.tabs $oldState.active 'natural-denial' 1
    Event 'unforced-denial' @{cycle=$j;prior=$old;requested=$dest}
    break
   }
   Open-First $dest
   Event 'unforced-confirmation' $j
   $old=$dest
  }
  Close-App
  if((Manifest) -cne $initial -or (Get-FileHash "$slot/lease").Hash -ne $leaseHash){throw 'Natural observer control changed fixture bytes'}
  Event 'natural-complete' $j
  return
 }
 if($Mode -in 1,2,3,4){
  $share=if($Mode -eq 1){[IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete}else{[IO.FileShare]::ReadWrite}
  $held=[IO.File]::Open($session,'Open','Read',$share)
  Event 'hold' @{share=$share.ToString();handle=$held.SafeFileHandle.DangerousGetHandle().ToInt64()}
  if($Mode -eq 3){$held.Dispose();$held=$null;Event 'release-before' $true}
 }
 if($SwitchCase){
  try{Switch-Vault $newVault}
  catch{if($_.Exception.Message -cne '15 s watchdog: switch persisted'){throw};Event 'original-persistence-deadline-missed' $_.Exception.Message}
 }else{
  Key '^w'
  Copy-All 'neutral'
 }
 Snapshot after
 if($held -and $Mode -ne 4){$held.Dispose();$held=$null;Event 'release-after' $true}
 # Preserve the frozen 15 s deadline above. This second quiet window checks
 # spontaneous retry without another UI action and is never a successful receipt.
 Start-Sleep -Seconds 16
 Snapshot quiet
 $state=Current
 $stale=$state.tabs.Count -eq 2 -and $state.active -eq 1 -and $state.vault -eq [NativeSmoke]::LongPath($v)
 $expectedNew=if($SwitchCase){$state.vault -eq [NativeSmoke]::LongPath($newVault) -and $state.tabs.Count -eq 0}else{$state.tabs.Count -eq 1 -and $state.active -eq 0 -and $state.tabs[0] -ceq '00.md'}
 if(!$stale -and !$expectedNew){throw 'Unexpected session content'}
 if($stale -and ((Get-FileHash "$results/before.json").Hash -ne (Get-FileHash "$results/quiet.json").Hash)){throw 'Stale snapshot differs from original bytes'}
 if($Mode -in 0,3 -and !$expectedNew){throw 'Writable/released-before control failed'}
 if($Mode -in 2,4 -and !$stale){throw 'Historical no-delete denial was not reproduced'}
 if($Mode -eq 4){Close-App;$held.Dispose();$held=$null;Event 'release-after-orderly-close' $true}
 else{$app.Kill();$app.WaitForExit();$script:app=$null}
 Snapshot before_restart
 $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
 Wait-Until {$app.Refresh();$app.MainWindowHandle -ne 0} 'unseeded restart'
 [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
 Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
 Snapshot restart
 if($stale){Copy-All 'second note.'}elseif(!$SwitchCase){Copy-All 'neutral'}else{Open-First $newVault}
 Event 'restart-bytes-verified' @{restoredOld=$stale;pid=$app.Id}
 if($stale){
  if($SwitchCase){Switch-Vault $newVault;Open-First $newVault}
  else{Close-Tab;Copy-All 'neutral'}
  Snapshot writable_again
 }
 Close-App
 if((Get-FileHash "$slot/lease").Hash -ne $leaseHash){throw 'Retired fixture lease bytes changed'}
 if((Manifest) -cne $initial){throw 'Note, lease or draft changed'}
 Event 'complete' @{manifest=$initial;old=$stale}
}finally{
 if($held){$held.Dispose()}
 if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
 Capture-Lab
}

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
$leaseHash=(Get-FileHash "$slot/lease").Hash
$initial=Manifest
$held=$null
try{
 Open-App $v @('00.md','01.md') 1
 Copy-All 'second note.'
 Snapshot before
 Event 'access' @{file=(Get-Acl $session).Sddl;directory=(Get-Acl $profile).Sddl;attributes=(Get-Item $session).Attributes.ToString();observer=$PID;app=$app.Id;mode=$Mode}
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
 if($stale){Copy-All 'second note.'}elseif(!$SwitchCase){Copy-All 'neutral'}else{Click-Row 0 '00.md';Copy-All 'requested vault note'}
 Event 'restart-bytes-verified' @{restoredOld=$stale;pid=$app.Id}
 if($stale){
  if($SwitchCase){Switch-Vault $newVault;Click-Row 0 '00.md';Copy-All 'requested vault note'}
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

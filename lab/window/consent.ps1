# This case uses two separately created profiles. Restart requests after
# successful upgrade have no CLI path and do not install a test state.
$original=([ordered]@{vault=$va;recent=@($va);tabs=@();active=0;sidebar_width=256.0;sidebar_visible=$true}|ConvertTo-Json -Depth 4)
[IO.File]::WriteAllText($session,$original)
$v1=Join-Path $profile 'session.v1.backup.json'
$origHash=(Get-FileHash $session).Hash
Start-Tree 'legacy'
Wait-Tree 2 0
Move-Main 2
Touch-Row 0 3
Upgrade-UI 'Cancel'
if((Test-Path $v1) -or (Get-FileHash $session).Hash -cne $origHash){throw 'legacy rewritten on cancel'}
Upgrade-UI 'Upgrade workspace'
Wait-Until { (Current).version -eq 3 } 'explicit migration'
if([IO.File]::ReadAllText($v1) -cne $original -or (Get-FileHash $v1).Hash -cne $origHash){throw 'wrong v1 backup'}
Move-Main 4
Exit-Main
Paths (Verify-Session 4) $va 'Parent'
Start-Tree 'restart'
Wait-Tree 3 1
Verify-Normal 4 'v1 to v3'
Exit-Main
Copy-Item "$appDir/data" "$results/v1" -Recurse

# Build a real v2 session with the archived Explorer. Keep the two PEs
# side by side in this disposable folder and explicitly log the change.
$appDir=(mkdir "$root/test-v2").FullName
$profile=(New-Item -ItemType Directory -Force "$appDir/data/profile").FullName
$session=Join-Path $profile session.json
$exe=(Copy-Item package/nxmd.exe $appDir -PassThru).FullName
$expExe=(Copy-Item explorer/nxmd.exe "$appDir/Explorer-v2.exe" -PassThru).FullName
if((Get-FileHash $expExe).Hash -ne '211675450418a62be1264993c5e4cb20a6d106bd19fb9b065cecae9cdcee50f0'){throw 'V2 archive provenance'}
$script:app=Start-Process $expExe -ArgumentList $va -WorkingDirectory $root -PassThru
$script:trace=$null
Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'real v2 reader'
[void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'v2 foreground'
Event 'real-v2' @{pid=$app.Id;sha=(Get-FileHash $expExe).Hash}
Wait-Tree 2 0
Touch-Row 0 3
Exit-Main
$state=Current
if($state.version -ne 2){throw 'missing real v2 preimage'}
Paths $state $va 'Parent'
$identity=$state.vault.explorer[0].identity
$v1=Join-Path $profile 'session.v1.backup.json'
$v2=Join-Path $profile 'session.v2.backup.json'
[IO.File]::WriteAllText($v1,$original)
# Inert whitespace is an audit witness for accidental normalization.
[IO.File]::AppendAllText($session,([Environment]::NewLine+'  '))
Copy-Item $session "$results/preimage-v2.json"
$expHash=(Get-FileHash $session).Hash
Start-Tree 'v2 input'
Wait-Tree 3 1
Move-Main 2
Upgrade-UI 'Cancel'
if((Test-Path $v2) -or (Get-FileHash $session).Hash -cne $expHash){throw 'v2 changed without consent'}
Upgrade-UI 'Upgrade workspace'
Wait-Until { (Current).version -eq 3 } 'explicit v2 migration'
Move-Main 5
Exit-Main
$state=Verify-Session 5
if($state.vault.explorer[0].identity -cne $identity){throw 'v2 vault identity changed'}
Paths $state $va 'Parent'
Start-Tree 'v2 to v3 restart'
Wait-Tree 3 1
Verify-Normal 5 'v2 to v3'
Exit-Main
if((Get-FileHash $v2).Hash -cne $expHash -or (Get-FileHash $v1).Hash -cne $origHash){throw 'lost prior backup'}
Event 'backup' @{legacy=$origHash;explorer=$expHash}
Copy-Item $v1,$v2 $results

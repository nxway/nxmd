# Run inside the standard smoke driver's disposable installation after startup.
$destination = New-Item -ItemType Directory (Join-Path $root 'Selected Vault')
$unique = 'Independent picker ' + [Guid]::NewGuid().ToString()
$filename = 'Smoke.md'
[IO.File]::WriteAllText((Join-Path $destination $filename), $unique)
Open-Dialog '^o'
Select-Path $destination.FullName $true
$callbackLog = Get-ChildItem $logDir -Filter "*-$($process.Id).log"
Copy-Item $callbackLog.FullName (Join-Path $resultDir 'before-close-dialog.log')
Open-EditorFixture 0 $filename
[Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
Assert-EditorText $unique
$first = $process.Id
if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000)) { throw 'Close before restart failed' }
$closed = Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
$process = Start-Process $exe -PassThru
Wait-ImageCondition { $process.Refresh(); $process.MainWindowHandle -ne 0 } 'Restart window missing'
$mainWindow = $process.MainWindowHandle
Wait-SmokeForeground $mainWindow
Wait-ImageCondition { (Active-ImagePath) -eq $filename } 'Restart tab missing'
[Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
Assert-EditorText $unique
$reopened = Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
@{requested=$destination.FullName; firstPid=$first; restartedPid=$process.Id; closed=$closed; reopened=$reopened; copied=[Windows.Forms.Clipboard]::GetText(); expected=$unique} |
    ConvertTo-Json -Depth 6 | Set-Content (Join-Path $resultDir 'restart.json')
if ($first -eq $process.Id -or $closed.vault -ine $destination.FullName -or $reopened.vault -ine $destination.FullName -or $closed.tabs[$closed.active] -cne $filename) { throw 'Wrong persisted or restarted document' }

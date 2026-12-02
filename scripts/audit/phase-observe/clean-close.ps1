$ErrorActionPreference='Stop'
$env:F4_EVIDENCE_DIRECTORY='clean-close'
. "$PSScriptRoot/prepare.ps1"
. $lab
. "$tmp/audit/f4-interaction.ps1"
$v=(New-Item -Type Directory (Join-Path $root 'notes')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
[IO.File]::WriteAllText((Join-Path $v '01.md'),'second note.')
try{
 foreach($atExit in @($false,$true)){
  Open-App $v @('00.md','01.md') 1;Copy-All 'second note.'
  $h=[IO.File]::Open($session,'Open','Read','ReadWrite')
  try{
   Key '^w'; Copy-All 'neutral'
   Event 'stale-after-close' (Current)
   if(!$atExit){$h.Dispose()}
   Close-App
  }finally{$h.Dispose()}
  # No session seeding during restart.
  $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
  Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'restart window'
  [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
  Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart foreground'
  $expected=if($atExit){'second note.'}else{'neutral'}
  Copy-All $expected
  Event 'restart-verified' @{deny_until_exit=$atExit;active=$expected;session=(Current)}
  Close-App
 }
}finally{if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()};Capture-Lab}

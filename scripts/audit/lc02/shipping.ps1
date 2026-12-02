# The UI oracle is the existing Switch-Vault, including its combined focus condition.
. "$PSScriptRoot/../f4-lab.ps1"
. "$PSScriptRoot/../f4-interaction.ps1"
. "$PSScriptRoot/../../windows-portable-procmon.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'A')).FullName
$b=(New-Item -ItemType Directory (Join-Path $root 'B')).FullName
[IO.File]::WriteAllText((Join-Path $v 'a.md'),'original')
[IO.File]::WriteAllText((Join-Path $b 'b.md'),'selected')
try{
 $env:NXMD_DIAGNOSTICS='verbose'
 Open-App $v @('a.md')
 $primary=$app.MainWindowHandle
 Copy-All 'original'
 $monitor=Start-PortableMonitor $root $results "$PSScriptRoot/nxmd-sxs.pmc"
 if(!$monitor){throw 'Capture unavailable'}
 try{
  [void][NativeSmoke]::SetForegroundWindow($primary)
  Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $primary} 'shipping trace focus after starting monitor'
  # This stack capture issues the next request only after the host callback.
  # The original rapid observer and all its failed receipts remain separate.
  function Confirm-Callback([int]$expected){
   Wait-Until {
    $count=@(Get-ChildItem "$appDir/data/logs" -Filter '*.log' | Select-String -SimpleMatch 'dialog open-vault completed').Count
    $count -eq $expected
   } 'host picker callback'
  }
  $ordinal=0
  foreach($i in 1..4){
   Switch-Vault $b;Confirm-Callback (++$ordinal)
   Switch-Vault $v;Confirm-Callback (++$ordinal)
   Switch-Vault $v -cancel;Confirm-Callback (++$ordinal)
  }
 }finally{
  Invoke-MonitorCommand $monitor '/Terminate' 40
  $pml=Join-Path $root 'fixture.pml'
  Copy-Item $pml $results
  $xml=Join-Path $results 'stacks.xml'
  Invoke-MonitorCommand $monitor "/Quiet /OpenLog `"$pml`" /SaveAs2 `"$xml`"" 130
 }
 Click-Row 0 'a.md';Close-App
 Start-RetainedSession $v @('a.md') 0 'shell-trace-restart';Close-App
}finally{Capture-Lab}

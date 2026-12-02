$ErrorActionPreference='Stop'
. "$PSScriptRoot/../phase-observe/prepare.ps1"
. $lab
. "$tmp/audit/f4-interaction.ps1"
$v=(New-Item -Type Directory (Join-Path $root 'notes')).FullName
$text=[IO.File]::ReadAllText((Join-Path (Fixture 250) 'media/size-4096.md'))
$idx=[int[]]@(0)
$text=[regex]::Replace($text,'Use the original dimensions',{param($m) $s='Use row {0:D8} dimensions' -f $idx[0];$idx[0]++;return $s})
$path=Join-Path $v '01.md'
[IO.File]::WriteAllText($path,$text)
if((Get-FileHash $path).Hash -ne '5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5'){throw 'Fixture identity'}
$env:RS_GATE=(New-Item -Type Directory (Join-Path $root 'rendezvous')).FullName
try{
 Open-App $v @('01.md');Copy-All $text
 Wait-Until {(Read-SmokeSnapshot $env:RS_TRACE) -match 'state end .*len=4194304 start=4194304 end=4194304'} 'EOD baseline'
 [Windows.Forms.Clipboard]::SetText('unpublished')
 # The preceding native End and key-ups must have drained for q to be
 # the first key received in the observed foreground-task window.
 Start-Sleep -Seconds 1
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'align'),'1')
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'armed'),'1')
 Wait-Until {(Test-Path (Join-Path $env:RS_GATE 'ready'))} 'one foreground task paused'
 Event 'key-submit' 'q';Key 'q';Event 'key-return' 'q'
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'sent'),'1')
 Wait-Until {(Test-Path (Join-Path $env:RS_GATE 'translated'))} 'q translated by filtered loop'
 foreach($k in @('+{LEFT}','^c')){
  Event 'key-submit' $k;Key $k;Event 'key-return' $k
 }
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'commands'),'1')
 Wait-Until {Test-ClipboardText 'q'} 'original exact q oracle after foreground backlog'
 Wait-Until {(Read-SmokeSnapshot $path) -ceq ($text+'q')} 'appended q autosave'
 Key '^z';Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} 'Undo autosave'
}catch{
 Save-FailureEvidence $path 'backlog' $_.Exception.Message
 # Preserve the wrong bytes and clipboard first. Then independently test Undo.
 if((Read-SmokeSnapshot $path) -ceq ($text.Substring(0,$text.Length-1)+'q')){
  Key '^z';Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} 'Undo after wrong-range edit'
  Event 'undo-restored' (Get-FileHash $path).Hash
 }
 throw
}finally{if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()};Capture-Lab}

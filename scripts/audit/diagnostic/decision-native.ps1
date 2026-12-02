param([ValidateSet('rapid','acknowledged','session')][string]$Mode,[switch]$Original)
$ErrorActionPreference='Stop'
$base=(Resolve-Path "$PSScriptRoot/..").Path
$hash=if($Original){'c9310d5ef964d5235ed455d50e97a0be1f914eea1025eb0d32d58e693847cc4b'}else{(Get-Content package/instrumented.sha256).Trim()}
$sha='73b253e23d4b5ae27e467c5811a28d710ef6ab4d'
if((Get-FileHash package/nxmd.exe).Hash -ne $hash -or (Get-Content package/commit.txt).Trim() -cne $sha){throw 'Unexpected binary or base'}
# Private copy of the historical driver. Only switch the two pinned package
# identifiers to the verified binary. The original rapid probe stays intact.
$tmp=Join-Path $env:RUNNER_TEMP decision-driver
Copy-Item scripts $tmp -Recurse
$lab=Join-Path $tmp 'audit/f4-lab.ps1'
$s=[IO.File]::ReadAllText($lab).Replace('08a4182de24df0bf46e21bf09e2decec8b00b8a2',$sha).Replace('52577375405c3f6eeaf9e551df0f1b1a4d194b70e0af8f1823323537bb6b51cd',$hash)
[IO.File]::WriteAllText($lab,$s)
$env:RS_TRACE=Join-Path (Get-Location) 'evidence/editor.log'
if($Mode -eq 'rapid'){
 & "$tmp/audit/f4-large.ps1" -Replicate 1 -Size 4096 -Style distinct -Samples 100
 return
}
. $lab
. "$tmp/audit/f4-interaction.ps1"
function Restart-Existing {
 $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
 Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'restart window'
 [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
 Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
 Event 'restart' @{pid=$app.Id;session=(Current)}
}
$v=(New-Item -Type Directory (Join-Path $root 'notes')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$path=Join-Path $v '01.md'
try{
 if($Mode -eq 'session'){
  [IO.File]::WriteAllText($path,'second note.')
  foreach($denyReplacement in @($false,$true)){
   Open-App $v @('00.md','01.md') 1; Copy-All 'second note.'
   $h=$null
   try{
    if($denyReplacement){$h=[IO.File]::Open($session,'Open','Read','ReadWrite')}
    Key '^w'
    # Independent live-content receipt; Current() would only observe the disk.
    Copy-All 'neutral'
    Event 'after-close' @{deny=$denyReplacement;session=(Current)}
   }finally{if($h){$h.Dispose()}}
   $before=Current
   if($before.tabs.Count -ne $(if($denyReplacement){2}else{1})){throw 'Unexpected persisted state'}
   # Reproduce historical watchdog cleanup: process exit without a second UI save.
   $app.Kill(); $app.WaitForExit(); $script:app=$null
   Restart-Existing
   $expected=if($denyReplacement){'second note.'}else{'neutral'}
   Copy-All $expected
   Event 'restart-verified' @{deny=$denyReplacement;active_source=$expected;session=(Current)}
   Close-App
  }
  return
 }
 $text=[IO.File]::ReadAllText((Join-Path (Fixture 250) 'media/size-4096.md'))
 $idx=[int[]]@(0)
 $text=[regex]::Replace($text,'Use the original dimensions',{param($m) $s='Use row {0:D8} dimensions' -f $idx[0];$idx[0]++;return $s})
 [IO.File]::WriteAllText($path,$text)
 if((Get-FileHash $path).Hash -ne '5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5'){throw 'Fixture identity'}
 Open-App $v @('00.md','01.md') 1
 Copy-All $text
 function Step([string]$key,[string]$label,[string]$pattern){
  $old=(Get-Item $env:RS_TRACE).Length
  Key $key
  Wait-Until {
   $f=[IO.File]::Open($env:RS_TRACE,'Open','Read','ReadWrite')
   try{
    [void]$f.Seek($old,'Begin'); $reader=[IO.StreamReader]::new($f)
    $out=$reader.ReadToEnd()
   }finally{$f.Dispose()}
   $out -match "(?m)state $label .*?$pattern"
  } "editor acknowledgement $label"
 }
 foreach($i in 1..16){
  [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
  Step '^{END}' 'end' 'len=4194304 start=4194304 end=4194304'
  Step 'q' 'commit' 'len=4194305 start=4194305 end=4194305'
  Step '+{LEFT}' 'left' 'len=4194305 start=4194304 end=4194305'
  Step '^c' 'copy' 'selected=Some\(\[113\]\)'
  Wait-Until {Test-ClipboardText 'q'} 'exact q'
  if($i -eq 1){Wait-Until {(Read-SmokeSnapshot $path) -ceq ($text+'q')} 'exact appended autosave'}
  Step '^z' 'undo' 'len=4194304 start=4194304 end=4194304'
  Event 'acknowledged-cycle' $i
 }
 Save-Exact $path $text
 Close-Tab;Copy-All 'neutral';Close-App
}catch{Save-FailureEvidence $path $Mode $_.Exception.Message;throw}
finally{if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()};Capture-Lab}

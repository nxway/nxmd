param([int]$Replicate,[int]$Size,[ValidateSet('plain','formatted','thirty-two-tables','distinct')][string]$Style,[ValidateRange(1,100)][int]$Samples=5)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'large-readiness')).FullName
$text=[IO.File]::ReadAllText((Join-Path (Fixture 250) "media/size-$Size.md"))
if($Style -eq 'thirty-two-tables'){
 $start=0
 for($i=0;$i -lt 32;$i++){$start=$text.IndexOf("| Code |",$start)+8}
 $next=$text.IndexOf("| Code |",$start)
 if($next -le 0){throw 'Expected more than 32 table blocks'}
 $text=$text.Substring(0,$next)+$text.Substring($next).Replace('|','x')
}
if($Style -eq 'plain'){$text=[regex]::Replace($text,'[#*|]','x')}
if($Style -eq 'distinct'){
 $index=[int[]]@(0)
 $text=[regex]::Replace($text,'Use the original dimensions',{
  param($match)
  $label='Use row {0:D8} dimensions' -f $index[0]
  $index[0]++
  return $label
 })
 if(!$index[0]){throw 'Missing table bodies for distinct-content control'}
}
if([Text.Encoding]::UTF8.GetByteCount($text) -ne $Size*1024){throw 'Unequal fixture bytes'}
$path=Join-Path $v '01.md'
[IO.File]::WriteAllText($path,$text)
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$originalHash=(Get-FileHash $path).Hash
Event 'fixture' @{kib=$Size;style=$Style;sha=$originalHash}
function Neutral-State([string]$phase) {
 Copy-All 'neutral'
 foreach ($j in 1..5) {
  $app.Refresh()
  Event 'neutral-state' @{phase=$phase;private=$app.PrivateMemorySize64;working_set=$app.WorkingSet64;tabs=(Current).tabs}
  Start-Sleep -Seconds 1
 }
}
try{
 Open-App $v @('00.md');Copy-All 'neutral'
 if($Samples -ge 100){Neutral-State 'before'}
 $sam=Sample 'transition' ([Math]::Max(200,20*$Samples))
 Wait-Until {Test-Path (Join-Path $results 'transition.csv')} 'transition sampler'
 $hb=Start-Process pwsh -ArgumentList @('-NoProfile','-File',"$PSScriptRoot/f4-heartbeat.ps1",'-TargetPid',$app.Id,'-Hwnd',$app.MainWindowHandle.ToInt64(),'-Csv',(Join-Path $results 'transition-pulse.csv'),'-Seconds',([Math]::Max(200,20*$Samples)),'-IntervalMs',1000) -PassThru -WindowStyle Hidden
 Wait-Until {Test-Path (Join-Path $results 'transition-pulse.csv')} 'transition heartbeat'
 $clock=[Diagnostics.Stopwatch]::StartNew()
 Click-Row 1 '01.md'
 Copy-All $text
 Event 'large-ready' @{ms=$clock.Elapsed.TotalMilliseconds}
 if($Samples -ge 100){
  foreach($i in 1..10){$ms=Probe;Event 'warmup-input' @{ms=$ms;i=$i};Guard}
 }
 foreach($i in 1..$Samples){$ms=Probe;Event 'large-input' @{ms=$ms;i=$i};Guard}
 Copy-All $text;Save-Exact $path $text
 if((Get-FileHash $path).Hash -ne $originalHash){throw 'Final source hash differs'}
 Close-Tab
 if($Samples -ge 100){Neutral-State 'after'}
 Close-App
 if($Samples -ge 100){
  # Open without reseeding session.json to verify the retained checkpoint.
  $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
  Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'restart window'
  [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
  Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'restart focus'
  Copy-All 'neutral'
  $restored=Current
  if(@($restored.tabs).Count -ne 1 -or $restored.tabs[0] -ne '00.md' -or $restored.active -ne 0){throw 'Unexpected restored session'}
  Event 'restart-verified' @{tabs=$restored.tabs;active=$restored.active;copied='neutral'}
  Close-App
 }
}catch{
 Save-FailureEvidence $path $Style $_.Exception.Message
 throw
}finally{
 if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
 try {Join-Collector $sam 'resources'} finally {Join-Collector $hb 'heartbeat'}
 Event 'clipboard-busy-reads' $script:clipboardContention
 Capture-Lab
}
if($Samples -eq 100){
 $events=Get-Content -LiteralPath (Join-Path $results 'events.jsonl') | ForEach-Object {ConvertFrom-Json $_}
 $timings=@($events | Where-Object kind -eq 'large-input' | ForEach-Object {$_.data.ms} | Sort-Object)
 if($timings.Count -ne 100){throw "Incomplete launch: $($timings.Count)/100"}
 $limit=if($Size -eq 8){400}else{1000}
 Event 'launch-latency' @{n=100;p95_ms=$timings[94];max_ms=$timings[99];limit_ms=$limit}
 if($timings[94] -gt $limit){throw "Frozen latency budget exceeded: $($timings[94]) ms"}
}

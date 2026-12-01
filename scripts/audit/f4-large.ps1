param([int]$Replicate,[int]$Size,[ValidateSet('plain','formatted','thirty-two-tables')][string]$Style,[ValidateRange(1,100)][int]$Samples=5)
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
$path=Join-Path $v '01.md'
[IO.File]::WriteAllText($path,$text)
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$originalHash=(Get-FileHash $path).Hash
Event 'fixture' @{kib=$Size;style=$Style;sha=$originalHash}
try{
 Open-App $v @('00.md');Copy-All 'neutral'
 $sam=Sample 'transition' ([Math]::Max(200,20*$Samples))
 Wait-Until {Test-Path (Join-Path $results 'transition.csv')} 'transition sampler'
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
 Close-Tab;Close-App
}finally{
 if($app -and !$app.HasExited){
  $app.Refresh();Event 'after-watchdog' @{responding=$app.Responding;private=$app.PrivateMemorySize64;cpu=$app.TotalProcessorTime.TotalMilliseconds;threads=@($app.Threads|Select-Object Id,ThreadState,WaitReason,TotalProcessorTime)}
 }
 Capture-Lab
 # A failed cell must release its owned process before the next density control.
 if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
}

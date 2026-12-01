param([int]$Replicate,[int]$Size,[ValidateSet('plain','formatted')][string]$Style)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'large-readiness')).FullName
$text=[IO.File]::ReadAllText((Join-Path (Fixture 250) "media/size-$Size.md"))
if($Style -eq 'plain'){$text=[regex]::Replace($text,'[#*|]','x')}
$path=Join-Path $v '01.md'
[IO.File]::WriteAllText($path,$text)
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
Event 'fixture' @{kib=$Size;style=$Style;sha=(Get-FileHash $path).Hash}
try{
 Open-App $v @('00.md');Copy-All 'neutral'
 $sam=Sample 'transition' 200
 Wait-Until {Test-Path (Join-Path $results 'transition.csv')} 'transition sampler'
 $clock=[Diagnostics.Stopwatch]::StartNew()
 Click-Row 1 '01.md'
 Copy-All $text
 Event 'large-ready' @{ms=$clock.Elapsed.TotalMilliseconds}
 $left=[Diagnostics.Stopwatch]::StartNew()
 foreach($i in 1..5){$ms=Probe;Event 'large-input' @{ms=$ms;i=$i};Guard}
 Copy-All $text;Save-Exact $path $text
 Close-Tab;Close-App
}finally{
 if($app -and !$app.HasExited){
  $app.Refresh();Event 'after-watchdog' @{responding=$app.Responding;private=$app.PrivateMemorySize64;cpu=$app.TotalProcessorTime.TotalMilliseconds;threads=@($app.Threads|Select-Object Id,ThreadState,WaitReason,TotalProcessorTime)}
 }
 Capture-Lab
}

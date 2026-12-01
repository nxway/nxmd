param([int]$Replicate)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=Join-Path (Fixture 1000) 'catalog'
$notes=@(Get-ChildItem $v -Recurse -Filter *.md | Sort-Object FullName | ForEach-Object {[IO.Path]::GetRelativePath($v,$_.FullName)})
try{
 $cases=@(1,10,50,100)
 foreach($j in 0..3){
  $n=$cases[($j+$Replicate-1)%4]
  $tabs=@($notes[0..($n-1)])
  Open-App $v $tabs
  $path=Join-Path $v $tabs[0];$original=(Get-FileHash $path).Hash
  $before=[IO.File]::ReadAllText($path);Copy-All $before
  Pause-Audit 120
  $sam=Sample "W1-active-$n" 900
  foreach($i in 1..100){
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $ms=Probe;Event 'W1-input' @{notes=$n;i=$i;ms=$ms}
    Start-Sleep -Milliseconds ([Math]::Max(0,1000-$clock.ElapsedMilliseconds))
    if($i%20 -eq 0){Guard}
  }
  Copy-All $before;Save-Exact $path $before;Close-App
  if((Get-FileHash $path).Hash -ne $original){throw 'Input/undo left unexpected bytes'}
  if(!$sam.WaitForExit(7000)){throw 'Input sampler persisted'}
 }
}finally{Capture-Lab}

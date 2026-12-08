param([string]$Lane)
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
Add-Type -Path "$PSScriptRoot/Counters.cs"
$v=(New-Item -ItemType Directory (Join-Path $root 'lifecycle')).FullName
$other=(New-Item -ItemType Directory (Join-Path $root 'spare')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
[IO.File]::WriteAllText((Join-Path $other '00.md'),'spare')
$note=Join-Path $v '01.md'
$size=if($Lane -eq 'heap'){100}else{4096}
python "$PSScriptRoot/fixture.py" $note $size plain > (Join-Path $results 'fixture.json')
if($LASTEXITCODE){throw 'fixture'}
$src=[IO.File]::ReadAllText($note);$digest=(Get-FileHash $note).Hash
function Point($phase){
 $app.Refresh(); $r=[MemWatch]::Regions($app)
 Event 'checkpoint' @{case=$Lane;phase=$phase;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;virtual=$app.VirtualMemorySize64;reserve=$r[0];private_regions=$r[1];mapped_commit=$r[2];image_commit=$r[3]}
}
function GPU($phase){try{
 $c=Get-Counter '\GPU Process Memory(*)\Dedicated Usage','\GPU Process Memory(*)\Shared Usage' -ErrorAction Stop
 $mine=@($c.CounterSamples|Where-Object {$_.InstanceName -like "pid_$($app.Id)_*"}|Select-Object Path,CookedValue)
 Event 'gpu' @{phase=$phase;counts=$mine}
}catch{Event 'gpu-unavailable' $_.Exception.Message}}
function FrameBits {
 $screen=[Drawing.Bitmap]::new(390,190)
 $g=[Drawing.Graphics]::FromImage($screen)
 try{$g.CopyFromScreen(460,105,0,0,$screen.Size)
 $values=for($y=0;$y -lt 190;$y+=4){for($x=0;$x -lt 390;$x+=4){$screen.GetPixel($x,$y).ToArgb()}}
 return ,$values
 }finally{$g.Dispose();$screen.Dispose()}
}
Open-App $v @('00.md');Copy-All 'neutral';[MemWatch]::Start($app,(Join-Path $results 'process.csv'))
$xperf=(Get-Command xperf.exe -ErrorAction SilentlyContinue).Source
if(!$xperf){$xperf=(Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Windows Performance Toolkit" -Filter xperf.exe -ErrorAction SilentlyContinue|Select-Object -First 1).FullName}
$traced=$false
try{
 Point 'neutral';GPU 'neutral'
 if($Lane -eq 'heap'){
  wpr -profiles *> (Join-Path $results 'wpr-profiles.txt')
  if($xperf){
   & $xperf -help start *> (Join-Path $results 'xperf-start-help.txt')
   & $xperf -start NxmdHeap -heap -Pids $app.Id -stackwalk HeapAlloc+HeapRealloc -BufferSize 256 -MinBuffers 32 -MaxBuffers 64 -f (Join-Path $results 'allocation.etl') -MaxFile 64 -FileMode Circular *> (Join-Path $results 'xperf-start.txt')
   $traced=$LASTEXITCODE -eq 0;Event 'heap-trace' @{started=$traced;tool=$xperf;exit=$LASTEXITCODE}
  }else{Event 'heap-trace' @{started=$false;why='xperf unavailable'}}
 }
 $cycles=if($Lane -eq 'heap'){1}else{3}
 for($i=1;$i -le $cycles;$i++){
  $before=FrameBits;Point "before-open-$i";[NativeSmoke]::Click($app.MainWindowHandle,100,149)
  Wait-Until {$after=FrameBits; $diff=0;for($j=0;$j -lt $before.Length;$j++){if($before[$j] -ne $after[$j]){$diff++}}; $diff -gt 40} 'document frame changed'
  Point "first-observed-frame-$i";Wait-Until {$s=Current; $s.tabs[$s.active] -ceq '01.md'} 'expected source tab'
  Start-Sleep -Seconds 2;Point "open-settled-$i"
  if($i -eq 1){GPU 'open';Copy-All $src;Point 'copy-only'}
  if($i -gt 1){
   Key '^{HOME}';Key 'x';Point "input-$i"
   Wait-Until {$ok=$false;foreach($p in @(Get-ChildItem $profile -Filter draft.json -Recurse -ErrorAction SilentlyContinue)){
    $raw=Read-SmokeSnapshot $p.FullName;if($raw){$d=($raw|ConvertFrom-Json).draft;if($d.note -ceq '01.md' -and $d.text -ceq ('x'+$src)){$ok=$true;break}}};$ok} 'checkpoint exact dirty payload'
   Point "checkpoint-$i"
   Wait-Until {(Read-SmokeSnapshot $note) -ceq ('x'+$src)} 'autosave exact';Point "autosaved-$i"
   Key '^z';Wait-Until {(Read-SmokeSnapshot $note -Hash) -ceq $digest} 'undo restored original';Point "restored-$i"
  }
  Close-Tab;Point "closed-$i";Start-Sleep -Seconds 5;Point "closed-$i-5"
 }
 if($Lane -ne 'heap'){Switch-Vault $other;Point 'replaced';Start-Sleep -Seconds 5;Point 'replaced-5';Start-Sleep -Seconds 25;Point 'replaced-30';Pause-Audit 90;Point 'replaced-120';GPU 'idle'}
 if((Get-FileHash $note).Hash -ne $digest){throw 'Original bytes differ'}
}finally{
 if($traced){
  & $xperf -stop NxmdHeap *> (Join-Path $results 'xperf-stop.txt')
  & $xperf -i (Join-Path $results 'allocation.etl') -a tracestats *> (Join-Path $results 'etw-stats.txt')
  & $xperf -i (Join-Path $results 'allocation.etl') -a heap *> (Join-Path $results 'etw-heap.txt')
 }
 [MemWatch]::Finish();Close-App
}

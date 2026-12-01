param([int]$Replicate,[switch]$Qualification)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
. "$PSScriptRoot/../windows-portable-procmon.ps1"
function Frame-Data {
 $top=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,300,65)
 $sz=[Drawing.Size]::new(700,190);$bmp=[Drawing.Bitmap]::new(700,190)
 $g=[Drawing.Graphics]::FromImage($bmp)
 try{
  $g.CopyFromScreen($top[0],$top[1],0,0,$sz)
  $colors=[int[]]::new(70*19);$idx=0
  for($y=0;$y -lt 190;$y+=10){for($x=0;$x -lt 700;$x+=10){$colors[$idx++]=$bmp.GetPixel($x,$y).ToArgb()}}
  return ,$colors
 }finally{$g.Dispose();$bmp.Dispose()}
}
function Trace-Poll([string]$name,[int]$count,[int]$kib){
 $dir=(New-Item -ItemType Directory (Join-Path $root $name)).FullName
 $tabs=@(for($i=0;$i -lt $count;$i++){
  $file="note-$i.md";[IO.File]::WriteAllText((Join-Path $dir $file),("ordinary text`n"*100+[string]::new([char]'x',8)).PadRight(8192,'.'));$file
 })
 # Keep the byte sizes identical but avoid long wrapped lines.
 $row='p'*63+"`n";$expected=$row*($kib*16)
 foreach($f in $tabs){[IO.File]::WriteAllText((Join-Path $dir $f),$expected)}
 [IO.File]::WriteAllText((Join-Path $dir 'closed.md'),'unopened source')
 Open-App $dir $tabs
 Copy-All $expected
 Pause-Audit 120
 $scratch=(New-Item -ItemType Directory (Join-Path $root "$name-trace")).FullName
 $tr=(New-Item -ItemType Directory (Join-Path $results $name)).FullName
 $tool=Start-PortableMonitor $scratch $tr
 $sam=Sample "$name-idle" 125
 $start=[DateTime]::Now
 try{
   for($tick=0;$tick -lt 25;$tick++){
    Start-Sleep -Seconds 5
    if($app.HasExited){throw "nxmd exited during $name"}
    if($tick%3 -eq 0){Guard}
    if($tool -and (Get-Item (Join-Path $scratch 'fixture.pml')).Length -gt 600MB){throw 'Trace exceeded 600 MiB scratch budget'}
   }
 }finally{if($tool){Invoke-MonitorCommand $tool '/Terminate' 30}}
 $end=[DateTime]::Now
 if(!$sam.WaitForExit(15000) -or $sam.ExitCode){throw 'I/O sampling failure'}
 if($tool){
  $pml=Join-Path $scratch 'fixture.pml';$csv=Join-Path $scratch 'fixture.csv'
  Invoke-MonitorCommand $tool ("/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"") 180
  $pidText=[string]$app.Id
  Import-Csv $csv|Where-Object {$_.PID -eq $pidText}|Export-Csv (Join-Path $tr 'process-io.csv') -NoTypeInformation
 }
 Event 'poll-trace' @{name=$name;pid=$app.Id;from=$start.ToString('o');to=$end.ToString('o');dir=$dir;tabs=$tabs;size=$kib*1024;procmon=[bool]$tool}
 Close-App
}
try{
 $v=(New-Item -ItemType Directory (Join-Path $root 'conflict')).FullName
 $file=Join-Path $v 'note.md';$orig='external-A';$other='external-B'
 [IO.File]::WriteAllText($file,$orig)
 $loops=if($Qualification){2}else{20}
 for($i=0;$i -lt $loops;$i++){
  Open-App $v @('note.md');Copy-All $orig;Start-Sleep -Seconds 2
  $base=Frame-Data
  $stamp=[IO.File]::GetLastWriteTimeUtc($file)
  $clock=[Diagnostics.Stopwatch]::StartNew();[IO.File]::WriteAllText($file,$other);[IO.File]::SetLastWriteTimeUtc($file,$stamp)
  Wait-Until {$a=Frame-Data;$diff=0;for($j=0;$j -lt $a.Length;$j++){if($a[$j] -ne $base[$j]){$diff++}};$diff -ge 35} 'conflict banner delta'
  Event 'banner-delta' @{ms=$clock.Elapsed.TotalMilliseconds;trial=$i;same_size=$true;same_mtime=$true}
  Key '^s'
  if((Read-SmokeSnapshot $file) -cne $other){throw 'External source lost'}
  Close-Tab;Close-App
  [IO.File]::WriteAllText($file,$orig)
 }
 if(!$Qualification){
   Trace-Poll 'open-100' 100 8
   Trace-Poll 'four-large' 4 1024
   $lab=Fixture 1000;$vault=Join-Path $lab 'catalog'
   Open-App $vault @('group-000/note-00000.md');$sam=Sample 'watcher-burst' 2400
   for($b=0;$b -lt 10;$b++){
    $dir=Join-Path $vault ("burst-"+$b);[IO.Directory]::CreateDirectory($dir)|Out-Null
    $clock=[Diagnostics.Stopwatch]::StartNew()
    foreach($i in 0..666){$a=Join-Path $dir "$i.md";$c=Join-Path $dir "$i-new.md";[IO.File]::WriteAllText($a,'a');[IO.File]::Move($a,$c);[IO.File]::Delete($c)}
    [IO.Directory]::Delete($dir)
    $receipt=Join-Path $vault ('00-ready-'+$b+'.md');[IO.File]::WriteAllText($receipt,'ready')
    Event 'storm' @{batch=$b;ms=$clock.Elapsed.TotalMilliseconds;changes=2002}
    Key '{F5}';Pause-Audit 30
    if(@(Get-ChildItem $vault -Recurse -Filter *.md).Count -ne 1001){throw 'Storm manifest mismatch'}
    [IO.File]::Delete($receipt)
   }
   Close-App;[void]$sam.WaitForExit(6000)
   foreach($test in 'windows-smoke','windows-portability','windows-portable-trace'){
     & "$PSScriptRoot/../$test.ps1" -Executable $exe -ResultDirectory (Join-Path $results $test)
   }
 }
}finally{Capture-Lab}

param([int]$Replicate,[switch]$Qualification,[switch]$PollingOnly,[switch]$LargeConflictOnly,[switch]$OrdinaryConflictOnly)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
. "$PSScriptRoot/../windows-portable-procmon.ps1"
# The accepted package paints the conflict action strip below the editor.
# Detect its fill at several widely separated points, outside text and caret.
function Conflict-Band {
 $wa=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea
 $bmp=[Drawing.Bitmap]::new($wa.Width,140)
 $g=[Drawing.Graphics]::FromImage($bmp)
 try{
  $g.CopyFromScreen($wa.X,$wa.Bottom-140,0,0,$bmp.Size)
  $n=0
  foreach($y in 0..27){
   $row=0
   foreach($frac in 0.52,0.65,0.78,0.90){
    $c=$bmp.GetPixel([int]($wa.Width*$frac),$y*5)
    if($c.R -eq 34 -and $c.G -eq 41 -and $c.B -eq 35){$row++}
   }
   if($row -ge 3){$n++}
  }
  return $n -ge 5
 }finally{$g.Dispose();$bmp.Dispose()}
}
function Trace-Poll([string]$name,[int]$count,[int]$kib){
 $dir=(New-Item -ItemType Directory (Join-Path $root $name)).FullName
 $tabs=@(for($i=0;$i -lt $count;$i++){"note-$i.md"})
 # Keep the byte sizes identical but avoid long wrapped lines.
 $row='p'*63+"`n";$expected=$row*($kib*16)
 foreach($f in $tabs){[IO.File]::WriteAllText((Join-Path $dir $f),$expected)}
 [IO.File]::WriteAllText((Join-Path $dir 'closed.md'),'unopened source')
 Open-App $dir $tabs
 Copy-All $expected
 Pause-Audit 120
 $scratch=(New-Item -ItemType Directory (Join-Path $root "$name-trace")).FullName
 $tr=(New-Item -ItemType Directory (Join-Path $results $name)).FullName
 # Drop unrelated host processes at collection; keep every nxmd path, result and operation.
 $config = if ($env:F4_RESUMED_AUDIT) { Join-Path $PSScriptRoot 'f4-process-name.pmc' }
 $tool=Start-PortableMonitor $scratch $tr $config
 if (!$tool) {throw 'Required polling path attribution unavailable'}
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
 if($LargeConflictOnly){
   $v=(New-Item -ItemType Directory (Join-Path $root 'four-large-conflict')).FullName
   $tabs=@('0.md','1.md','2.md','3.md')
   $orig=('p'*63+"`n")*16384;$other='X'+$orig.Substring(1)
   $file=Join-Path $v $tabs[0]
   foreach($t in $tabs){[IO.File]::WriteAllText((Join-Path $v $t),$orig)}
   Open-App $v $tabs;Copy-All $orig;Pause-Audit 120
   $sam=Sample 'W5-large-idle' 125
   $disk=Get-Counter '\PhysicalDisk(_Total)\Disk Read Bytes/sec','\PhysicalDisk(_Total)\Disk Write Bytes/sec','\Memory\Pages Input/sec' -SampleInterval 1 -MaxSamples 125
   $disk.CounterSamples|Select-Object Timestamp,Path,CookedValue,Status|Export-Csv (Join-Path $results 'host-disk.csv') -NoTypeInformation
   if(!$sam.WaitForExit(15000) -or $sam.ExitCode){throw 'Idle counter collector failed'}
   Close-App
   foreach($i in 1..20){
     Open-App $v $tabs;Copy-All $orig;Start-Sleep -Seconds 2
     if(Conflict-Band){throw 'Unexpected pre-existing conflict'}
     $stamp=[IO.File]::GetLastWriteTimeUtc($file)
     $clock=[Diagnostics.Stopwatch]::StartNew()
     [IO.File]::WriteAllText($file,$other);[IO.File]::SetLastWriteTimeUtc($file,$stamp)
     Wait-Until {Conflict-Band} 'large same-size conflict'
     Event 'banner-delta' @{ms=$clock.Elapsed.TotalMilliseconds;trial=$i;same_size=$true;same_mtime=$true;eligible_bytes=4MB}
     Key '^s';Close-App
     if((Read-SmokeSnapshot $file -Hash) -cne [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($other)))){throw 'External version changed'}
     [IO.File]::WriteAllText($file,$orig)
   }
   return
 }
 if($PollingOnly){
   if($Replicate%2){Trace-Poll 'open-100' 100 8;Trace-Poll 'four-large' 4 1024}
   else{Trace-Poll 'four-large' 4 1024;Trace-Poll 'open-100' 100 8}
   return
 }
 $v=(New-Item -ItemType Directory (Join-Path $root 'conflict')).FullName
 $file=Join-Path $v 'note.md';$orig='external-A';$other='external-B'
 [IO.File]::WriteAllText($file,$orig)
 $loops=if($Qualification){2}else{20}
 for($i=0;$i -lt $loops;$i++){
  Open-App $v @('note.md');Copy-All $orig;Start-Sleep -Seconds 2
  if(Conflict-Band){throw 'Conflict color present before change'}
  $stamp=[IO.File]::GetLastWriteTimeUtc($file)
  $clock=[Diagnostics.Stopwatch]::StartNew();[IO.File]::WriteAllText($file,$other);[IO.File]::SetLastWriteTimeUtc($file,$stamp)
  Wait-Until {Conflict-Band} 'conflict banner delta'
  Event 'banner-delta' @{ms=$clock.Elapsed.TotalMilliseconds;trial=$i;same_size=$true;same_mtime=$true}
  Key '^s'
  if((Read-SmokeSnapshot $file) -cne $other){throw 'External source lost'}
  Close-Tab;Close-App
  [IO.File]::WriteAllText($file,$orig)
 }
 if($OrdinaryConflictOnly){return}
 foreach($mode in 'missing','denied'){
   Open-App $v @('note.md');Copy-All $orig
   if($mode -eq 'denied'){$handle=[IO.File]::Open($file,'Open','Read','None')}else{[IO.File]::Delete($file)}
   try{
    Wait-Until {Conflict-Band} "external $mode acknowledged"
    Key 'x';Key '^s';Key '^w'
    Wait-Until {$j=Get-ChildItem $profile -Filter draft.json -Recurse|Select-Object -First 1; $j -and ((Read-SmokeSnapshot $j.FullName)|ConvertFrom-Json).draft.text -ceq ($orig+'x')} "durable $mode draft"
    if((Current).tabs.Count -ne 1){throw 'Conflict close was not vetoed'}
    if($mode -eq 'missing' -and [IO.File]::Exists($file)){throw 'Missing source was recreated'}
   }finally{if($mode -eq 'denied'){$handle.Dispose()}else{[IO.File]::WriteAllText($file,$orig)}}
   Save-Exact $file ($orig+'x');Key '^z';Save-Exact $file $orig
   Close-Tab;Close-App
  }
 if(!$Qualification){
   if ($env:F4_RESUMED_AUDIT -ne '1') {
    Trace-Poll 'open-100' 100 8
    Trace-Poll 'four-large' 4 1024
   }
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

param([int]$Replicate,[switch]$Qualification)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'grid')).FullName
$media=Join-Path (Fixture 250) 'media'
Copy-Item "$media/*.png" $v
foreach($i in 0..11){[IO.File]::WriteAllText((Join-Path $v ('{0:00}.md' -f $i)),"![preview](img-$i.png)")}
[IO.File]::WriteAllText((Join-Path $v '12.md'),"![alias](./img-0.png)")
Copy-Item "$media/all.md" (Join-Path $v '13.md')
[IO.File]::WriteAllText((Join-Path $v '14.md'),'![broken](bad.png)')
[IO.File]::WriteAllText((Join-Path $v 'bad.png'),'broken')
[IO.File]::WriteAllText((Join-Path $v '15.md'),(-join (0..128|ForEach-Object {"![missing](missing-$_.png)`n`n"})))
function GPU([string]$tag){
 try {
  $all=(Get-Counter '\GPU Process Memory(*)\Dedicated Usage','\GPU Process Memory(*)\Shared Usage' -ErrorAction Stop).CounterSamples
  Event 'gpu' @{tag=$tag;values=@($all|Where-Object {$_.InstanceName -match ("^pid_"+$app.Id+"_")} | Select-Object Path,CookedValue)}
 }catch{Event 'gpu-unavailable' $_.Exception.Message}
}
function Frame([string]$tag){
 $rect=[Windows.Forms.Screen]::PrimaryScreen.Bounds;$bmp=[Drawing.Bitmap]::new($rect.Width,$rect.Height)
 $g=[Drawing.Graphics]::FromImage($bmp)
 try{$g.CopyFromScreen($rect.Location,[Drawing.Point]::Empty,$rect.Size);$bmp.Save((Join-Path $results "$tag.png"))}finally{$g.Dispose();$bmp.Dispose()}
}
try{
 Open-App $v @('00.md')
 $sam=Sample 'W4-images' 1800
 Start-Sleep -Seconds 2
 Frame 'image-control';GPU 'one'
 $rounds=if($Qualification){1}else{3}
 for($r=1;$r -le $rounds;$r++){
  foreach($i in 0..15){
   Click-Row $i ('{0:00}.md' -f $i)
   Start-Sleep -Milliseconds 500
   if($i -in 7,11,13,15){GPU "round-$r-row-$i"}
  }
 }
 Frame 'missing-control'
 Close-App
 [void]$sam.WaitForExit(6000)
 foreach($n in 0,8,32){
  $dir=(New-Item -ItemType Directory (Join-Path $root "layout-$n")).FullName
  $table=if($n -eq 32){"| Name | Qty | Ref | Cue |`n| --- | --- | --- | --- |`n| 測試 | 15 | "+('W'*120)+" | End |`n"}else{"| Name | Qty | Notes |`n| --- | --- | --- |`n| Жим | 15 | Long notes with words to wrap |`n"}
  $text=if($n){($table+"`n")*$n}else{("Text-only ordinary control row.`n"*60)}
  $path=Join-Path $dir 'layout.md';[IO.File]::WriteAllText($path,$text)
  Open-App $dir @('layout.md');Copy-All $text
  $sam=Sample "W4-layout-$n" 900
  foreach($cycle in 1..$(if($Qualification){1}else{3})){
    $app.Refresh();$cpu=$app.TotalProcessorTime.TotalMilliseconds;$clock=[Diagnostics.Stopwatch]::StartNew()
    $point=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,340,240)
    foreach($i in 1..100){
      $w=if($i%2){370}else{1050}
      [void][F4Window]::MoveWindow($app.MainWindowHandle,0,0,$w,730,$true)
      $delta=if($i%2){120}else{-120}
      foreach($j in 1..2){[void][F4Window]::PostMessage($app.MainWindowHandle,0x20a,[IntPtr]($delta -shl 16),[IntPtr](($point[1] -shl 16) -bor $point[0]))}
      Start-Sleep -Milliseconds 100
    }
    $app.Refresh();Event 'layout-cycle' @{tables=$n;cycle=$cycle;actions=300;cpu_ms=$app.TotalProcessorTime.TotalMilliseconds-$cpu;elapsed_ms=$clock.Elapsed.TotalMilliseconds}
    Copy-All $text
  }
  $lat=@(1..$(if($Qualification){2}else{100})|ForEach-Object {Probe})
  Event 'layout-latencies' @{tables=$n;ms=$lat}
  Copy-All $text;Save-Exact $path $text;Close-App
  [void]$sam.WaitForExit(6000)
 }
 if(!$Qualification){
  foreach($case in 'exercise','oversized','span','rtl'){
    & "$PSScriptRoot/../windows-smoke.ps1" -Executable $exe -TableFixture $case -ResultDirectory (Join-Path $results "native-$case")
  }
 }
}finally{Capture-Lab}

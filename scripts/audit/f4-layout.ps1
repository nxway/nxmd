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
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class F4FrameWindow {
 public struct Rect { public int Left,Top,Right,Bottom; }
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Rect r);
}
'@
function Present-Control([int]$tables){
 $pm=Join-Path $root 'PresentMon-2.3.1-x64.exe'
 if(!(Test-Path $pm)){
   Invoke-WebRequest 'https://github.com/GameTechDev/PresentMon/releases/download/v2.3.1/PresentMon-2.3.1-x64.exe' -OutFile $pm -TimeoutSec 30
   if((Get-FileHash $pm).Hash -ne '364e5d98d4d134bd54dd25c22ed2ca2f4883f8bc3ed6502bee0c151e3436d30c'){throw 'PresentMon provenance mismatch'}
 }
 foreach($mode in $(if($Replicate%2){@('bare','etw')}else{@('etw','bare')})){
   $capture=$null
   $trace=$false;$sessionName='F4-DXGI-'+$app.Id
   $log=Join-Path $results "dxgi-$tables.etl"
   $expectedFile=Join-Path $results "presents-$tables.csv"
   if($mode -eq 'etw'){
    & logman start $sessionName -p 'Microsoft-Windows-DXGI' 0xffffffffffffffff 5 -bs 64 -nb 8 64 -o $log -ets *> (Join-Path $results "dxgi-$tables-start.txt")
    $trace=$LASTEXITCODE -eq 0
    $capture=Start-Process $pm -ArgumentList @('--process_id',$app.Id,'--output_file',(Join-Path $results "presents-$tables.csv"),'--no_console_stats','--timed','16','--terminate_after_timed') -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $results "presents-$tables.stderr") -RedirectStandardOutput (Join-Path $results "presents-$tables.stdout")
   }
   Start-Sleep -Seconds 2
   $clock=[Diagnostics.Stopwatch]::StartNew();$app.Refresh();$cpu=$app.TotalProcessorTime.TotalMilliseconds
   $widths=@{}
   foreach($i in 0..119){
    $w=if($i%2){720}else{900}
    [void][F4Window]::MoveWindow($app.MainWindowHandle,0,0,$w,730,$true)
    $rect=[F4FrameWindow+Rect]::new()
    if(![F4FrameWindow]::GetClientRect($app.MainWindowHandle,[ref]$rect)){throw 'Missing main window client size'}
    $widths[[string]$rect.Right]++
    $remain=(100*($i+1))-$clock.ElapsedMilliseconds
    if($remain -gt 0){Start-Sleep -Milliseconds $remain}
   }
   $app.Refresh();Event 'present-control' @{tables=$tables;mode=$mode;cpu_ms=$app.TotalProcessorTime.TotalMilliseconds-$cpu;elapsed=$clock.Elapsed.TotalMilliseconds;resizes=120;client_widths=$widths}
   if($capture){
    if(!$capture.WaitForExit(30000)){$capture.Kill();throw 'PresentMon failed to drain'}
    if($trace){
     & logman query $sessionName -ets *> (Join-Path $results "dxgi-$tables-quality.txt")
     & logman stop $sessionName -ets *> (Join-Path $results "dxgi-$tables-stop.txt")
     if($LASTEXITCODE){throw 'DXGI observer failed to close'}
    }
    $pmRows=if(Test-Path $expectedFile){@(Import-Csv $expectedFile).Count}else{0}
    $dxCount=0
    if($trace -and (Test-Path $log)){
     try{
      $rows=@(Get-WinEvent -Path $log -Oldest -ErrorAction Stop | Where-Object {$_.ProcessId -eq $app.Id -and $_.ProviderName -eq 'Microsoft-Windows-DXGI'} | Select-Object ProcessId,Id,TimeCreated,ActivityId,ThreadId)
      $rows|Export-Csv (Join-Path $results "dxgi-$tables.csv") -NoTypeInformation
      $dxCount=$rows.Count
     }catch{Event 'dxgi-provider-unavailable' $_.Exception.Message}
    }
    Event 'present-receipt' @{status=$capture.ExitCode;pid=$app.Id;rows=$pmRows;direct_dxgi=$dxCount;provider_started=$trace;has_output=(Test-Path $expectedFile);widths=$widths}
    if($widths.Count -ne 2){throw 'Resize control did not produce both client widths'}

   }
 }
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
 Switch-Vault $media
 Switch-Vault $v
 Start-Sleep -Seconds 1
 Click-Row 0 '00.md';Start-Sleep -Seconds 2;GPU 'one-after-close'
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
  if(!$Qualification){Present-Control $n}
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

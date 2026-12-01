param([int]$Replicate,[int]$KiB)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'single-key')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$source=[IO.File]::ReadAllText((Join-Path (Fixture 250) "media/size-$KiB.md"))
foreach($style in $(if($Replicate%2){@('formatted','plain')}else{@('plain','formatted')})){
 $src=if($style -eq 'plain'){[regex]::Replace($source,'[#*|]','x')}else{$source}
 $note=Join-Path $v '01.md';[IO.File]::WriteAllText($note,$src);$original=(Get-FileHash $note).Hash
 $case="$KiB-$style"
 $sam=$null;$hb=$null
 try{
   Open-App $v @('00.md');Copy-All 'neutral'
   $sam=Sample $case 260
   $hb=Start-Process pwsh -ArgumentList @('-NoProfile','-File',"$PSScriptRoot/f4-heartbeat.ps1",'-TargetPid',$app.Id,'-Hwnd',$app.MainWindowHandle.ToInt64(),'-Csv',(Join-Path $results "$case-pulse.csv"),'-Seconds',260) -PassThru -WindowStyle Hidden
   Wait-Until {Test-Path (Join-Path $results "$case-pulse.csv")} 'heartbeat ready'
   Event 'cold-open' @{case=$case;pid=$app.Id;hash=$original}
   Click-Row 1 '01.md'
   Pause-Audit 120
   Key '^{HOME}';Start-Sleep -Seconds 2
   foreach($i in 1..3){
      Event 'key-start' @{case=$case;trial=$i}
      $clock=[Diagnostics.Stopwatch]::StartNew()
      Key 'x'
      Event 'key-return' @{case=$case;ms=$clock.Elapsed.TotalMilliseconds}
      Wait-Until {(Get-Item -LiteralPath $note -ErrorAction SilentlyContinue).Length -eq $KiB*1024+1} 'single character reached autosave'
      if([IO.File]::ReadAllText($note) -cne ('x'+$src)){throw 'Single-key oracle differs'}
      Event 'durable' @{case=$case;ms=$clock.Elapsed.TotalMilliseconds}
      Key '^z'
      Wait-Until {(Get-Item -LiteralPath $note -ErrorAction SilentlyContinue).Length -eq $KiB*1024} 'undo reached autosave'
      if((Get-FileHash $note).Hash -ne $original){throw 'Undo changed original source'}
      Start-Sleep -Seconds 1
   }
   Event 'settled-copy' $case
   Copy-All $src
   Close-Tab;Close-App
 }catch{
   Save-FailureEvidence $note $case $_.Exception.Message
   Event 'case-failure' @{case=$case;error=$_.Exception.Message}
   if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit();$script:app=$null}
 }finally{
   try {Join-Collector $sam 'resources'} finally {Join-Collector $hb 'heartbeat'}
   Capture-Lab
 }
}
if(Select-String -Quiet -Path (Join-Path $results 'events.jsonl') -Pattern '"kind":"case-failure"'){throw 'At least one single-key or settled-copy case failed; receipts retained'}

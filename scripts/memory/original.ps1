param([int]$Replicate)
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
Add-Type -Path "$PSScriptRoot/Counters.cs"
function Mark([string]$name) {
 $app.Refresh()
 $regions=[MemWatch]::Regions($app)
 Event 'checkpoint' @{case=$case;phase=$name;pid=$app.Id;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;virtual=$app.VirtualMemorySize64;reserve=$regions[0];private_regions=$regions[1];mapped_commit=$regions[2];image_commit=$regions[3]}
}
# Insert only an observer at process creation, so the first samples precede foreground acknowledgment.
$original=(Get-Command Open-App).ScriptBlock.ToString()
$line='$script:app=Start-Process $exe -WorkingDirectory $root -PassThru'
if(!$original.Contains($line)){throw 'Launch recipe changed'}
Set-Item Function:Open-App ([ScriptBlock]::Create($original.Replace($line,($line + [Environment]::NewLine + '[MemWatch]::Start($app,(Join-Path $results "$case-fast.csv"))'))))
$v=(New-Item -ItemType Directory (Join-Path $root 'single-key')).FullName
$other=(New-Item -ItemType Directory (Join-Path $root 'alternate')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
[IO.File]::WriteAllText((Join-Path $other '00.md'),'alternate')
$source=[IO.File]::ReadAllText((Join-Path (Fixture 250) 'media/size-4096.md'))
foreach($style in $(if($Replicate%2){@('formatted','plain')}else{@('plain','formatted')})){
 $src=if($style -eq 'plain'){[regex]::Replace($source,'[#*|]','x')}else{$source}
 $note=Join-Path $v '01.md';[IO.File]::WriteAllText($note,$src);$originalHash=(Get-FileHash $note).Hash
 $case="4096-$style";$hb=$null
 try{
  Open-App $v @('00.md'); Copy-All 'neutral';Mark 'neutral'
  $hb=Start-Process pwsh -ArgumentList @('-NoProfile','-File',"$PSScriptRoot/../audit/f4-heartbeat.ps1",'-TargetPid',$app.Id,'-Hwnd',$app.MainWindowHandle.ToInt64(),'-Csv',(Join-Path $results "$case-pulse.csv"),'-Seconds',450) -PassThru -WindowStyle Hidden
  Wait-Until {Test-Path (Join-Path $results "$case-pulse.csv")} 'heartbeat ready'
  Event 'case' @{case=$case;hash=$originalHash;replicate=$Replicate}
  Mark 'before-open';Click-Row 1 '01.md';Mark 'session-open';Pause-Audit 5;Mark 'open-5';Pause-Audit 25;Mark 'open-30';Pause-Audit 90;Mark 'open-120'
  Key '^{HOME}';Start-Sleep -Seconds 2;Mark 'home'
  foreach($i in 1..3){
   Mark "before-edit-$i";Key 'x';Mark "sent-edit-$i"
   Wait-Until {(Get-Item -LiteralPath $note -ErrorAction SilentlyContinue).Length -eq 4194305} 'single character reached autosave'
   if([IO.File]::ReadAllText($note) -cne ('x'+$src)){throw 'Single-key oracle differs'}
   Mark "saved-$i";Key '^z';Mark "sent-undo-$i"
   Wait-Until {(Get-Item -LiteralPath $note -ErrorAction SilentlyContinue).Length -eq 4194304} 'undo reached autosave'
   if((Get-FileHash $note).Hash -ne $originalHash){throw 'Undo changed original source'}
   Mark "undo-durable-$i";Start-Sleep -Seconds 1
  }
  Mark 'before-selection';[Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
  Key '^a';Mark 'selected';Key '^c';Wait-Until {Test-ClipboardText $src} 'exact clipboard source';Mark 'copied';Key '^{END}'
  Mark 'before-close';Close-Tab;Mark 'closed';Pause-Audit 5;Mark 'closed-5';Pause-Audit 25;Mark 'closed-30';Pause-Audit 90;Mark 'closed-120'
  Switch-Vault $other;Mark 'replaced';Pause-Audit 5;Mark 'replaced-5'
  Close-App
 }catch{
  Save-FailureEvidence $note $case $_.Exception.Message
  Event 'case-failure' @{case=$case;error=$_.Exception.Message}
  if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit();$script:app=$null}
 }finally{ [MemWatch]::Finish();Join-Collector $hb 'heartbeat';Capture-Lab }
}
if(Select-String -Quiet -Path (Join-Path $results 'events.jsonl') -Pattern '"kind":"case-failure"'){throw 'Original pair incomplete'}

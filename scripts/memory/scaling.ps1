param([string]$Lane)
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
Add-Type -Path "$PSScriptRoot/Counters.cs"
$v=(New-Item -ItemType Directory (Join-Path $root 'sizing')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$note=Join-Path $v '01.md'
function Measure-State($phase) {
 $app.Refresh(); $r=[MemWatch]::Regions($app)
 Event 'checkpoint' @{case=$case;phase=$phase;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;virtual=$app.VirtualMemorySize64;reserve=$r[0];private_regions=$r[1];mapped_commit=$r[2];image_commit=$r[3]}
 if($app.PrivateMemorySize64 -gt 2200MB){throw 'Diagnostic process guard at 2200 MiB'}
}
$pairs=switch ($Lane) {
 small {'10-plain','100-plain','256-plain','512-plain','1024-plain'}
 large {'2048-plain','6144-plain','8192-plain'}
 structure {'256-formatted','256-distinct','256-short','256-paragraph','256-heading','256-mixed','256-unicode','256-rtl','256-single','100-unbroken'}
 repeated {'1024-paragraph','1024-distinct','1024-formatted','4096-paragraph'}
}
foreach($case in $pairs){
 $size,$style=$case.Split('-')
 Guard
 python "$PSScriptRoot/fixture.py" $note $size $style >> (Join-Path $results 'fixtures.jsonl')
 if($LASTEXITCODE){throw 'fixture generation failed'}
 $src=[IO.File]::ReadAllText($note);$hash=(Get-FileHash $note).Hash
 Open-App $v @('00.md'); Copy-All 'neutral'; [MemWatch]::Start($app,(Join-Path $results "$case-fast.csv"))
 try{
  Measure-State 'warm';Click-Row 1 '01.md';Measure-State 'accepted-open';Start-Sleep -Seconds 5;Measure-State 'open-5'
  if($Lane -eq 'repeated'){
   Copy-All $src;Measure-State 'copy'
   $expected=$src
   foreach($i in 1..8){
    [Windows.Forms.Clipboard]::SetText('xy');Key '^v';$expected+='xy';Save-Exact $note $expected
   }
   Measure-State 'eight-edits'
   Key '^z';Save-Exact $note ($expected.Substring(0,$expected.Length-2));Measure-State 'undo';Key '^y';Save-Exact $note $expected;Measure-State 'redo'
   Key '^f';Key 'local';Key '{ENTER}';Key '{ENTER}';Key '{ESC}';Measure-State 'find-dismiss'
   [IO.File]::WriteAllText((Join-Path $v '02.md'),$src);Start-Sleep -Milliseconds 600
   Click-Row 2 '02.md';Start-Sleep -Seconds 2;Measure-State 'two-tabs';Close-Tab
  }
  Close-Tab;Start-Sleep -Seconds 2;Measure-State 'closed'
  if($Lane -ne 'repeated' -and (Get-FileHash $note).Hash -ne $hash){throw 'Source changed during open/close'}
  if($Lane -eq 'repeated'){Click-Row 1 '01.md';Start-Sleep -Seconds 2;Measure-State 'reopened';Close-Tab;Measure-State 'closed-again'}
 }finally{[MemWatch]::Finish();if(!$app.HasExited){Close-App}}
}

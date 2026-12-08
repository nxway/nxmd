param([int]$Lane)
. "$env:INIT_LAB/scripts/audit/f4-lab.ps1"
. "$env:INIT_LAB/scripts/audit/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'experiment')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$note=Join-Path $v '01.md'
python "$env:INIT_LAB/scripts/memory/fixture.py" $note 4096 plain > (Join-Path $results 'fixture.json')
if($LASTEXITCODE){throw 'fixture failed'}
$src=[IO.File]::ReadAllText($note);$hash=(Get-FileHash $note).Hash
function Checkpoint($n,$label) {
 $app.Refresh();Event 'matched' @{cycle=$n;phase=$label;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count;cpu=$app.TotalProcessorTime.TotalMilliseconds;drafts=@(Get-ChildItem $profile -Filter draft.json -Recurse).Count}
}
Open-App $v @('00.md');Copy-All 'neutral';Checkpoint 0 'neutral'
try {
 for($i=1;$i -le 3;$i++) {
  Click-Row 1 '01.md'; Start-Sleep -Seconds 2
  Key '^{HOME}';Key 'q';Save-Exact $note ('q'+$src);Key '^z';Save-Exact $note $src
  foreach($j in 0..5){
   $stopwatch=[Diagnostics.Stopwatch]::StartNew()
   [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
   Key '^a';Key '^c';Wait-Until {Test-ClipboardText $src} 'exact full original clipboard'
   $read=$stopwatch.Elapsed.TotalMilliseconds;Key '^{END}'
   Event 'copy' @{cycle=$i;rep=$j;clipboard_ms=$read;through_end_ms=$stopwatch.Elapsed.TotalMilliseconds}
  }
  Close-Tab;Wait-Until {(Current).tabs.Count -eq 1 -and (Current).tabs[0] -ceq '00.md'} 'exact retained tab'
  Copy-All 'neutral';Start-Sleep -Seconds 5;Checkpoint $i 'closed-5'
 }
 Start-Sleep -Seconds 25;Checkpoint 3 'closed-30'
 if((Get-FileHash $note).Hash -cne $hash -or @(Get-ChildItem $profile -Filter draft.json -Recurse).Count -ne 0){throw 'Retirement or note byte oracle failed'}
}finally{Close-App}

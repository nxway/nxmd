param([int]$KiB,[string]$Style)
. "$env:INIT_LAB/scripts/audit/f4-lab.ps1"
. "$env:INIT_LAB/scripts/audit/f4-interaction.ps1"
Add-Type -Path "$env:INIT_LAB/scripts/memory/Counters.cs"
$v=(New-Item -ItemType Directory (Join-Path $root 'experiment')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$note=Join-Path $v '01.md'
python "$env:INIT_LAB/scripts/memory/fixture.py" $note $KiB $Style > (Join-Path $results 'fixture.json')
if($LASTEXITCODE){throw 'fixture failed'}
$src=[IO.File]::ReadAllText($note);$original=(Get-FileHash $note).Hash
$env:NXMD_HEAP_TRACE=Join-Path $results 'heap.jsonl'
function Point($phase){ $app.Refresh();Event 'point' @{phase=$phase;cpu=$app.TotalProcessorTime.TotalMilliseconds;private=$app.PrivateMemorySize64;ws=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count} }
Open-App $v @('00.md'); Copy-All 'neutral'; [MemWatch]::Start($app,(Join-Path $results 'process.csv'))
try{
 Point 'neutral';Click-Row 1 '01.md';Point 'session-open';Start-Sleep -Seconds 2;Point 'settled'
 foreach($s in 1..5){
  $t=[Diagnostics.Stopwatch]::StartNew();Key '^{HOME}';Key 'q';Key '+{LEFT}';[Windows.Forms.Clipboard]::SetText('sentinel');Key '^c'
  Wait-Until {Test-ClipboardText 'q'} 'edit select and exact clipboard'
  Event 'timed' @{op='edit-select-copy';ms=$t.Elapsed.TotalMilliseconds}
  Save-Exact $note ('q'+$src)
  $t.Restart();Key '^z';Save-Exact $note $src;Event 'timed' @{op='undo-save';ms=$t.Elapsed.TotalMilliseconds}
 }
 Point 'edited'
 $t=[Diagnostics.Stopwatch]::StartNew();Copy-All $src;Event 'timed' @{op='full-copy';ms=$t.Elapsed.TotalMilliseconds}
 Key '^{HOME}';Key '{PGDN}';Key '{PGDN}';Key '{PGUP}';Point 'page-keys-sent'
 Close-Tab;Start-Sleep -Seconds 5;Point 'closed-5'
 if((Get-FileHash $note).Hash -cne $original){throw 'Final bytes differ'}
}finally{[MemWatch]::Finish();Close-App}

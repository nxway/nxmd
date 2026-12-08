param([string]$Style)
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
Add-Type -Path "$PSScriptRoot/Counters.cs"
$v=(New-Item -ItemType Directory (Join-Path $root 'tagged')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$note=Join-Path $v '01.md'
python "$PSScriptRoot/fixture.py" $note 4096 $Style > (Join-Path $results 'fixture.json')
if($LASTEXITCODE){throw 'fixture'}
$src=[IO.File]::ReadAllText($note);$digest=(Get-FileHash $note).Hash
$env:NXMD_HEAP_TRACE=Join-Path $results 'heap.jsonl'
Open-App $v @('00.md');[MemWatch]::Start($app,(Join-Path $results 'process.csv'))
try{
 Copy-All 'neutral';Event 'phase' 'warm';Click-Row 1 '01.md';Start-Sleep -Seconds 5;Event 'phase' 'open-idle'
 Key '^{HOME}';Start-Sleep -Seconds 2;Event 'phase' 'before-edit';Key 'x';Save-Exact $note ('x'+$src);Event 'phase' 'saved'
 Key '^z';Save-Exact $note $src;Event 'phase' 'restored';Copy-All $src;Event 'phase' 'copied';Close-Tab
 Start-Sleep -Seconds 5;Event 'phase' 'closed-5';Start-Sleep -Seconds 25;Event 'phase' 'closed-30'
 if((Get-FileHash $note).Hash -ne $digest){throw 'Source mismatch after Undo'}
}finally{[MemWatch]::Finish();Close-App}

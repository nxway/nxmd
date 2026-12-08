param([Parameter(Mandatory)][string]$CaseId)
. "$env:MEMORY_LAB/scripts/audit/f4-lab.ps1"
. "$env:MEMORY_LAB/scripts/audit/f4-interaction.ps1"
Add-Type -Path "$env:MEMORY_LAB/scripts/memory/Counters.cs"
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class GuiCount {
    [DllImport("user32.dll", SetLastError=true)] public static extern uint GetGuiResources(IntPtr hProcess, uint flags);
}
'@
$kind,$size,$style = $CaseId.Split('-',3)
$v = (New-Item -ItemType Directory (Join-Path $root 'notes')).FullName
$alternate = (New-Item -ItemType Directory (Join-Path $root 'alternate')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'), 'neutral')
[IO.File]::WriteAllText((Join-Path $alternate '00.md'), 'alternate')
$note = Join-Path $v '01.md'
if ($size -eq 'dense') {
    $row = ('**bold** and *italic* with ~~strike~~, `code`, [heading](#title), [[Title]], é שלום 東京 👩‍💻 ' * 24)
    $text = "# Title`r`n`r`n" + (($row + "`r`n`r`n") * 12) + $row
    [IO.File]::WriteAllText($note,$text)
} else {
    python "$env:MEMORY_LAB/scripts/memory/fixture.py" $note $size $style > (Join-Path $results 'fixture.json')
    if ($LASTEXITCODE) {throw 'Fixture creation failed'}
    $text = [IO.File]::ReadAllText($note)
}
$sourceHash = (Get-FileHash $note).Hash
$edited = if ($size -eq 'dense') { $text + 'q' } else { 'q' + $text }
$position = if ($size -eq 'dense') { '^{END}' } else { '^{HOME}' }
Event 'fixture' @{sha=$sourceHash;bytes=(Get-Item $note).Length;case=$CaseId}
function Point([int]$cycle,[string]$phase) {
    $app.Refresh()
    $gdi = [GuiCount]::GetGuiResources($app.Handle,0)
    $user = [GuiCount]::GetGuiResources($app.Handle,1)
    if ($gdi -eq 0 -or $user -eq 0) {throw 'Invalid native GUI object counter for visible app'}
    Event 'checkpoint' @{cycle=$cycle;phase=$phase;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;threads=$app.Threads.Count;handles=$app.HandleCount;gdi=$gdi;user=$user;windows=[F4Window]::Visible($app.Id);cpu_ms=$app.TotalProcessorTime.TotalMilliseconds;drafts=@(Get-ChildItem $profile -Filter draft.json -Recurse).Count}
}
function Record([string]$op,[int]$index,[double]$ms,[double]$cpuBefore) {
    $app.Refresh()
    Event 'action' @{op=$op;index=$index;ms=$ms;cpu_ms=($app.TotalProcessorTime.TotalMilliseconds-$cpuBefore)}
    if ($ms -gt 15000) {throw "15 s action watchdog: $op"}
}
function Perform-Edits([int]$index) {
    [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    Key $position
    $app.Refresh(); $cpu = $app.TotalProcessorTime.TotalMilliseconds
    $watch = [Diagnostics.Stopwatch]::StartNew()
    Key 'q'; Key '+{LEFT}'; Key '^c'
    Wait-Until {Test-ClipboardText 'q'} 'exact edited grapheme on clipboard'
    Record 'edit-select-copy' $index $watch.Elapsed.TotalMilliseconds $cpu
    $cpu = $app.TotalProcessorTime.TotalMilliseconds
    $watch.Restart(); Save-Exact $note $edited
    Record 'save-edited' $index $watch.Elapsed.TotalMilliseconds $cpu
    $cpu = $app.TotalProcessorTime.TotalMilliseconds
    $watch.Restart(); Key '^z'; Save-Exact $note $text
    Record 'undo-save' $index $watch.Elapsed.TotalMilliseconds $cpu
    [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    $app.Refresh(); $cpu = $app.TotalProcessorTime.TotalMilliseconds
    $watch.Restart(); Key '^a'; Key '^c'
    Wait-Until {Test-ClipboardText $text} 'exact complete clipboard'
    $clip = $watch.Elapsed.TotalMilliseconds
    Key '^{END}'
    $end = $watch.Elapsed.TotalMilliseconds
    Record 'full-copy' $index $clip $cpu
    Record 'copy-through-end' $index $end $cpu
}
function Confirm-Neutral {
    Wait-Until {$s=Current; $s.active -eq 0 -and $s.tabs.Count -eq 1 -and $s.tabs[0] -ceq '00.md'} 'only neutral tab'
    Wait-Until {@(Get-ChildItem $profile -Filter draft.json -Recurse).Count -eq 0} 'draft retired'
    Copy-All 'neutral'
    if ((Read-SmokeSnapshot $note -Hash) -cne $sourceHash -or [F4Window]::Visible($app.Id) -ne 1) {throw 'Retained byte/window oracle failed'}
}
function Settled-Close([int]$cycle) {
    Close-Tab; Confirm-Neutral
    Pause-Audit 5; Point $cycle 'closed-5'
    Pause-Audit 25; Point $cycle 'closed-30'
    Pause-Audit 90; Point $cycle 'closed-120'
}
$resources = $null
try {
    Open-App $v @('00.md'); Copy-All 'neutral'
    [MemWatch]::Start($app,(Join-Path $results 'fast.csv'))
    $resources = Sample 'resources' 3600
    Wait-Until {Test-Path (Join-Path $results 'resources.csv')} 'resource sampler'
    Point 0 'neutral'
    if ($kind -eq 'cold') {
        # Each reopen must retire its tab before another open; the OS file cache stays warm.
        for ($i=-2; $i -lt 20; $i++) {
            $app.Refresh(); $cpu = $app.TotalProcessorTime.TotalMilliseconds
            $watch = [Diagnostics.Stopwatch]::StartNew(); Click-Row 1 '01.md'
            $sessionMs = $watch.Elapsed.TotalMilliseconds
            Copy-All $text
            $totalMs = $watch.Elapsed.TotalMilliseconds
            Record 'open-to-session' $i $sessionMs $cpu
            Record 'open-to-full-copy-through-end' $i $totalMs $cpu
            Close-Tab; Confirm-Neutral
        }
    } elseif ($kind -eq 'retire') {
        Click-Row 1 '01.md'; Pause-Audit 120; Point 0 'open-120'
        Perform-Edits -3; Settled-Close 0
        foreach ($cycle in 1..3) {
            Click-Row 1 '01.md'; Pause-Audit 2
            Perform-Edits $cycle; Settled-Close $cycle
        }
        Switch-Vault $alternate; Point 3 'replaced'; Pause-Audit 5; Point 3 'replaced-5'
    } elseif ($kind -eq 'edit') {
        Click-Row 1 '01.md'; Pause-Audit 2; Copy-All $text; Point 0 'open'
        for ($i=-2; $i -lt 20; $i++) {Perform-Edits $i}
        Close-Tab; Confirm-Neutral; Point 0 'closed'
    } else {throw "Unknown case $CaseId"}
    if ((Get-FileHash $note).Hash -cne $sourceHash) {throw 'Final source differs'}
    Event 'verified-source' @{sha=$sourceHash;bytes=(Get-Item $note).Length}
    Close-App
} catch {
    Save-FailureEvidence $note $CaseId $_.Exception.Message
    throw
} finally {
    if ($app -and !$app.HasExited) {$app.Kill(); $app.WaitForExit()}
    [MemWatch]::Finish(); Join-Collector $resources 'resources'; Capture-Lab
}

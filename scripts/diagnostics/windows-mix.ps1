# Dot-sourced by windows-smoke in an isolated installation. Each step has its own byte oracle.
$seed = 20261208
$rng = [Random]::new($seed)
$expected = $text
Wait-SmokeForeground $mainWindow
[Windows.Forms.Clipboard]::SetText('initial copy sentinel')
Assert-EditorText $expected
$undo = [Collections.Generic.Stack[string]]::new()
$redo = [Collections.Generic.Stack[string]]::new()
function Gesture([string]$keys) { [Windows.Forms.SendKeys]::SendWait($keys) }
function Record-Step($entry) {
    $entry | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'journal.jsonl')
}
for($i=0; $i -lt 96; $i++) {
    $kind = @('append','prepend','undo','redo','find','quick','save','copy')[$rng.Next(8)]
    if (($kind -eq 'undo' -and !$undo.Count) -or ($kind -eq 'redo' -and !$redo.Count)) { $kind='append' }
    $watch=[Diagnostics.Stopwatch]::StartNew()
    Record-Step @{step=$i; state='attempt'; seed=$seed; kind=$kind}
    switch ($kind) {
        {$_ -in 'append','prepend'} {
            $token=@('東','🙂','é','ש','ю','q')[$rng.Next(6)] + "$i "
            $undo.Push($expected)
            $redo.Clear()
            if ($kind -eq 'prepend') {Gesture '^{HOME}'; $expected=$token+$expected}
            else {Gesture '^{END}'; $expected+=$token}
            [Windows.Forms.Clipboard]::SetText($token)
            Gesture '^v'
        }
        'undo' { $redo.Push($expected); $expected=$undo.Pop(); Gesture '^z' }
        'redo' { $undo.Push($expected); $expected=$redo.Pop(); Gesture '^y' }
        'find' {Gesture '^f'; Gesture '^a'; Gesture 'Native'; Gesture '{ENTER}'; Gesture '{ESC}'}
        'quick' {Gesture '^p'; Gesture 'absent987'; Gesture '{ESC}'}
        'save' {Gesture '^s'; Wait-SavedText $note $expected 'Explicit save'}
    }
    # For pasted tokens the original clipboard is deliberately distinct from the full note.
    if ([Windows.Forms.Clipboard]::GetText() -ceq $expected) {
        [Windows.Forms.Clipboard]::SetText("sentinel-$i")
    }
    Assert-EditorText $expected
    Record-Step @{step=$i; state='verified'; kind=$kind; elapsedMs=$watch.Elapsed.TotalMilliseconds; hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))}
}
Gesture '^s'
Wait-SavedText $note $expected 'Final model'
$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
if ((Get-FileHash $note).Hash -cne $hash) {throw 'Final persisted bytes differ'}

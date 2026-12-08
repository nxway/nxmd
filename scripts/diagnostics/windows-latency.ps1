# Causal receipts on one disposable note. No timing is inferred from SendWait returning.
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'latency')).FullName
$path=Join-Path $v 'sample.md'
$base="original 日本語"
[IO.File]::WriteAllText($path,$base)
$expected=$base
$clock=[Diagnostics.Stopwatch]::StartNew()
try {
    Open-App $v @('sample.md')
    Copy-All $base
    Event 'startup-through-copy' $clock.Elapsed.TotalMilliseconds
    foreach($i in 1..24) {
        Start-Sleep -Milliseconds 1100
        $old=$expected
        $key=[string][char](97+$i%26)
        $expected+=$key
        [Windows.Forms.Clipboard]::SetText('sentinel')
        $clock.Restart()
        Key $key;Key '+{LEFT}';Key '^c'
        Wait-Until {Test-ClipboardText $key} 'native input selection copy'
        $inputMs=$clock.Elapsed.TotalMilliseconds
        $found=$false
        do {
            $file=Get-ChildItem (Join-Path $profile 'recovery-v1') -Recurse -Filter draft.json | Select-Object -First 1
            if ($file) {
                $snapshot=Read-SmokeSnapshot $file.FullName
                if ($snapshot) {$draft=($snapshot|ConvertFrom-Json).draft; if($draft.text -ceq $expected -and $draft.note -ceq 'sample.md') {$found=$true;break}}
            }
            Start-Sleep -Milliseconds 12
        }while($clock.Elapsed.TotalMilliseconds -lt 900)
        $checkpointMs=if($found){$clock.Elapsed.TotalMilliseconds}
        $clock.Restart();Key '^s'
        Wait-Until {(Read-SmokeSnapshot $path) -ceq $expected} 'save source'
        $saveMs=$clock.Elapsed.TotalMilliseconds
        $clock.Restart();Key '^z';Copy-All $old
        $undoMs=$clock.Elapsed.TotalMilliseconds
        $clock.Restart();Key '^y';Copy-All $expected
        $redoMs=$clock.Elapsed.TotalMilliseconds
        Event 'timed' @{i=$i;inputCopyMs=$inputMs;checkpointMs=$checkpointMs;explicitSaveAckMs=$saveMs;undoCopyMs=$undoMs;redoCopyMs=$redoMs}
    }
    Save-Exact $path $expected
    Close-App
} finally {
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}

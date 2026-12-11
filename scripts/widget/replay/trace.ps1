# This second batch runs after the original score and matched close checkpoints.
# Sequence sampling reads only the Windows sequence number and owner PID. It never opens the clipboard.
function Trace-Action([int]$index,[string]$op,[double]$ms) {
    @{index=$index;op=$op;ms=$ms} | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'supplement-actions.jsonl')
    if($ms -gt 15000){throw "Supplementary 15 s watchdog: $op"}
}
function Copy-WidgetText([string]$text) {
    [ReplayObserver]::Mark('sentinel-start')
    [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    [ReplayObserver]::Mark('sentinel-done')
    [ReplayObserver]::Mark('select-start'); Send-WidgetKeys '^a'; [ReplayObserver]::Mark('select-return')
    [ReplayObserver]::Mark('copy-start'); Send-WidgetKeys '^c'; [ReplayObserver]::Mark('copy-return')
    Await-Widget {
        [ReplayObserver]::Mark('read-start')
        $ok=Test-WidgetClip $text
        if($ok){[ReplayObserver]::Mark('read-exact')}else{[ReplayObserver]::Mark('read-miss')}
        $ok
    } 'exact complete clipboard text'
}

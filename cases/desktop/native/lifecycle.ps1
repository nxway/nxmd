# Settled closed-panel observations. This is a focused lifecycle control,
# separate from long-duration F4 budgets. No end-to-end latency claims.
function Test-Lifecycle {
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Start-Sleep -Seconds 2
    Save-Frame 'cold'
    foreach ($n in 1..10) {
        Open-Settings
        Invoke-Panel 425 138
        Assert-Pixel '343434' ($left+127) ($top+65)
        Invoke-Panel 70 101
        Invoke-Panel 803 117
        Send-Keys '{ESC}'
        Assert-Canvas '171717'
        Assert-Pristine
        Save-Frame "closed-$n"
    }
    Start-Sleep -Seconds 6
    Save-Frame 'idle-6'
    Start-Sleep -Seconds 14
    Save-Frame 'idle-20'
    Assert-Pristine
    Stop-NativeApp
}

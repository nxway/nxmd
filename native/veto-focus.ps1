# Reproduce S5-IA-03 with a conflict in the tab that did not own Settings.
function Test-BackgroundVeto([string]$dismiss) {
    Start-NativeApp
    Send-Keys '^{END}'
    Assert-Focus
    [Windows.Forms.SendKeys]::SendWait('x')
    [IO.File]::WriteAllText($note,'external')
    Send-Keys '^s'
    Wait-Check 'background conflict checkpoint' {
        $file=Get-RecoveryFile
        $file -and (Read-SmokeSnapshot $file | ConvertFrom-Json).draft.text -ceq 'originalx'
    }
    Invoke-Click ($client.X+552) ($client.Y+21)
    Wait-Check 'other tab owns session' { (Read-SmokeSnapshot $session | ConvertFrom-Json).active -eq 1 }
    Send-Keys '^a'
    if ((Get-Selection) -cne '# Weather'){ throw 'Wrong background tab' }
    Send-Keys '{HOME}'
    Open-Settings
    Invoke-Panel 581 138
    Send-Close
    Wait-Check 'veto selected conflict' { (Read-SmokeSnapshot $session | ConvertFrom-Json).active -eq 0 }
    Save-Frame 'veto-selected-conflict'
    Assert-Pixel 'DCDCDC' ($left+127) ($top+65)
    Send-Keys $dismiss
    Send-Keys 'z'
    Send-Keys '^a'
    $observed=Get-Selection
    if ($observed -cne 'originalxz'){throw 'Dismissal did not give next key to the active editor'}
    Save-Frame 'typed-in-conflict'
    if ($dismiss -eq '^s') {
        $saved=Read-Preferences 'saved' 'bright'
    } elseif (Test-Path $prefs) {throw 'Cancel published settings'}
    Invoke-Click ($client.X+545) ($client.Bottom-51)
    Wait-Check 'retained edited checkpoint' {
        $file=Get-RecoveryFile
        $file -and (Read-SmokeSnapshot $file | ConvertFrom-Json).draft.text -ceq 'originalxz'
    }
    Send-Keys '^a'
    if ((Get-Selection) -cne 'external'){throw 'Disk copy unavailable'}
    Stop-NativeApp
    if ([IO.File]::ReadAllText($note) -cne 'external' -or
        (Get-Content (Get-RecoveryFile) -Raw | ConvertFrom-Json).draft.text -cne 'originalxz') {
        throw 'Disk copy or recovery changed'
    }
}

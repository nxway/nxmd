function Get-RecoveryFile {
    $drafts=@(Get-ChildItem "$config/recovery-v1" -File -Recurse -Filter draft.json -ErrorAction SilentlyContinue)
    if ($drafts.Count -gt 1){throw 'Unexpected additional draft'}
    if ($drafts.Count -eq 1){return $drafts[0].FullName}
}
function Get-Auxiliary([string]$suffix) {
    Wait-Check "owned $suffix" {
        $h=[S5Gui]::GetForegroundWindow()
        [S5Gui]::Owner($h) -eq $proc.Id -and [S5Gui]::Title($h).EndsWith($suffix)
    }
    $h=[S5Gui]::GetForegroundWindow()
    Assert-Focus $h
    Write-Observation 'auxiliary' @{title=$suffix;hwnd=$h.ToInt64()}
    if(![S5Gui]::MoveWindow($h,7,9,735,460,$true)){throw 'Failed to place auxiliary'}
    return $h
}
function Assert-Auxiliary([IntPtr]$handle,[string]$color,[string]$name) {
    Set-NativeFocus $handle
    Save-Frame $name $handle
    $bounds=Get-ClientBounds $handle
    Assert-Pixel $color ($bounds.X+390) ($bounds.Bottom-50) $handle
}
function Test-NoteVeto {
    # Disk and recovery views outlive the workspace. A veto must keep its
    # preview, then a later successful close must release that same preview.
    Start-NativeApp 'dark'
    Assert-Canvas '202020'
    Send-Keys '^{END}'
    Assert-Focus
    [Windows.Forms.SendKeys]::SendWait('x')
    [IO.File]::WriteAllText($note,'external')
    Send-Keys '^s'
    Wait-Check 'conflict checkpoint' {
        $file=Get-RecoveryFile
        $file -and (Read-SmokeSnapshot $file | ConvertFrom-Json).draft.text -ceq 'originalx'
    }
    $external=Read-SmokeSnapshot $note -Hash
    Save-Frame 'conflict'
    Invoke-Click ($client.X+300) ($client.Bottom-51)
    $disk=Get-Auxiliary 'Disk version'
    Assert-Auxiliary $disk '202020' 'disk-base'
    Set-NativeFocus $hwnd
    Open-Settings
    Invoke-Panel 581 138
    Send-Close
    Wait-Check 'logged dirty-note veto' {
        @(Get-ChildItem "$install/data/logs" -File -Filter '*.log' | Where-Object {
            (Read-SmokeSnapshot $_.FullName) -match 'Window close blocked by unsaved note'
        }).Count -gt 0
    }
    Save-Frame 'veto'
    Assert-Auxiliary $disk 'FAFAFA' 'disk-veto'
    Set-NativeFocus $hwnd
    Send-Keys '{ESC}'
    Assert-Auxiliary $disk '202020' 'disk-cancel'
    Set-NativeFocus $hwnd
    Invoke-Click ($client.X+545) ($client.Bottom-51)
    Save-Frame 'reloaded'
    Send-Keys '^a'
    if ((Get-Selection) -cne 'external'){throw 'Reload failed'}
    Send-Keys '^+r'
    $review=Get-Auxiliary 'Recovered draft'
    if ($review -eq $disk){throw 'Expected independent recovery window'}
    Assert-Auxiliary $review '202020' 'review-base'
    $file=Get-RecoveryFile
    $checkpoint=Read-SmokeSnapshot $file -Hash
    if ((Read-SmokeSnapshot $file | ConvertFrom-Json).draft.text -cne 'originalx'){throw 'Lost recovery bytes'}
    Set-NativeFocus $hwnd
    Open-Settings
    Invoke-Panel 581 138
    Save-Frame 'preview'
    Assert-Auxiliary $review 'FAFAFA' 'review-preview'
    Assert-Auxiliary $disk 'FAFAFA' 'disk-preview'
    Set-NativeFocus $hwnd
    Send-Close
    Wait-Check 'workspace retirement' { ![S5Gui]::IsWindowVisible($hwnd) }
    Assert-Auxiliary $disk '202020' 'disk-surviving'
    Assert-Auxiliary $review '202020' 'review-surviving'
    Send-Close $disk
    Wait-Check 'disk window retirement' { ![S5Gui]::IsWindowVisible($disk) }
    Send-Close $review
    Confirm-Exit
    Write-Observation 'recovery' @{external=$external;checkpoint=$checkpoint}
    if ((Read-SmokeSnapshot $note -Hash) -ne $external -or (Read-SmokeSnapshot $note) -cne 'external' -or
        (Read-SmokeSnapshot $file -Hash) -ne $checkpoint -or (Test-Path $prefs)){throw 'Note, checkpoint or settings changed'}
}
function Get-ClosePrompt([string]$step) {
    Send-Close
    Wait-Check 'workspace close decision' {
        $d=[S5Gui]::GetForegroundWindow()
        $d -ne $hwnd -and [S5Gui]::Owner($d) -eq $proc.Id -and [S5Gui]::Button($d,'Keep open') -ne 0
    }
    $d=[S5Gui]::GetForegroundWindow()
    Assert-Focus $d
    Save-Frame $step $d
    foreach($name in 'Keep open','Retry','Close without saving workspace'){
        if ([S5Gui]::Button($d,$name) -eq 0){throw "Missing decision $name"}
    }
    Write-Observation 'workspace-decision' @{hwnd=$d.ToInt64();step=$step}
    return $d
}
function Invoke-Decision([IntPtr]$dialog,[string]$name) {
    Assert-Focus $dialog
    $button=[S5Gui]::Button($dialog,$name)
    if (!$button){throw "Missing '$name'"}
    Write-Observation 'answer' $name
    [void][S5Gui]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
}
function Test-WorkspaceDecision([string]$answer) {
    Start-NativeApp
    $prior=Read-SmokeSnapshot $session -Hash
    $held=[IO.File]::Open($session,'Open','Read',[IO.FileShare]::ReadWrite)
    try{
        Send-Keys '^+l'
        Open-Settings
        Invoke-Panel 581 138
        Save-Frame 'before-decision'
        Assert-Pixel 'DCDCDC' ($left+127) ($top+65)
        $dlg=Get-ClosePrompt 'keep'
        Invoke-Decision $dlg 'Keep open'
        Wait-Check 'veto returns to Settings' { [S5Gui]::GetForegroundWindow() -eq $hwnd -and ![S5Gui]::IsWindowVisible($dlg) }
        Save-Frame 'kept'
        Assert-Pixel 'DCDCDC' ($left+127) ($top+65)
        Assert-Pristine
        $dlg=Get-ClosePrompt 'second'
        $held.Dispose()
        $held=$null
        Start-Sleep -Milliseconds 1200
        if ((Read-SmokeSnapshot $session -Hash) -ne $prior){throw 'Published while prompting'}
        Invoke-Decision $dlg $answer
        Confirm-Exit
        Assert-Pristine
        if ($answer -eq 'Retry'){
            if ((Get-Content $session -Raw | ConvertFrom-Json).sidebar_visible){throw 'Retry dropped latest sidebar state'}
        } elseif ((Read-SmokeSnapshot $session -Hash) -ne $prior){throw 'Discard published pending session changes'}
    } finally { if ($held){$held.Dispose()} }
}

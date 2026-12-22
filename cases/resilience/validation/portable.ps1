function Test-BadSession {
    $changed=switch($case) {
       'session-broken' {'{"version":5,"vault":'}
       'session-future' {(Read-SmokeSnapshot $session).Replace('"version": 5','"version": 225')}
       'session-duplicate' {(Read-SmokeSnapshot $session).Replace('"version": 5','"version": 5, "version": 5')}
    }
    if ($changed -ceq (Read-SmokeSnapshot $session)){throw 'Invalid fixture'}
    [IO.File]::WriteAllText($session,$changed)
    $digest=Get-Sha $changed
    Copy-Item $session "$out/input.json"
    Start-Subject
    $button=[S5Gui]::Button($hwnd,'OK')
    if(!$button){throw 'No startup refusal'}
    Save-Frame 'refused'
    [void][S5Gui]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    if(!$proc.WaitForExit(7000) -or $proc.ExitCode -ne 1){throw 'Expected fatal startup refusal'}
    Stop-Meter
    Write-Observation 'invalid-session-refused' @{code=1;sha=$digest}
    Require-File $session $digest
    Require-File $note $sourceHash
}
function Test-Preferences {
    foreach($bad in '{"version":','{"version":999,"new":["do not overwrite"]}'){
        [IO.File]::WriteAllText($prefs,$bad)
        $h=Get-Sha $bad
        Start-Subject
        Check-Copy $sourceText
        Open-Settings
        Invoke-Panel 425 138
        Input-Key '^s' 220
        Save-Frame "refused-settings-$launch"
        Require-File $prefs $h
        Input-Key '{ESC}' 180
        Assert-Canvas '171717'
        Check-Copy $sourceText
        Stop-Subject
        Require-File $prefs $h
        Require-File $note $sourceHash
    }
}
function Test-BadDraft {
    $dir=(New-Item -ItemType Directory -Force "$config/recovery-v1/doc-orphan").FullName
    [IO.File]::WriteAllText("$dir/lease",'')
    [IO.File]::WriteAllText("$dir/draft.json",'{"draft":')
    $bad=Get-Sha '{"draft":'
    foreach($n in 1,2){
        Start-Subject
        Check-Copy $sourceText
        Input-Key '^+r' 280
        Save-Frame "bad-draft-$n"
        Stop-Subject
        Require-File $note $sourceHash
        Require-File "$dir/draft.json" $bad
    }
}
function Test-SessionAction {
    Start-Subject
    Check-Copy $sourceText
    $held=$null
    if($case -eq 'session-conflict'){
        $new=(Read-SmokeSnapshot $session)+"`r`n`r`n"
        [IO.File]::WriteAllText($session,$new)
        $before=Get-Sha $new
    }else{
        $held=[IO.File]::Open($session,'Open','Read',[IO.FileShare]::ReadWrite)
        $before=Read-SmokeSnapshot $session -Hash
    }
    try{
        Send-Keys '^+l'
        $dlg=Get-ClosePrompt 'keep-open'
        Invoke-Decision $dlg 'Keep open'
        Wait-Check 'main remains open' {[S5Gui]::GetForegroundWindow() -eq $hwnd -and ![S5Gui]::IsWindowVisible($dlg)}
        Require-File $session $before
        Input-Key '^{END}';Paste-Literal $tail
        Save-Bytes $note $edited
        Require-None
        Require-File $session $before
        $dlg=Get-ClosePrompt 'final-decision'
        if($held){
            $held.Dispose()
            $held=$null
            Require-File $session $before
            Invoke-Decision $dlg 'Retry'
        }else{
            Invoke-Decision $dlg 'Close without saving workspace'
        }
        Confirm-Exit
        Stop-Meter
    }finally{if($held){$held.Dispose()}}
    if($case -eq 'session-conflict'){
        Require-File $session $before
    }elseif((Read-Session).sidebar_visible){throw 'Retry dropped latest state'}
    Require-File $note (Get-Sha $edited)
    Start-Subject
    Check-Copy $edited
    Require-Session @($label) 0 ($case -eq 'session-conflict')
    Stop-Subject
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

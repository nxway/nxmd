# This recovery record is real, owned by the first process throughout.
$mainId=$app.MainWindowHandle
function Live-Proof {
    # Release retains exclusive ownership of the zero-byte lease. Get-FileHash
    # asks for incompatible sharing. Require a live, exactly empty stream with
    # the existing handle, then compare its unique empty-content SHA-256.
    $files=@($note,"$v/Other.md","$n/Probe.md","$slot/draft.json")
    $hashes=@($files|ForEach-Object {(Get-FileHash -LiteralPath $_).Hash})
    $stream=[IO.File]::Open("$slot/lease",'Open','Read',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try {
        if($stream.Length -ne 0){throw 'unexpected live lease contents'}
        $hashes+=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([byte[]]@()))
    } finally { $stream.Dispose() }
    return $hashes -join '/'
}
$beforeReview=Live-Proof
if($beforeReview -cne $initial){throw 'live proof changed before review'}
Start-Observer
Key '^+r'
Wait-Until {
    $candidate=[F4Window]::GetForegroundWindow()
    if($candidate -eq $mainId){return $false}
    [uint32]$ownerPid=0
    [void][F4Window]::GetWindowThreadProcessId($candidate,[ref]$ownerPid)
    $label=[Text.StringBuilder]::new(192)
    [void][NativeSmoke]::GetWindowText($candidate,$label,192)
    $ownerPid -eq $app.Id -and $label.ToString() -ceq 'NXMD — Recovered draft'
} 'own recovery review'
$otherWindow=[F4Window]::GetForegroundWindow()
[void][Wnd]::Move($otherWindow,67,101,718,400)
Start-Sleep -Milliseconds 1000
Event 'review' @{hwnd=$otherWindow.ToInt64();main=$mainId.ToInt64();placement=[Wnd]::Bounds($otherWindow);renames=$watcher.Read()}
Check-Lease $slot
Frame 'moved-review'
[void][F4Window]::PostMessage($otherWindow,16,[IntPtr]::Zero,[IntPtr]::Zero)
Wait-Until {![Wnd]::IsWindowVisible($otherWindow) -and [F4Window]::GetForegroundWindow() -eq $mainId} 'closed review'
if((Live-Proof) -cne $beforeReview -or $watcher.Read().Count -ne 0 -or !(Match-Placement (Current) 1)){throw 'auxiliary state affected workspace or draft'}

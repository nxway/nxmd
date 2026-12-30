# Validation-only. Create an actual draft on the test installation *before*
# the measured restart. No synthesized, edited or substituted recovery record.
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class S7Window {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder text, int len);
  [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
}
'@
function Wait-Until($App, [ScriptBlock]$Condition, [string]$Failure, [int]$Seconds=10) {
    $clock=[Diagnostics.Stopwatch]::StartNew()
    do {
        $App.Refresh()
        if ($App.HasExited) { throw "Unexpected exit in $Failure" }
        if (& $Condition) { return }
        Start-Sleep -Milliseconds 25
    } while ($clock.Elapsed.TotalSeconds -lt $Seconds)
    throw $Failure
}
function Confirm-Buffer($App, [string]$Expected) {
    $seq=[S7Window]::GetClipboardSequenceNumber()
    [Windows.Forms.SendKeys]::SendWait('^a')
    [Windows.Forms.SendKeys]::SendWait('^c')
    Wait-Until $App {
        try {
            [S7Window]::GetClipboardSequenceNumber() -ne $seq -and [Windows.Forms.Clipboard]::GetText() -ceq $Expected
        } catch [Runtime.InteropServices.ExternalException] { $false }
    } "Editor clipboard did not match $Expected"
}
function Get-Drafts {
    Get-ChildItem (Join-Path $config 'recovery-v1') -Filter 'draft.json' -Recurse -File |
        Where-Object { $_.Directory.Name.StartsWith('doc-') }
}
function Confirm-Lease($Receipt, [bool]$Held) {
    $lease=[IO.File]::Open($Receipt.lease,'Open','ReadWrite',[IO.FileShare]7)
    try {
        $locked=$false
        try { $lease.Lock(0,1); $lease.Unlock(0,1) } catch [IO.IOException] {
            if (($_.Exception.GetBaseException().HResult -band 65535) -ne 33) { throw }
            $locked=$true
        }
        if ($locked -ne $Held) {throw "Recovery lease mismatch, expected held=$Held"}
        $Receipt.leases+=@{held=$locked;utc=[DateTime]::UtcNow.ToString('o')}
    } finally { $lease.Dispose() }
}
function Confirm-Retained($Receipt) {
    $files=@(Get-Drafts)
    if ($files.Count -ne 1 -or $files[0].FullName -ine $Receipt.path -or
        (Get-FileHash $Receipt.path).Hash -cne $Receipt.sha256) {throw 'Expected one unchanged generation'}
    if (Test-Path (Join-Path $config 'session.json')) {throw 'Standalone launch persisted a workspace'}
}
function New-CrashRecord($Receipt) {
    $one=$two=$noteLock=$draftLock=$null
    try {
        # Deny only the two replacements in this preparatory process. The
        # second-generation denial starts *after* verifying the first draft.
        $noteLock=[IO.File]::Open($note,'Open','Read','Read')
        $one=Start-Process $exe -ArgumentList ('"'+$note+'"') -WorkingDirectory $scratch -PassThru
        $Receipt.pid=$one.Id
        Wait-Until $one { $one.MainWindowHandle -ne 0 } 'Crash fixture did not launch' 35
        Start-Sleep -Seconds 1 # Match the existing startup fixture before keyboard input.
        if ($one.MainModule.FileName -ine $exe -or (Get-FileHash $exe).Hash -ne $identity.sha256) {throw 'Wrong crash subject'}
        $shell=New-Object -ComObject WScript.Shell
        if ([S7Window]::GetForegroundWindow() -ne $one.MainWindowHandle -and !$shell.AppActivate($one.Id)) {throw 'Cannot focus crash fixture'}
        Wait-Until $one { [S7Window]::GetForegroundWindow() -eq $one.MainWindowHandle } 'Missing editor focus'
        Confirm-Buffer $one 'controlled'
        [Windows.Forms.SendKeys]::SendWait('^{END}')
        [Windows.Forms.SendKeys]::SendWait('d')
        Wait-Until $one { @(Get-Drafts).Count -eq 1 } 'First generation not published'
        $Receipt.path=@(Get-Drafts)[0].FullName
        $deadline=[DateTime]::UtcNow.AddSeconds(3)
        do {
            try { $draftLock=[IO.File]::Open($Receipt.path,'Open','Read','Read') }
            catch [IO.IOException] {
                if (($_.Exception.GetBaseException().HResult -band 65535) -ne 32 -or [DateTime]::UtcNow -gt $deadline) { throw }
                Start-Sleep -Milliseconds 10
            }
        } until ($draftLock)
        $Receipt.sha256=(Get-FileHash $Receipt.path).Hash
        $record=Get-Content $Receipt.path -Raw | ConvertFrom-Json
        $d=$record.draft
        $Receipt.firstUtc=[DateTime]::UtcNow.ToString('o')
        $Receipt.generation=$d.generation
        $Receipt.lease=Join-Path (Split-Path $Receipt.path) 'lease'
        if ($d.version -ne 1 -or $d.generation -lt 1 -or $d.text -cne 'controlledd' -or
            $d.note -ine (Split-Path -Leaf $note) -or $d.vault -ine $vault -or
            $d.baseline -ne (Get-FileHash $note).Hash -or
            $record.text_sha256 -ne [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes('controlledd')))) {
            throw 'Unexpected first draft ownership or payload'
        }
        Copy-Item $Receipt.path "$raw/first-draft.json"
        Confirm-Lease $Receipt $true
        # Reopen the *same* dirty editor via the authenticated second launcher.
        if ((Get-FileHash $exe).Hash -ne $identity.sha256) { throw 'Launcher identity changed' }
        $two=Start-Process $exe -ArgumentList ('"'+$note+'"') -WorkingDirectory $scratch -PassThru
        $Receipt.duplicatePid=$two.Id
        if (!$two.WaitForExit(15000) -or $two.ExitCode) { throw 'Duplicate file handoff failed' }
        $Receipt.duplicateExit=$two.ExitCode
        if ([S7Window]::GetForegroundWindow() -ne $one.MainWindowHandle -and !$shell.AppActivate($one.Id)) {throw 'Could not refocus after handoff'}
        Wait-Until $one { [S7Window]::GetForegroundWindow() -eq $one.MainWindowHandle } 'Wrong handoff focus'
        Confirm-Buffer $one 'controlledd'
        [Windows.Forms.SendKeys]::SendWait('^{END}')
        [Windows.Forms.SendKeys]::SendWait('z')
        Confirm-Buffer $one 'controlleddz'
        $Receipt.unpublished='controlleddz'
        $Receipt.killUtc=[DateTime]::UtcNow.ToString('o')
        $one.Kill()
        if (!$one.WaitForExit(10000)) {throw 'Forced exit did not complete'}
        $Receipt.exitCode=$one.ExitCode
        Confirm-Retained $Receipt
        Confirm-Lease $Receipt $false
        if ([Convert]::ToHexString([IO.File]::ReadAllBytes($note)) -cne $identity.originalHex) { throw 'Source changed before commit' }
        $Receipt.complete=$true
    } catch {
        $Receipt.error=$_.Exception.Message
        throw
    } finally {
        foreach ($app in $one,$two) {if ($app -and !$app.HasExited) { $app.Kill(); $app.WaitForExit() }}
        if ($draftLock) { $draftLock.Dispose() }
        if ($noteLock) { $noteLock.Dispose() }
        $Receipt | ConvertTo-Json -Depth 6 | Set-Content "$result/crash.json"
    }
}
function Confirm-Recovery($App, $Receipt) {
    $main=$App.MainWindowHandle
    Wait-Until $App { [S7Window]::GetForegroundWindow() -eq $main } 'Missing restart focus'
    Confirm-Buffer $App 'controlled'
    Confirm-Retained $Receipt
    Confirm-Lease $Receipt $true
    [Windows.Forms.SendKeys]::SendWait('^+r')
    Wait-Until $App {
        $h=[S7Window]::GetForegroundWindow()
        [uint32]$owner=0
        $title=[Text.StringBuilder]::new(256)
        [void][S7Window]::GetWindowThreadProcessId($h,[ref]$owner)
        [void][S7Window]::GetWindowText($h,$title,256)
        $h -ne $main -and $owner -eq $App.Id -and $title.ToString().EndsWith('Recovered draft')
    } 'Missing recovered editor'
    Confirm-Buffer $App 'controlledd'
    $Receipt.reviewed='controlledd'
    [Windows.Forms.SendKeys]::SendWait('%{F4}')
    Wait-Until $App { [S7Window]::GetForegroundWindow() -eq $main } 'Recovery close did not return control'
    Confirm-Buffer $App 'controlled'
    Confirm-Retained $Receipt
}

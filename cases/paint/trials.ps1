# Runs after the pinned fixture is opened and the native client is resized.
$fixtureHash=(Get-FileHash $geoPath -Algorithm SHA256).Hash
$expectedHash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($geometry)))
if ($expectedHash -cne $fixtureHash) {throw 'Original fixture byte mismatch'}
$primary=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$sampled=$env:NXMD_TIMING_LANE -ne 'control'
$firstFailures=0
foreach ($trial in 1..4) {
    $dir=New-Item -ItemType Directory -Path (Join-Path $resultDir.FullName "trial-$trial")
    if ($trial -gt 1) {
        # Warm trials start only after the previous visible selection has cleared.
        [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
        Wait-ImageCondition {
            $clean=Capture-Images ''
            try {
                try { $null=[SelectionQA]::Bands($clean,$mainWindow,850,$false); return $false }
                catch { if ($_.Exception.Message -like '*Too few native highlight bands: 0*') {return $true}; throw }
            } finally { $clean.Dispose() }
        } 'Warm reset did not present an unselected line'
    }
    $rec=[ordered]@{trial=$trial; lane=$env:NXMD_TIMING_LANE; session_pid=$process.Id; hwnd=$mainWindow.ToInt64(); frequency=[PaintClock]::Hz; source_before=$fixtureHash; expected=$plain}
    $timeline=[PaintClock]::new($mainWindow,$primary.Width,$primary.Height,$sampled)
    try {
        & {
            $resultDir=$dir
            $rec.home_start=[PaintClock]::Now()
            [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
            $rec.select_start=[PaintClock]::Now()
            [System.Windows.Forms.SendKeys]::SendWait('+{END}')
            [System.Windows.Forms.Clipboard]::SetText('before plain selection')
            $rec.sentinel_seq=[PaintClock]::GetClipboardSequenceNumber()
            $rec.copy_start=[PaintClock]::Now()
            [System.Windows.Forms.SendKeys]::SendWait('^c')
            $rec.copy_return=[PaintClock]::Now()
            Wait-ImageCondition { [System.Windows.Forms.Clipboard]::GetText() -ceq $plain } 'Plain Unicode source selection mismatch'
            $rec.clip_observed=[PaintClock]::Now()
            $rec.exact_seq=[PaintClock]::GetClipboardSequenceNumber()
            $shot=Capture-Images 'qa-selection-plain.png'
            $rec.first_start=$script:frameStart; $rec.first_end=$script:frameEnd
            try {
                $edges=[SelectionQA]::Bands($shot,$mainWindow,850,$false)
                $rec.first_pass=$true; $rec.edges=@($edges)
            } catch {
                $rec.first_pass=$false; $rec.first_error=$_.Exception.Message
                $late=Capture-Images 'failure.png'
                $rec.exception_start=$script:frameStart; $rec.exception_end=$script:frameEnd
                try { $rec.exception_edges=@([SelectionQA]::Bands($late,$mainWindow,850,$false)) }
                catch { $rec.exception_error=$_.Exception.Message } finally { $late.Dispose() }
            } finally { $shot.Dispose() }
            # Observe a fixed one second of quiescence regardless of the initial verdict.
            Start-Sleep -Milliseconds 1000
            $last=Capture-Images 'settled.png'
            $rec.last_start=$script:frameStart; $rec.last_end=$script:frameEnd
            try {$rec.last_edges=@([SelectionQA]::Bands($last,$mainWindow,850,$false));$rec.last_pass=$true}
            catch {$rec.last_error=$_.Exception.Message;$rec.last_pass=$false} finally {$last.Dispose()}
            $rec.final_clip=[System.Windows.Forms.Clipboard]::GetText()
            $rec.active=(Active-ImagePath)
            $rec.foreground=[PaintClock]::GetForegroundWindow().ToInt64()
        }
    } finally {
        try {$timeline.Finish($dir.FullName)} finally {
            $timeline.Dispose()
            $rec.source_after=(Get-FileHash $geoPath -Algorithm SHA256).Hash
            $rec | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $dir.FullName 'trial.json')
        }
    }
    if ($rec.source_after -cne $fixtureHash -or $rec.final_clip -cne $plain -or $rec.active -cne '01 Geometry.md' -or $rec.foreground -ne $rec.hwnd -or !$rec.last_pass) {
        throw "Source, foreground, clipboard, active path or settled selection failed, trial $trial"
    }
    if (!$rec.first_pass) { $firstFailures++ }
}
if ($firstFailures) {throw "$firstFailures original first-capture assertion(s) failed; all completed attempts retained"}

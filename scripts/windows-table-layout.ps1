# Dot-sourced in the isolated vault and foreground window from windows-smoke.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class TableViewport {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool paint);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
}
'@
function Save-TableFrame([string]$Name) {
    Start-Sleep -Milliseconds 450
    Assert-Alive
    $frame = Capture-Images "$Name.png"
    $frame.Dispose()
}
function Send-TableWheel([int]$Message, [int]$Delta) {
    $pos = [NativeSmoke]::ScreenPoint($mainWindow,450,210)
    [void][TableViewport]::SetCursorPos($pos[0],$pos[1])
    [void][NativeSmoke]::SendMessage($mainWindow,$Message,[IntPtr]($Delta -shl 16),[IntPtr](($pos[1] -shl 16) -bor $pos[0]))
}
# The window is at the desktop origin. Locate the actual first column divider
# inside Day A's first body row, using its continuous border between glyphs.
function Get-ExerciseDivider($Frame) {
    $rails = @(for ($x=400; $x -lt 710; $x++) {
        $votes = 0
        foreach ($y in 285..305) {
            $c = $Frame.GetPixel($x,$y)
            if ($c.R -eq 87 -and $c.G -eq 97 -and $c.B -eq 90) { $votes++ }
        }
        if ($votes -ge 18) { $x }
    })
    if ($rails.Count -lt 2) { throw 'Missing first exercise cell borders' }
    return $rails[0]
}
# Locate the painted overflow thumb and its track on the last row of the
# 780 px native test window. The bottom border spans the visible grid.
function Get-TableThumb($Frame) {
    $border = [Drawing.Color]::FromArgb(87,97,90).ToArgb()
    $thumb = [Drawing.Color]::FromArgb(118,131,121).ToArgb()
    for ($y=688; $y -ge 120; $y--) {
        if ($Frame.GetPixel(350,$y).ToArgb() -ne $border -or $Frame.GetPixel(650,$y).ToArgb() -ne $border) { continue }
        $ink = @(for ($x=300; $x -lt 755; $x++) {
            if ($Frame.GetPixel($x,($y-2)).ToArgb() -eq $thumb) { $x }
        })
        if ($ink.Count -lt 24) { continue }
        # Borders from adjacent cells may have an antialiased join.
        $edge = 754
        while ($edge -gt 650 -and $Frame.GetPixel($edge,$y).ToArgb() -ne $border) { $edge-- }
        return [pscustomobject]@{ Left=$ink[0]; Right=$ink[-1]; TrackRight=$edge; Y=$y-2 }
    }
    throw 'The oversized table did not paint its scrollbar above the bottom border'
}
Wait-SmokeForeground $mainWindow
[void][TableViewport]::SetCursorPos(15,15)
if ($TableFixture -eq 'exercise') {
    foreach ($width in 720,750,780,850,1000) {
        if (![TableViewport]::MoveWindow($mainWindow,0,0,$width,730,$true)) { throw 'Cannot resize the native window' }
        [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
        Send-TableWheel 0x20a 2400
        [void][TableViewport]::SetCursorPos(15,15)
        Save-TableFrame "day-a-$width"
        Send-TableWheel 0x20a -3600
        [void][TableViewport]::SetCursorPos(15,15)
        Save-TableFrame "day-b-$width"
    }
    # Enter the final Notes cell, paste a sentence that reflows the row,
    # and prove the native caret inserted it inside the intended source cell.
    [System.Windows.Forms.SendKeys]::SendWait('^{END}')
    [System.Windows.Forms.SendKeys]::SendWait('{LEFT 8}')
    $marker = ' Maintain control throughout the entire movement. '
    [System.Windows.Forms.Clipboard]::SetText($marker)
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    $edited = Wait-SavedInsertion $note $marker
    $at = $edited.IndexOf($marker)
    $cell = 'Pull back and hold.'
    $start = $text.IndexOf($cell)
    if ($start -lt 0 -or $at -lt $start -or $at -gt $start+$cell.Length -or
        $edited.Remove($at,$marker.Length) -cne $text) { throw 'Native edit missed the final Notes cell or changed surrounding Markdown' }
    [void][TableViewport]::SetCursorPos(15,15)
    Save-TableFrame 'day-b-edited-1000'
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $text 'Undo after table reflow'
    if ((Read-SmokeSnapshot $note -Hash) -ne $before) { throw 'Automatic reflow changed Markdown bytes' }
    [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
    Send-TableWheel 0x20a 2400
    [void][TableViewport]::SetCursorPos(15,15)
    Start-Sleep -Milliseconds 500
    $frame = Capture-Images 'before-manual-resize.png'
    try { $divider = Get-ExerciseDivider $frame } finally { $frame.Dispose() }
    [void][TableViewport]::SetCursorPos($divider,300)
    Start-Sleep -Milliseconds 300
    [TableViewport]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try {
        foreach ($dx in 8,16,24,32,40) {
            [void][TableViewport]::SetCursorPos(($divider+$dx),300)
            Start-Sleep -Milliseconds 70
        }
    } finally { [TableViewport]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    $saved = Wait-SavedInsertion $note '<!-- table:grid cols='
    $pattern = '(?m)^<!-- table:grid cols=(?:[0-9]+,){4}[0-9]+ -->\r?\n'
    $markerLine = [regex]::Match($saved,$pattern)
    if (!$markerLine.Success -or $markerLine.Index -ne $text.IndexOf('| Exercise') -or
        $saved.Remove($markerLine.Index,$markerLine.Length) -cne $text) { throw 'Manual resize changed unrelated source' }
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $text 'Undo manual column resize'
    [System.Windows.Forms.SendKeys]::SendWait('^+z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $saved 'Redo manual column resize'
    $savedHash = Read-SmokeSnapshot $note -Hash
    [System.Windows.Forms.SendKeys]::SendWait('^w')
    Wait-ImageCondition { (Active-ImagePath) -eq '' } 'Resized note did not close'
    Open-EditorFixture 0 'Smoke.md'
    [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
    [void][TableViewport]::SetCursorPos(15,15)
    Start-Sleep -Milliseconds 500
    $frame = Capture-Images 'reopened-manual-resize.png'
    try { $reopened = Get-ExerciseDivider $frame } finally { $frame.Dispose() }
    if ([Math]::Abs($reopened-$divider-40) -gt 2) { throw "Reopened column divider at $reopened, expected $($divider+40)" }
    if ((Read-SmokeSnapshot $note -Hash) -ne $savedHash) { throw 'Reopening changed persisted table bytes' }
    "Manual resize persisted across save, close and reopen: divider $divider -> $reopened; $($markerLine.Value.Trim())" | Add-Content (Join-Path $resultDir 'input-sync.txt')
} else {
    [void][TableViewport]::MoveWindow($mainWindow,0,0,780,730,$true)
    Save-TableFrame 'wide-left'
    for ($i=0; $i -lt 8; $i++) { Send-TableWheel 0x20e 120 }
    Save-TableFrame 'wide-right'
    # Expose the last row, then drag the actual scrollbar to its endpoint.
    # A burst of wheel messages alone can leave a partly scrolled image.
    Send-TableWheel 0x20a -12000
    [void][TableViewport]::SetCursorPos(15,15)
    Save-TableFrame 'wide-bottom'
    $frame = Capture-Images ''
    try { $start = Get-TableThumb $frame } finally { $frame.Dispose() }
    if ($start.Right -ge $start.TrackRight-2) { throw 'Oversized fixture already at right edge before drag' }
    $center = [int](($start.Left+$start.Right)/2)
    [void][TableViewport]::SetCursorPos($center,$start.Y)
    Start-Sleep -Milliseconds 200
    [TableViewport]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try { [void][TableViewport]::SetCursorPos($start.TrackRight,$start.Y) }
    finally { [TableViewport]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    [void][TableViewport]::SetCursorPos(15,15)
    Save-TableFrame 'wide-far-edge'
    $frame = Capture-Images ''
    try { $end = Get-TableThumb $frame } finally { $frame.Dispose() }
    # The window is stationary. Measure the viewport edge before dragging,
    # while the border is clipped square; its final outer corner is rounded.
    if ([Math]::Abs($end.Right-$start.TrackRight) -gt 2) { throw "Thumb ended at $($end.Right), expected track edge $($start.TrackRight)" }
    "Horizontal thumb reached its track edge: $($start.Right) -> $($end.Right), track $($start.TrackRight)" | Add-Content (Join-Path $resultDir 'input-sync.txt')
    Send-TableWheel 0x20a 360
    Save-TableFrame 'wide-scrolled'
    if ((Read-SmokeSnapshot $note -Hash) -ne $before) { throw 'Scrolling changed Markdown bytes' }
}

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
# Detect the vertical grid lines in the short acceptance fixtures. The frame
# can highlight a divider when reopening; move the pointer away before capture.
function Get-GridRails($Frame, [int]$Right, [int]$Left=303) {
    $border=[Drawing.Color]::FromArgb(87,97,90).ToArgb()
    for ($x=$Left; $x -lt $Right; $x++) {
        $ys=@(for ($y=120; $y -lt 500; $y++) {
            if ($Frame.GetPixel($x,$y).ToArgb() -eq $border) { $y }
        })
        if ($ys.Count -ge 28) { [pscustomobject]@{x=$x; y=$ys[[int]($ys.Count/2)]} }
    }
}
if ($TableFixture -eq 'desktop') {
    foreach ($width in 800,1000,800) {
        [void][TableViewport]::MoveWindow($mainWindow,0,0,$width,730,$true)
        Save-TableFrame "short-table-$width"
        $frame=Capture-Images ''
        try {
            $rails=@(Get-GridRails $frame ($width-20))
            $rails | ConvertTo-Json | Set-Content (Join-Path $ResultDirectory "short-rails-$width.json")
            if ($rails.Count -ne 4) {throw "Expected four grid boundaries at width $width, found $($rails.Count)"}
            if (($rails[3].x-$rails[2].x) -gt ($rails[2].x-$rails[1].x)) {throw 'Price column unexpectedly wider than Quantity'}
        } finally {$frame.Dispose()}
    }
    if ((Get-FileHash $note).Hash -ne $before) {throw 'Automatic table reflow changed source'}
    # Repeat the exact five rows via the native clipboard into an empty note.
    # This also exercises a sidebar-hidden, centered, max-width editor.
    [System.Windows.Forms.SendKeys]::SendWait('^+l')
    [void][TableViewport]::MoveWindow($mainWindow,0,0,1000,730,$true)
    [System.Windows.Forms.SendKeys]::SendWait('^a')
    [System.Windows.Forms.SendKeys]::SendWait('{BACKSPACE}')
    Wait-SavedText $note '' 'Empty note before paste'
    [System.Windows.Forms.Clipboard]::SetText($text)
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    Wait-SavedText $note $text 'Exact five-row paste'
    [System.Windows.Forms.SendKeys]::SendWait('^{END}')
    Save-TableFrame 'short-table-pasted-final-cell'
    $frame=Capture-Images ''
    try {
        $rails=@(Get-GridRails $frame 980 45)
        if ($rails.Count -ne 4 -or ($rails[3].x-$rails[2].x) -gt ($rails[2].x-$rails[1].x)) {
            throw "Incorrect pasted table at final cell: $($rails.x -join ',')"
        }
    } finally { $frame.Dispose() }
    return
}
if ($TableFixture -eq 'desktop-overflow') {
    # Positive overflow control, separate from the owner's unmarked source.
    [System.Windows.Forms.SendKeys]::SendWait('^+l')
    [void][TableViewport]::MoveWindow($mainWindow,0,0,1000,730,$true)
    [System.Windows.Forms.SendKeys]::SendWait('^{END}')
    Save-TableFrame 'active-final-price'
    $frame=Capture-Images ''
    try {
        $rails=@(Get-GridRails $frame 980 45)
        if ($rails.Count -ne 3) {throw "Expected three on-screen rails for manual widths; found $($rails.x -join ',')"}
        $border=[Drawing.Color]::FromArgb(87,97,90).ToArgb()
        $start=$rails[2].x+25
        $edge=0
        for ($y=120; $y -lt 410 -and !$edge; $y++) {
            if ($frame.GetPixel($start,$y).ToArgb() -eq $border) {
                for ($x=$start; $x -lt 970 -and $frame.GetPixel($x,$y).ToArgb() -eq $border; $x++) {}
                if ($x-$start -gt 100) {$edge=$x}
            }
        }
        if (!$edge) {throw 'Cannot locate right clipping boundary from a painted horizontal grid line'}
        $accent=[Drawing.Color]::FromArgb(138,158,130).ToArgb()
        $inside=@(for ($y=120; $y -lt 410; $y++) {
            if ($frame.GetPixel(($edge-18),$y).ToArgb() -eq $accent) { $y }
        })
        if ($inside.Count -lt 2) {throw 'Expected both horizontal edges of the active cell inside the grid'}
        $leaked=@(for ($y=120; $y -lt 410; $y++) {
            $c=$frame.GetPixel(($edge+12),$y)
            if ($c.G -gt 60 -and $c.G -gt $c.R -and $c.R -gt $c.B) { $y }
        })
        @{rails=$rails.x;gridRight=$edge;insideOutlineRows=$inside;outsideX=$edge+12;outsideInkRows=$leaked} | ConvertTo-Json | Set-Content (Join-Path $ResultDirectory 'active-outline.json')
        if ($leaked.Count) {throw "Active price-cell outline painted beyond the grid at x=$($edge+12), y=$($leaked -join ',')"}
    } finally { $frame.Dispose() }
    if ((Get-FileHash $note).Hash -ne $before) {throw 'Inspecting overflow modified source'}
    return
}
if ($TableFixture -in 'span-control','span') {
    foreach ($width in 790,860,960) {
        [void][TableViewport]::MoveWindow($mainWindow,0,0,$width,730,$true)
        Save-TableFrame "width-$width"
    }
    $frame=Capture-Images ''
    try {
        # Five visible grid borders prove that the fourth column fits. Also
        # check the bottom border for the distinctive painted scroll thumb.
        $rails=@(Get-GridRails $frame 950)
        if ($rails.Count -ne 5) { throw "Expected five visible borders, found $($rails.Count)" }
        $ink=[Drawing.Color]::FromArgb(118,131,121).ToArgb()
        for ($y=140; $y -lt 380; $y++) {
            $count=0
            for ($x=$rails[0].x; $x -le $rails[-1].x; $x++) {
                if ($frame.GetPixel($x,$y).ToArgb() -eq $ink) { $count++ }
            }
            if ($count -ge 24) { throw 'Fitting table still painted a scroll thumb' }
        }
    } finally { $frame.Dispose() }
    if ((Read-SmokeSnapshot $note -Hash) -ne $before) { throw 'Span reflow changed source bytes' }
    "All four columns visible; borders $($rails.x -join ','); no scrollbar; original hash $before" | Set-Content (Join-Path $resultDir 'span-result.txt')
    return
}
if ($TableFixture -eq 'rtl') {
    [void][TableViewport]::MoveWindow($mainWindow,0,0,980,730,$true)
    Save-TableFrame 'before'
    $frame=Capture-Images ''
    try { $rails=@(Get-GridRails $frame 968) } finally { $frame.Dispose() }
    if ($rails.Count -ne 3) { throw "Expected three painted RTL borders, found $($rails.Count)" }
    $middle=$rails[1]
    [void][TableViewport]::SetCursorPos($middle.x,$middle.y)
    Start-Sleep -Milliseconds 300
    [TableViewport]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try {
        [void][TableViewport]::SetCursorPos(($middle.x-8),$middle.y)
        Start-Sleep -Milliseconds 80
        [void][TableViewport]::SetCursorPos(($middle.x-40),$middle.y)
    } finally { [TableViewport]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    [void][TableViewport]::SetCursorPos(15,15)
    $expected=$text.Replace('160,140','200,140')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $expected 'RTL final sample'
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $text 'RTL undo'
    [System.Windows.Forms.SendKeys]::SendWait('^+z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $note $expected 'RTL redo'
    [System.Windows.Forms.SendKeys]::SendWait('^w')
    Wait-ImageCondition { (Active-ImagePath) -eq '' } 'RTL note did not close'
    Open-EditorFixture 0 'Smoke.md'
    [void][TableViewport]::SetCursorPos(15,15)
    Save-TableFrame 'reopened'
    $frame=Capture-Images ''
    try { $reopened=@(Get-GridRails $frame 968) } finally { $frame.Dispose() }
    if ($reopened.Count -ne 3 -or [Math]::Abs($reopened[1].x-($middle.x-40)) -gt 2) { throw 'Wrong RTL divider after reopening' }
    Wait-SavedText $note $expected 'RTL reopen'
    "RTL grip $($middle.x), release $($middle.x-40), reopened $($reopened[1].x); cols=200,140" | Add-Content (Join-Path $resultDir 'input-sync.txt')
    return
}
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

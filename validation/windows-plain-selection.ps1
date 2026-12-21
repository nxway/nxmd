# Run via windows-smoke.ps1 -SelectionEnding LF or CRLF. Work in physical
# screen pixels throughout. Use observed ink to place endpoints between glyphs.
Add-Type -ReferencedAssemblies @('System.Drawing.Common','System.Drawing.Primitives','System.Runtime.InteropServices','System.Threading.Thread','System.Collections') -TypeDefinition @'
using System;
using System.Drawing;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class PlainSelection {
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hwnd,int x,int y,int w,int h,bool repaint);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra);
    public static void Drag(Point from, Point to) {
        SetCursorPos(from.X,from.Y);
        mouse_event(2,0,0,0,UIntPtr.Zero);
        try {
            for(int i=1;i<=24;i++) {
                SetCursorPos(from.X+(to.X-from.X)*i/24,from.Y+(to.Y-from.Y)*i/24);
                System.Threading.Thread.Sleep(16);
            }
        } finally { mouse_event(4,0,0,0,UIntPtr.Zero); }
    }
    public static Rectangle[] Ink(Bitmap bmp, Rectangle area) {
        var rows=new List<Rectangle>();
        Rectangle row=Rectangle.Empty;
        for(int y=area.Top;y<area.Bottom;y++) {
            int left=area.Right, right=-1;
            for(int x=area.Left;x<area.Right;x++) {
                Color c=bmp.GetPixel(x,y);
                if(c.R>125 && c.G>125 && c.B>125) { left=Math.Min(left,x);right=x; }
            }
            if(right>=left) {
                var ink=Rectangle.FromLTRB(left,y,right+1,y+1);
                row=row.IsEmpty ? ink : Rectangle.Union(row,ink);
            } else if(!row.IsEmpty) { rows.Add(row);row=Rectangle.Empty; }
        }
        if(!row.IsEmpty) rows.Add(row);
        return rows.ToArray();
    }
    public static Rectangle TintBounds(Bitmap bmp,Rectangle area) {
        Rectangle bounds=Rectangle.Empty;
        for(int y=area.Top;y<area.Bottom;y++)
            for(int x=area.Left;x<area.Right;x++) {
                Color c=bmp.GetPixel(x,y);
                if(Math.Abs(c.R-94)<=3 && Math.Abs(c.G-39)<=3 && Math.Abs(c.B-43)<=3) {
                    var pixel=new Rectangle(x,y,1,1);
                    bounds=bounds.IsEmpty ? pixel : Rectangle.Union(bounds,pixel);
                }
            }
        return bounds;
    }
}
'@
[void][NativeSmoke]::SetForegroundWindow($mainWindow)
Wait-SmokeForeground $mainWindow
[void][PlainSelection]::MoveWindow($mainWindow,0,0,850,650,$true)
# Start outside the editor so the contextual row grip cannot join the text ink.
$park=[NativeSmoke]::ScreenPoint($mainWindow,20,20)
$parked=[Drawing.Point]::new($park[0],$park[1])
[System.Windows.Forms.Cursor]::Position=$parked
Start-Sleep -Milliseconds 400
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
$dpi=[PlainSelection]::GetDpiForWindow($mainWindow)
$scale=$dpi/96.0
$area=[Drawing.Rectangle]::new($origin[0]+[int](265*$scale),$origin[1]+[int](100*$scale),[int](550*$scale),[int](340*$scale))
# Place the caret after the fixture, clear of the three rows' ink.
[System.Windows.Forms.SendKeys]::SendWait('^{END}')
if ($TypedBreak) {
    # The source ends immediately after the middle word. Finish the note with
    # native Enter, Shift+Enter and a paste of the last word (no whitespace).
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    [System.Windows.Forms.SendKeys]::SendWait('+{ENTER}')
    [System.Windows.Forms.Clipboard]::SetText($fixtureRows[4])
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-ImageCondition { $saved=Read-SmokeSnapshot $note; $null -ne $saved -and $saved.EndsWith($fixtureRows[4]) } 'Fixture edit did not reach disk'
    $text=Read-SmokeSnapshot $note
    $before=(Get-FileHash $note).Hash
}
# Prove the hover transition on the actual first row. Keep the full scan
# rectangle and original ink threshold, including all gutter pixels.
# Ctrl+End can still be queued while the previous first-line caret and
# an old grip remain on screen. Require a presented final caret before
# using the first row as the control. Retain the immediate frame too.
$margin=[Drawing.Rectangle]::new($area.Left,$area.Top,[int](30*$scale),$area.Height)
$parkState=@{frame=$null; samples=0}
Wait-ImageCondition {
    $parkState.samples++
    $bmp=Capture-Images ''
    try {
        if ($parkState.samples -eq 1) {
            $bmp.Save((Join-Path $resultDir.FullName "$SelectionEnding-parked-immediate.png"))
        }
        if (![System.Windows.Forms.Cursor]::Position.Equals($parked)) { throw 'Pointer left parked location' }
        if ([PlainSelection]::Ink($bmp,$margin).Count) { return $false }
        $ink=[PlainSelection]::Ink($bmp,$area)
        if (!$ink.Count) { return $false }
        $tail=$ink[-1]
        $stroke=0
        for ($y=$tail.Top; $y -lt $tail.Bottom; $y++) {
            if ($bmp.GetPixel($tail.Right-1,$y).ToArgb() -eq [Drawing.Color]::White.ToArgb()) {
                $stroke++
                if ($stroke -ge 20*$scale) { $parkState.frame=$bmp; return $true }
            } else { $stroke=0 }
        }
        return $false
    } finally { if (!$parkState.frame) { $bmp.Dispose() } }
} 'Final caret was not presented with the pointer parked'
$frame=$parkState.frame
try {
    $frame.Save((Join-Path $resultDir.FullName "$SelectionEnding-parked.png"))
    $parkedRows=[PlainSelection]::Ink($frame,$area)
} finally { $frame.Dispose() }
if (!$parkedRows.Count) { throw 'No text in parked selection fixture' }
$line=$parkedRows[0]
[System.Windows.Forms.Cursor]::Position=[Drawing.Point]::new(
    ($line.Left+[int]($line.Width/2)), ($line.Top+[int]($line.Height/2)))
Wait-ImageCondition {
    $bmp=Capture-Images ''
    try {
        $hover=[PlainSelection]::Ink($bmp,$area)
        if ($hover.Count -and $hover[0].Left -lt $line.Left -and $hover[0].Right -eq $line.Right) {
            $bmp.Save((Join-Path $resultDir.FullName "$SelectionEnding-hover.png"))
            return $true
        }
        return $false
    } finally { $bmp.Dispose() }
} 'The first row did not expose a grip beside the text'
[System.Windows.Forms.Cursor]::Position=$parked
Wait-ImageCondition {
    $bmp=Capture-Images ''
    try {
        $clear=[PlainSelection]::Ink($bmp,$area)
        return ($clear.Count -and $clear[0].Equals($line))
    } finally { $bmp.Dispose() }
} 'The first row did not return to its hover-free bounds'
$frame=Capture-Images "$SelectionEnding-idle.png"
try { $rows=[PlainSelection]::Ink($frame,$area) } finally {$frame.Dispose()}
if (![System.Windows.Forms.Cursor]::Position.Equals($parked) -or !$rows.Count -or !$rows[0].Equals($line)) {
    throw 'Unstable selection measurement after leaving the first row'
}
if (($WrappedMarkdown -and $rows.Count -lt 5) -or (!$WrappedMarkdown -and $rows.Count -ne 3)) { throw "Expected three text rows, observed $($rows.Count) in $area" }
function GlyphBoundary($Row,$Column,$Length) {
    [Drawing.Point]::new($Row.Left+[int]($Row.Width*$Column/$Length),$Row.Top+[int]($Row.Height/2))
}
# Clipboard dispatch and presentation can complete in different frames.
# Calibrate on the actual three-ridge handle, entirely outside the text.
# Down starts parked. Up starts at the opposite endpoint. Neither state
# can satisfy the new endpoint witness.
$gutter=$margin
$calibration=[Drawing.Bitmap]::new((Join-Path $resultDir.FullName "$SelectionEnding-hover.png"))
try { $grip=[PlainSelection]::Ink($calibration,$gutter) } finally { $calibration.Dispose() }
if ($grip.Count -ne 3) { throw 'Expected three distinct grip ridges in the hover control' }
function Test-EndpointGrip($Ridges,$Target) {
    if ($Ridges.Count -ne 3) { return $false }
    for ($i=0; $i -lt 3; $i++) {
        $stripe=$Ridges[$i]
        if ($stripe.Left -ne $grip[$i].Left -or $stripe.Right -ne $grip[$i].Right -or
            $stripe.Top -lt $Target.Y-8*$scale -or $stripe.Bottom -gt $Target.Y+8*$scale) { return $false }
    }
    return $true
}
$first=GlyphBoundary $rows[0] 2 8
$last=GlyphBoundary $rows[-1] 5 7
$expected=@($fixtureRows[0].Substring(2), '', $fixtureRows[2], $fixtureRows[3], $fixtureRows[4].Substring(0,5)) -join $break
$errors=@()
foreach ($direction in 'down','up') {
    if ($direction -eq 'down') { $from=$first; $to=$last } else { $from=$last; $to=$first }
    [PlainSelection]::Drag($from,$to)
    [System.Windows.Forms.Clipboard]::SetText('pending copy')
    [System.Windows.Forms.SendKeys]::SendWait('^c')
    Wait-ImageCondition { [System.Windows.Forms.Clipboard]::GetText() -cne 'pending copy' } 'Mouse drag produced no clipboard payload'
    $copied=[System.Windows.Forms.Clipboard]::GetText()
    # Keep the first sample, even if it still shows a preceding mouse move.
    # Take the *first* frame with the grip on the release row. Never poll
    # for the selection, word wrap, band widths or a passing ink count.
    $endpoint=@{frame=$null; samples=0}
    Wait-ImageCondition {
        $endpoint.samples++
        $bmp=Capture-Images ''
        try {
            if ($endpoint.samples -eq 1) {
                $bmp.Save((Join-Path $resultDir.FullName "$SelectionEnding-$direction-immediate.png"))
            }
            if (![System.Windows.Forms.Cursor]::Position.Equals($to)) { throw 'Pointer left drag endpoint' }
            if (!(Test-EndpointGrip ([PlainSelection]::Ink($bmp,$gutter)) $to)) { return $false }
            $endpoint.frame=$bmp
            return $true
        } finally { if (!$endpoint.frame) { $bmp.Dispose() } }
    } "Missing painted release-row grip for $direction"
    $frame=$endpoint.frame
    try {
        $frame.Save((Join-Path $resultDir.FullName "$SelectionEnding-$direction.png"))
        # Inline markers can reveal during selection. Observe the selected
        # frame's ink again when checking wrapped rows.
        $paintedRows=[PlainSelection]::Ink($frame,$area)
        if ($paintedRows.Count -ne $rows.Count) { throw 'Text reflowed underneath drag endpoints' }
        $inkY=@($paintedRows | ForEach-Object { $_.Top+[int]($_.Height/2) })
        # Check that selected text actually has tint. Then scan the full width
        # of each blank visual row at its center, independent of selected ink.
        $checks=@(
            @{row=0; y=$inkY[0]; left=$first.X; right=$rows[0].Right}
            @{row=1; y=[int](($inkY[0]+$inkY[1])/2)}
            for ($k=1;$k -lt $inkY.Count-1;$k++) {
                @{row=2; y=$inkY[$k]; left=$paintedRows[$k].Left; right=$paintedRows[$k].Right}
            }
            @{row=3; y=[int](($inkY[-2]+$inkY[-1])/2)}
            @{row=4; y=$inkY[-1]; left=$rows[-1].Left; right=$last.X}
        )
        $measurements=foreach ($check in $checks) {
            $i=$check.row
            $y=$check.y
            $band=[PlainSelection]::TintBounds($frame,[Drawing.Rectangle]::new($area.Left,$y-2,$area.Width,5))
            if ($fixtureRows[$i].Length -eq 0) {
                # A selected LF or CRLF paints one four-DIP marker at the logical
                # start of this empty line. Long whitespace bands are still errors.
                if ($band.IsEmpty -or [Math]::Abs($band.Width-4*$scale) -gt 1 -or
                    [Math]::Abs($band.Left-$rows[0].Left) -gt 3*$scale) {
                    $errors+="Incorrect selected line-break marker at row $i ($direction): $band"
                }
            }
            if ($fixtureRows[$i].Length -gt 0 -and $band.IsEmpty) { $errors+="Missing selection on text row $i ($direction)" }
            # One trailing word-separator space at a wrap can extend beyond
            # its last letter. List bullets occupy a separate, unselected gutter.
            if ($check.ContainsKey('right') -and ([Math]::Abs($band.Right-$check.right) -gt 9*$scale -or
                ((!$WrappedMarkdown -or $i -ne 2) -and [Math]::Abs($band.Left-$check.left) -gt 5*$scale))) {
                $errors+="Selection bounds $band disagree with glyphs at row $i ($direction), expected $($check.left)..$($check.right)"
            }
            @{row=$i; y=$y; x=$band.X; width=$band.Width}
        }
        @{ending=$SelectionEnding;direction=$direction;dpi=$dpi;parkSamples=$parkState.samples;endpointSamples=$endpoint.samples;from="$from";to="$to";source=$text;expected=$expected;clipboard=$copied;bands=$measurements} |
            ConvertTo-Json -Depth 4 | Tee-Object (Join-Path $resultDir "$SelectionEnding-$direction.json")
    } finally { $frame.Dispose() }
    if ($copied -cne $expected) { $errors+="Wrong source range for $direction" }
}
if ((Get-FileHash $note).Hash -ne $before) { throw 'Mouse selection modified source' }
if ($TypedBreak -and $text -cne ($fixtureRows -join $break)) {
    $errors+='The editor inserted source whitespace on a blank row'
}
if ($errors) { throw ($errors -join [Environment]::NewLine) }

# Use the known scalar boundaries of the mouse selection. Verify the disk and
# clipboard independently of the selection painter, including restoration.
$remainder=$fixtureRows[0].Substring(0,2)+$fixtureRows[4].Substring(5)
[System.Windows.Forms.Clipboard]::SetText('pending cut')
[System.Windows.Forms.SendKeys]::SendWait('^x')
Wait-SavedText $note $remainder 'Cut through blank rows'
if ([System.Windows.Forms.Clipboard]::GetText() -cne $expected) { throw 'Cut clipboard differs from selected source' }
[System.Windows.Forms.SendKeys]::SendWait('^z')
Wait-SavedText $note $text 'Undo multiline cut'
[System.Windows.Forms.SendKeys]::SendWait('^+z')
Wait-SavedText $note $remainder 'Redo multiline cut'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Wait-SavedText $note $text 'Restore original source'
if ((Get-FileHash $note).Hash -ne $before) { throw 'Undo changed fixture bytes' }
[PlainSelection]::Drag($first,$last)
[System.Windows.Forms.SendKeys]::SendWait('{DELETE}')
Wait-SavedText $note $remainder 'Delete multiline mouse selection'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Wait-SavedText $note $text 'Undo multiline delete'
if ((Get-FileHash $note).Hash -ne $before) { throw 'Undo Delete changed fixture bytes' }

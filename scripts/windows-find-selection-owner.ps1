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
                if(Math.Abs(c.R-64)<=3 && Math.Abs(c.G-74)<=3 && Math.Abs(c.B-61)<=3) {
                    var pixel=new Rectangle(x,y,1,1);
                    bounds=bounds.IsEmpty ? pixel : Rectangle.Union(bounds,pixel);
                }
            }
        return bounds;
    }
}
'@
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class OwnerClipboard {
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
}
'@
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class OwnerKeys {
    [StructLayout(LayoutKind.Sequential)] struct Key { public ushort code,scan; public uint flags,time; public UIntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] struct Mouse { public int x,y; public uint data,flags,time; public UIntPtr extra; }
    [StructLayout(LayoutKind.Explicit)] struct Payload { [FieldOffset(0)] public Mouse m; [FieldOffset(0)] public Key k; }
    [StructLayout(LayoutKind.Sequential)] struct Input { public uint type; public Payload u; }
    [DllImport("user32.dll",SetLastError=true)] static extern uint SendInput(uint count,Input[] inputs,int size);
    static Input K(ushort key,bool up=false) {return new Input{type=1,u=new Payload{k=new Key{code=key,flags=up?2u:0}}};}
    public static void EscapeCopy() {
        var seq=new[]{K(27),K(27,true),K(17),K(67),K(67,true),K(17,true)};
        if(SendInput((uint)seq.Length,seq,Marshal.SizeOf(typeof(Input)))!=seq.Length) throw new Exception("incomplete input packet");
    }
}
'@
$case=$env:UA_SELECTION_CASE
$inverse=$case -match 'reverse'
$expected="ALPHA FIRST LINE`r`nBRAVO SECOND LINE"
if($case -match 'markup'){$expected="ALPHA **FIRST** LINE`r`nBRAVO *SECOND* LINE"}
function Stage([string]$name) {
    $bmp=Capture-Images "$name.png"
    try {
        $b=[PlainSelection]::TintBounds($bmp,[Drawing.Rectangle]::new($origin[0]+266,$origin[1]+98,560,520))
        [pscustomobject]@{stage=$name;sourceTint=$b.ToString();clipboard=[Windows.Forms.Clipboard]::GetText();sequence=[OwnerClipboard]::GetClipboardSequenceNumber();foreground=[NativeSmoke]::GetForegroundWindow().ToInt64()} |
            ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'stages.jsonl')
    } finally { $bmp.Dispose() }
}
function Assert-Payload([string]$stage,[uint32]$seq) {
    $until=[DateTime]::UtcNow.AddSeconds(3)
    $seen=$null
    do {
        if([OwnerClipboard]::GetClipboardSequenceNumber() -ne $seq){
            try { $seen=[Windows.Forms.Clipboard]::GetText(); break }
            catch { $_.Exception.Message | Add-Content (Join-Path $resultDir 'clipboard-observer.txt') }
        }
        Start-Sleep -Milliseconds 20
    } while([DateTime]::UtcNow -lt $until)
    if($null -eq $seen){$seen=[Windows.Forms.Clipboard]::GetText()}
    $bytes=[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($seen))
    "stage=$stage from=$seq to=$([OwnerClipboard]::GetClipboardSequenceNumber()) utf16le=$bytes" | Add-Content (Join-Path $resultDir 'copies.txt')
    if($seen -cne $expected -or [OwnerClipboard]::GetClipboardSequenceNumber() -eq $seq){throw "$stage expected new exact clipboard [$expected] got [$seen]"}
}
function Observe-Notepad {
    $target=Join-Path $root 'pasted.txt'
    [IO.File]::WriteAllText($target,'')
    $np=Start-Process notepad.exe -ArgumentList "`"$target`"" -PassThru
    try {
        Wait-ImageCondition { $np.Refresh(); $np.MainWindowHandle -ne 0 } 'Notepad did not open'
        [void][NativeSmoke]::SetForegroundWindow($np.MainWindowHandle)
        Wait-SmokeForeground $np.MainWindowHandle
        Key '^v';Key '^s'
        Wait-ImageCondition { (Read-SmokeSnapshot $target) -ceq $expected } 'Notepad paste/save mismatch'
        Copy-Item $target (Join-Path $resultDir 'notepad.txt')
    } finally { if(!$np.HasExited){$null=$np.CloseMainWindow()} }
}
Key '^{HOME}';Start-Sleep -Milliseconds 220
if($case -match 'exact'){
    if($case -match 'mouse'){
        $bmp=Capture-Images 'before-drag.png'
        try {
            $lines=[PlainSelection]::Ink($bmp,[Drawing.Rectangle]::new($origin[0]+300,$origin[1]+100,245,485))
        } finally {$bmp.Dispose()}
        $lines | Out-String | Set-Content (Join-Path $resultDir 'rows.txt')
        $last=if($case -match 'acrosstable'){$lines.Count-1}else{1}
        $a=[Drawing.Point]::new($lines[0].Left+3,$lines[0].Top+[int]($lines[0].Height/2))
        $b=[Drawing.Point]::new($lines[$last].Right+4,$lines[$last].Top+[int]($lines[$last].Height/2))
        "rows=$($lines.Count) from=$a to=$b" | Set-Content (Join-Path $resultDir 'endpoints.txt')
        if($inverse){[PlainSelection]::Drag($b,$a)}else{[PlainSelection]::Drag($a,$b)}
    } elseif($case -match 'tail'){
        Key '^{END}';Key '+{UP 4}';Key '+{HOME}'
    } elseif($case -match 'whole'){
        Key '^+{END}'
    } else {
        Key '+{DOWN 2}';Key '+{END}'
    }
} elseif($case -match 'mouse'){
    $bmp=Capture-Images 'before-drag.png'
    try {
        $rows=[PlainSelection]::Ink($bmp,[Drawing.Rectangle]::new($origin[0]+267,$origin[1]+100,545,260))
    } finally {$bmp.Dispose()}
    if($rows.Count -lt 3){throw "Missing selectable rows: $rows"}
    $a=[Drawing.Point]::new($rows[0].Left+2,$rows[0].Top+[int]($rows[0].Height/2))
    $b=[Drawing.Point]::new($rows[1].Right+4,$rows[1].Top+[int]($rows[1].Height/2))
    "first=$($rows[0]) second=$($rows[1]) from=$a to=$b" | Set-Content (Join-Path $resultDir 'endpoints.txt')
    if($inverse){[PlainSelection]::Drag($b,$a)}else{[PlainSelection]::Drag($a,$b)}
} elseif($inverse) {
    Key '{DOWN}';Key '{END}';Key '^+{HOME}'
} else {
    Key '+{DOWN}';Key '+{END}'
}
Start-Sleep -Milliseconds 150
Stage 'selection'
$initialFrame=Capture-Images ''
try {
    $initialBand=[PlainSelection]::TintBounds($initialFrame,[Drawing.Rectangle]::new($origin[0]+266,$origin[1]+98,560,520))
    if($initialBand.Height -lt 35){throw "No multi-line selection before opening Find ($initialBand)"}
} finally {$initialFrame.Dispose()}
if($case -match 'witnessed'){
    [Windows.Forms.Clipboard]::SetText('SOURCE SELECTION WITNESS')
    $baselineSeq=[OwnerClipboard]::GetClipboardSequenceNumber()
    Key '^c'
    Wait-ImageCondition { [OwnerClipboard]::GetClipboardSequenceNumber() -ne $baselineSeq } 'Initial formatted drag did not copy'
    $actual=[Windows.Forms.Clipboard]::GetText()
    if ($actual -cne $expected.Substring(0,$expected.Length-1)){throw "Prior one-character endpoint discrepancy not reproduced: [$actual]"}
    $expected=$actual
    Assert-Payload 'initial formatted drag' $baselineSeq
} elseif($case -match 'exact' -and $case -notmatch 'unobserved'){
    [Windows.Forms.Clipboard]::SetText('SOURCE SELECTION WITNESS')
    $originalSeq=[OwnerClipboard]::GetClipboardSequenceNumber()
    Key '^c'
    Wait-ImageCondition { [OwnerClipboard]::GetClipboardSequenceNumber() -ne $originalSeq } 'Initial source selection did not copy'
    $expected=[Windows.Forms.Clipboard]::GetText()
    if (!$expected.Contains("`n") -or !$text.Contains($expected) -or $expected -ceq $text -and $case -notmatch 'whole'){throw "Initial copy was not a contiguous intended multiline source slice [$expected]"}
    if($case -match 'acrosstable' -and !$expected.Contains('| --- | --- | --- |')){throw 'Selection did not cross the table'}
    if($case -match 'tail' -and !$expected.Contains('Привет')){throw 'Missing Cyrillic in baseline selection'}
    if($case -match 'whole' -and $expected -cne $text){throw 'Incomplete baseline selection'}
    Assert-Payload 'original source' $originalSeq
} elseif($case -match 'unobserved'){
    $expected='Find test'+$sep+$sep+$rows[2]
} elseif($case -match 'checked'){
    [Windows.Forms.Clipboard]::SetText('PRE-FIND-WITNESS');$seq=[OwnerClipboard]::GetClipboardSequenceNumber()
    Key '^c';Assert-Payload 'original' $seq
}
[Windows.Forms.Clipboard]::SetText('UA01-BEFORE-QUERY')
Key '^f';Stage 'opened'
if($case -match 'paste'){
    [Windows.Forms.Clipboard]::SetText('FindAlpha');Key '^v'
} else {Key 'FindAlpha'}
Ink 'any';Stage 'query'
if($case -match 'step'){Key '{ENTER}';Key '+{ENTER}';Start-Sleep -Milliseconds 150;Stage 'navigated'}
if($case -notmatch 'original'){[Windows.Forms.Clipboard]::SetText('UA01-AFTER-QUERY')}
$seq=[OwnerClipboard]::GetClipboardSequenceNumber()
if($case -match 'packet'){
    [OwnerKeys]::EscapeCopy()
} else {
    Key '{ESC}'
    if($case -match 'checked|exact' -and $case -notmatch 'unobserved|original'){Stage 'escaped'}
    Key '^c'
}
Assert-Payload 'after Escape' $seq
Stage 'copied'
if((Get-FileHash $note).Hash -cne $before){throw 'Search changed source bytes'}
if($case -match 'notepad'){Observe-Notepad}
"PASS $case; source SHA256=$before" | Set-Content (Join-Path $resultDir 'pass.txt')

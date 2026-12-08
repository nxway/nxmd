# Native input through presentation, in a disposable note. Observe the actual
# match color in the document (the panel count alone cannot acknowledge reveal).
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.Runtime.InteropServices -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class FindFrame {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool repaint);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left,Top,Right,Bottom; }
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    public static int[] HeaderControl(IntPtr h,int inset){
        if(!GetClientRect(h,out var r))throw new InvalidOperationException("Missing client area");
        var scale=GetDpiForWindow(h)/96.0;
        return new[]{r.Right-(int)Math.Round(inset*scale),(int)Math.Round(63*scale)};
    }
    public static int[] Ink(Bitmap b,int x,int y) {
        for(int j=y+83;j<Math.Min(b.Height,y+640);j+=2){
            int run=0;
            for(int i=x+265;i<Math.Min(b.Width,x+875);i+=2){
                var c=b.GetPixel(i,j);
                // Current-match amber composited onto the dark body or table.
                if(c.R>=139 && c.R<=166 && c.G>=110 && c.G<=139 && c.B>=62 && c.B<=89){
                    if(++run>=8)return new[]{i-14-x,j-y};
                }else run=0;
            }
        }
        return new[]{-1,-1};
    }
}
'@
[void][FindFrame]::MoveWindow($mainWindow,0,0,900,680,$true)
Wait-SmokeForeground $mainWindow
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
function Key([string]$k){[Windows.Forms.SendKeys]::SendWait($k)}
function PasteFind([string]$q){Key '^a';[Windows.Forms.Clipboard]::SetText($q);Key '^v'}
function Ink([string]$stage){
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do{
        Assert-Alive
        $frame=Capture-Images ''
        try{$point=[FindFrame]::Ink($frame,$origin[0],$origin[1])}finally{$frame.Dispose()}
        if(($stage -eq 'any' -and $point[0] -gt 0) -or ($stage -eq 'empty' -and $point[0] -eq -1) -or ($stage -eq 'first' -and $point[0] -gt 0 -and $point[0] -lt 410) -or ($stage -eq 'second' -and $point[0] -ge 410)){return}
        Start-Sleep -Milliseconds 20
    }while($watch.Elapsed.TotalSeconds -lt 20)
    throw "Missing $stage painted match; last position $point"
}
function Click-Control([int]$inset){
    $p=[FindFrame]::HeaderControl($mainWindow,$inset)
    [NativeSmoke]::Click($mainWindow,$p[0],$p[1])
}
function Res([int]$i){$process.Refresh();@{cycle=$i;handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64;working=$process.WorkingSet64}}
if ($FindReveal) {
    . "$PSScriptRoot/windows-find-reveal.ps1"
    return
}
$queries=@();$reveals=@();$resources=@();$rapid=@()
$cycles=if($env:NXMD_STRESS_EXTENDED -eq '1'){48}else{12}
for($i=-2;$i -lt $cycles;$i++){
    Key '^f'
    PasteFind 'no-such-S42-987';Ink 'empty'
    if($i -eq 0){$frame=Capture-Images 'find-empty.png';$frame.Dispose()}
    Key '^a';[Windows.Forms.Clipboard]::SetText('s42NEEDLE')
    $timer=[Diagnostics.Stopwatch]::StartNew()
    Key '^v';Ink 'first'
    if($i -ge 0){$queries+=$timer.Elapsed.TotalMilliseconds}
    $timer.Restart()
    Key '{ENTER}';Ink 'second'
    if($i -ge 0){$reveals+=$timer.Elapsed.TotalMilliseconds}
    if($i -eq 0){$frame=Capture-Images 'find-table.png';$frame.Dispose()}
    Key '+{ENTER}';Ink 'first'
    if($i -eq 0){$frame=Capture-Images 'find-first.png';$frame.Dispose()}
    PasteFind 'absent-before-burst';Ink 'empty'
    $timer.Restart()
    PasteFind 'ordinary';PasteFind 'S42NeedleX';PasteFind 's42needle'
    Ink 'first'
    if($i -ge 0){$rapid+=$timer.Elapsed.TotalMilliseconds}
    if($i -eq 0){
        Click-Control 74;Ink 'second'
        Click-Control 101;Ink 'first'
        Click-Control 47;Ink 'empty'
    }else{
        Key '{ESC}';Ink 'empty'
    }
    if($i -eq -1 -or (($i+1)%6) -eq 0){$resources+=Res ($i+1)}
}
if($env:NXMD_STRESS_EXTENDED -eq '1'){Start-Sleep -Seconds 25;$resources+=Res $cycles}
Key '^f';$frequent=[Diagnostics.Stopwatch]::StartNew()
PasteFind 'STRASSE';Ink 'any';$frequentMs=$frequent.Elapsed.TotalMilliseconds
Key '{ESC}';Ink 'empty'
if((Get-FileHash $note).Hash -cne $before){throw 'Find changed original note bytes'}
# Click the note with Find still open, then append and wait for the new active
# hit to paint. The query stays alive, the note owns input, and Undo is intact.
Key '^f';PasteFind 'ZXQEDIT';Ink 'empty'
[NativeSmoke]::Click($mainWindow,350,137);Key '^{HOME}';$edit=[Diagnostics.Stopwatch]::StartNew()
[Windows.Forms.Clipboard]::SetText('ZXQEDIT');Key '^v';Ink 'first'
$editMs=$edit.Elapsed.TotalMilliseconds
Wait-SavedText $note ('ZXQEDIT'+$text) 'Edit with Find open'
Key '^z'
Wait-SavedText $note $text 'Find-open Undo'
Ink 'empty'
if((Get-FileHash $note).Hash -cne $before){throw 'Undo changed original encoding'}
Key '{ESC}'
@{bytes=([IO.FileInfo]$note).Length;queryMs=$queries;revealMs=$reveals;rapidMs=$rapid;frequentToHighlightMs=$frequentMs;editToHighlightMs=$editMs;closed=$resources;sha256=(Get-FileHash $exe).Hash} |
    ConvertTo-Json -Depth 6 | Set-Content (Join-Path $resultDir 'find.json')

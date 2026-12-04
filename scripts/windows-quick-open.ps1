# Runs inside windows-smoke's disposable process, portable profile and catalog.
Add-Type -ReferencedAssemblies @('System.Drawing.Common','System.Drawing.Primitives','System.Runtime.InteropServices') -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class QuickFrame {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int width,int height,bool repaint);
    [StructLayout(LayoutKind.Sequential)] struct Rect {public int l,t,r,b;}
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    // Inspect the left edge of the centered card. Its two-pixel accent rail
    // identifies the selected row even if it contains entirely non-Latin text.
    public static int[] Inspect(Bitmap img,IntPtr h,int x0,int y0) {
        GetClientRect(h,out var r); double scale=GetDpiForWindow(h)/96.0;
        int left=(int)Math.Round(r.r/2.0-Math.Min(480*scale,r.r-24*scale)/2);
        int start=(int)Math.Round(r.b/2.0-190*scale),height=(int)Math.Round(380*scale);
        int best=0,mid=-1,edge=0;

        for(int x=0;x<11;x++){
            int length=0,border=0;
            for(int y=0;y<height;y++){
                int color=img.GetPixel(x0+left-3+x,y0+start+y).ToArgb()&0xffffff;
                border=color==0x2c352e?border+1:0;edge=Math.Max(edge,border);
                if(color==0xb3cfa2){
                    length++;
                    if(length>best){best=length;mid=start+y-length/2;}
                }else length=0;
            }
        }
        return new[]{edge>25?1:0,best>=18?mid:-1,left+32,mid>=r.b/2-12*scale?1:0};
    }
}
'@
[void][QuickFrame]::MoveWindow($mainWindow,0,0,900,680,$true)
Wait-SmokeForeground $mainWindow
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
function Keys([string]$value) { [Windows.Forms.SendKeys]::SendWait($value) }
function Frame {
    $bmp=Capture-Images ''
    try { return ,([QuickFrame]::Inspect($bmp,$mainWindow,$origin[0],$origin[1])) }
    finally { $bmp.Dispose() }
}
function Active-QuickPath {
    $json=Read-SmokeSnapshot (Join-Path $config 'session.json')
    if ($json) {
        $session=$json | ConvertFrom-Json
        if ($session.tabs.Count) {return $session.tabs[$session.active].Replace('\','/')}
    }
    return ''
}
function Await-Frame([bool]$panel,[bool]$selected,[bool]$compact=$false,[int]$seconds=15) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-Alive
        $frame=Frame
        if (($frame[0] -eq [int]$panel) -and (($frame[1] -ge 0) -eq $selected) -and (!$compact -or $frame[3] -eq 1)) { return ,$frame }
        Start-Sleep -Milliseconds 10
    } while ($timer.Elapsed.TotalSeconds -lt $seconds)
    throw "Quick Open frame mismatch, expected panel=$panel selected=$selected, got $frame"
}
function Paste-Query([string]$query) {
    Keys '^a'
    [Windows.Forms.Clipboard]::SetText($query)
    Keys '^v'
}
function Resources([int]$cycle) {
    $process.Refresh()
    [pscustomobject]@{cycle=$cycle; handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64;working=$process.WorkingSet64}
}
if ($env:ACCEPT_MODE) {
    . "$PSScriptRoot/acceptance/s41-independent.ps1"
    return
}
$needle='пЛАн.md'
Keys '^p'
$null=Await-Frame $true $true
Paste-Query $needle
$null=Await-Frame $true $true $true 60
# Commit a real selected result before timing. A clipboard/source receipt
# alone cannot prove that the rendered candidate was navigable.
Keys '{DOWN}'
Keys '{ENTER}'
Wait-ImageCondition { (Active-QuickPath) -ceq 'Right café/Notes/План.md' } 'Quick Open failed to navigate to second duplicate'
Keys '^p'
$null=Await-Frame $true $true
Paste-Query $needle
$position=Await-Frame $true $true $true
$shot=Capture-Images 'duplicate-results.png';$shot.Dispose()
[NativeSmoke]::Click($mainWindow,$position[2],$position[1])
Wait-ImageCondition { (Active-QuickPath) -ceq 'Left 東京/Notes/План.md' } 'Mouse did not open the first duplicate'
$latencies=@()
$cycles=@()
$resources=@()
for($i=-2;$i -lt 20;$i++) {
    $whole=[Diagnostics.Stopwatch]::StartNew()
    Keys '^p'
    $null=Await-Frame $true $true
    Paste-Query 'unmatched-4d031'
    $null=Await-Frame $true $false
    if($i -eq -1){$shot=Capture-Images 'no-results.png';$shot.Dispose()}
    Keys '^a'
    [Windows.Forms.Clipboard]::SetText($needle)
    $watch=[Diagnostics.Stopwatch]::StartNew()
    Keys '^v'
    $null=Await-Frame $true $true
    $sample=$watch.Elapsed.TotalMilliseconds
    Keys '{ESC}'
    $null=Await-Frame $false $false
    if ($i -ge 0) {$latencies+=$sample;$cycles+=$whole.Elapsed.TotalMilliseconds}
    if ($i -in -1,9,19) {$resources+=Resources ($i+1)}
}
# Verify focus was restored and query text never entered the Markdown.
Keys 'x'
Wait-SavedText (Join-Path $vault 'Left 東京/Notes/План.md') 'xLeft 東京' 'Editor focus restored after Escape'
Keys '^z'
Wait-SavedText (Join-Path $vault 'Left 東京/Notes/План.md') 'Left 東京' 'Undo restored exact note bytes'
if ((Get-FileHash $note).Hash -cne $before) {throw 'Quick Open changed original note'}
$state=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
if ($state.tabs.Count -ne 3) {throw 'Unexpected tab count'}
@{files=$QuickOpenFiles;warmups=2;queryToPresentedMs=$latencies;openFilterDismissMs=$cycles;matchedClosedState=$resources;executable=(Get-FileHash $exe).Hash} |
    ConvertTo-Json -Depth 5 | Set-Content (Join-Path $resultDir 'quick-open.json')

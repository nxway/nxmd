# The release binary receives client mouse messages. Locate the fixture in the
# painted window, then compare its saved UTF-8/CRLF bytes after each gesture.
$gestureVault=New-Item -ItemType Directory -Force (Join-Path $root 'gesture-vault')
$gestureFile=Join-Path $gestureVault '01 Gestures.md'
$gestureSource=@('one','two','three','four','![asset](asset.png){width=100}','<!-- table:grid cols=120,100 -->','| A | B |','| --- | --- |','| one | two |','','![late](late.png)','End') -join "`r`n"
[IO.File]::WriteAllText($gestureFile,$gestureSource,[Text.UTF8Encoding]::new($false))
Write-TestImage (Join-Path $gestureVault 'asset.png') 200 80 ([Drawing.Color]::Magenta)
Open-Dialog '^o'; Select-Path $gestureVault.FullName $true
Open-EditorFixture 0 '01 Gestures.md'
Wait-ImageCondition { (Color-Pixels 255 0 255) -gt 200 } 'Gesture fixture image never painted'
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives -TypeDefinition @'
using System;
using System.Drawing;
public static class GestureGeometry {
    // The magenta rectangle establishes the editor origin and the physical
    // pixel scale. Locate the text row centers and the first interior grid rail.
    public static int[] Locate(Bitmap b,int ox,int oy) {
        int left=b.Width,right=-1,bottom=-1,top=b.Height;
        for(int y=Math.Max(0,oy+65);y<Math.Min(oy+640,b.Height);y++)
            for(int x=Math.Max(0,ox+260);x<Math.Min(ox+820,b.Width);x++){
                var c=b.GetPixel(x,y);
                if(c.R>245 && c.G<10 && c.B>245) { left=Math.Min(left,x);right=Math.Max(right,x);top=Math.Min(top,y);bottom=Math.Max(bottom,y); }
            }
        if(right<left)throw new Exception("Missing magenta image");
        double scale=(right-left+1)/100.0;
        // Scan upward from the image, stopping above row one. The window
        // toolbar and tab labels can also intersect this x range.
        var centers=new int[4];
        int count=0,last=-1;
        for(int y=top-1;y>=Math.Max(0,oy+65) && count<4;y--){
            int ink=0;
            for(int x=left+2;x<left+45;x++){
                var c=b.GetPixel(x,y); if(c.G>130 && c.R>115)ink++;
            }
            if(ink>=2 && last<0)last=y;
            if(ink<2 && last>=0){centers[3-count++]=(last+y+1)/2;last=-1;}
        }
        if(count!=4)throw new Exception("Expected four text rows above image, found "+count);
        for(int i=1;i<4;i++){
            double height=(centers[i]-centers[i-1])/scale;
            if(height<18 || height>35)throw new Exception("Unexpected fixture row height "+height);
        }
        int edge=left+(int)Math.Round(142*scale),run=0;
        for(int y=bottom+2;y<Math.Min(bottom+180,b.Height);y++){
            bool rail=false;
            for(int x=edge-2;x<=edge+2;x++){
                var c=b.GetPixel(x,y); var bg=b.GetPixel(x+7,y);
                if(c.G>bg.G+12)rail=true;
            }
            run=rail?run+1:0;
            if(run==12)return new[]{right+1-ox,bottom+1-oy,edge-ox,y-oy,left-ox,centers[0]-oy,centers[2]-oy,centers[3]-oy,(int)Math.Round(60*scale)};
        }
        throw new Exception("Missing interior table rail at "+edge);
    }
}
'@
function Send-GesturePoint([int]$Msg,[int]$X,[int]$Y,[int]$Button) {
    [void][NativeSmoke]::SendMessage($mainWindow,$Msg,[IntPtr]$Button,[IntPtr](($Y -shl 16) -bor ($X -band 65535)))
}
function Hover-Gesture([int]$X,[int]$Y) {
    $screen=[NativeSmoke]::ScreenPoint($mainWindow,$X,$Y)
    [System.Windows.Forms.Cursor]::Position=[Drawing.Point]::new($screen[0],$screen[1])
    Send-GesturePoint 0x200 $X $Y 0
}
function Check-GestureBytes([string]$Expected,[string]$Label) {
    $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Expected)))
    Wait-ImageCondition { (Read-SmokeSnapshot $gestureFile -Hash) -ceq $hash } $Label
    "$Label SHA256=$hash" | Tee-Object -FilePath (Join-Path $resultDir 'gesture-results.txt') -Append
}
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
$frame=Capture-Images 'gesture-fixture.png'
try { $g=[GestureGeometry]::Locate($frame,$origin[0],$origin[1]) } finally { $frame.Dispose() }
function Resize-Gesture([int]$X,[int]$Y,[string]$Before,[string]$After) {
    Hover-Gesture $X $Y
    # Wait for the actual painted grip to install the horizontal resize cursor.
    Wait-ImageCondition { [GestureCursor]::IsResize() } "Resize grip unavailable at $X,$Y"
    Send-GesturePoint 0x201 $X $Y 1
    Send-GesturePoint 0x200 ($X+5) $Y 1
    Send-GesturePoint 0x200 ($X+10) $Y 1
    Send-GesturePoint 0x202 ($X+$g[8]) $Y 0
    Check-GestureBytes ($gestureSource.Replace($Before,$After)) "Autosaved $After on release"
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    Check-GestureBytes $gestureSource "Undo $After"
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class GestureCursor {
    [StructLayout(LayoutKind.Sequential)] struct Info { public int size,flags; public IntPtr cursor; public int x,y; }
    [DllImport("user32.dll")] static extern bool GetCursorInfo(ref Info i);
    [DllImport("user32.dll")] static extern IntPtr LoadCursor(IntPtr h,IntPtr resource);
    public static bool IsResize() { var i=new Info(); i.size=Marshal.SizeOf(i); return GetCursorInfo(ref i) && i.cursor==LoadCursor(IntPtr.Zero,(IntPtr)32644); }
}
'@
Resize-Gesture $g[0] $g[1] 'width=100' 'width=160'
Resize-Gesture $g[2] $g[3] 'cols=120,100' 'cols=180,100'

$grip=$g[4]-[int][Math]::Round($g[8]/4)
$inside=$g[4]+28
$afterThree=[int](($g[6]+$g[7])/2)-2
function Start-RowDrag {
    Hover-Gesture $grip $g[5]
    # Six dots appear in the margin only when the grip is ready.
    Wait-ImageCondition {
        $f=Capture-Images ''
        try {
            $p=[NativeSmoke]::ScreenPoint($mainWindow,$grip,$g[5])
            $bg=$f.GetPixel($p[0]-12,$p[1]).G
            $dots=0
            for($x=-6;$x -le 6;$x++){
                for($y=-7;$y -le 7;$y++){
                    if($f.GetPixel($p[0]+$x,$p[1]+$y).G -gt $bg+12){$dots++}
                }
            }
            $dots -ge 8
        } finally {$f.Dispose()}
    } 'Row grip did not paint'
    Send-GesturePoint 0x201 $grip $g[5] 1
    Send-GesturePoint 0x200 $inside $afterThree 1
}
# Positive control proves that the native press actually acquired row one.
Start-RowDrag
Send-GesturePoint 0x202 $inside $afterThree 0
Check-GestureBytes ($gestureSource.Replace("one`r`ntwo`r`nthree","two`r`nthree`r`none")) 'Row move saved'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Check-GestureBytes $gestureSource 'Undo row move'
Start-RowDrag
Write-TestImage (Join-Path $gestureVault 'late.png') 120 60 ([Drawing.Color]::Aqua)
Wait-ImageCondition { (Color-Pixels 0 255 255) -gt 200 } 'Pending image did not decode during the captured drag'
Send-GesturePoint 0x200 $inside $g[5] 1
Send-GesturePoint 0x202 $inside $g[5] 0
# Force a distinguishable durable edit so an unchanged file cannot pass before autosave.
[System.Windows.Forms.SendKeys]::SendWait('^{END}!')
Check-GestureBytes ($gestureSource+'!') 'Return to first row during image decode preserved every byte'

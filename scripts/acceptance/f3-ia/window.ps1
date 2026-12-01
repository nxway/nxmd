Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class IATableWindow {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool paint);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
}
'@
Wait-SmokeForeground $mainWindow
[void][IATableWindow]::SetCursorPos(15,15)
if($text.Contains('160,140')) {
    [void][IATableWindow]::MoveWindow($mainWindow,0,0,980,730,$true)
    Start-Sleep -Milliseconds 700
    $frame=Capture-Images 'before.png'
    try {
        $border=[Drawing.Color]::FromArgb(87,97,90).ToArgb()
        $rails=@(for($x=303;$x -lt 968;$x++){
            $ys=@(for($y=120;$y -lt 500;$y++){ if($frame.GetPixel($x,$y).ToArgb() -eq $border){$y} })
            if($ys.Count -ge 28){ [pscustomobject]@{x=$x;y=$ys[[int]($ys.Count/2)]} }
        })
    } finally { $frame.Dispose() }
    $rails | ConvertTo-Json | Set-Content (Join-Path $resultDir 'rails.json')
    if($rails.Count -ne 3){throw "Expected three painted borders, found $($rails.Count)"}
    $middle=$rails[1]
    [void][IATableWindow]::SetCursorPos($middle.x,$middle.y)
    Start-Sleep -Milliseconds 300
    [IATableWindow]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try{
        [void][IATableWindow]::SetCursorPos(($middle.x-8),$middle.y)
        Start-Sleep -Milliseconds 80
        [void][IATableWindow]::SetCursorPos(($middle.x-40),$middle.y)
    }finally{[IATableWindow]::mouse_event(4,0,0,0,[UIntPtr]::Zero)}
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-ImageCondition { (Read-SmokeSnapshot $note) -cne $text } 'No marker edit occurred'
    [IO.File]::Copy($note,(Join-Path $resultDir 'after.md'))
    "grip=$($middle.x) release=$($middle.x-40) y=$($middle.y)" | Set-Content (Join-Path $resultDir 'drag.txt')
    $frame=Capture-Images 'after.png';$frame.Dispose()
    if((Read-SmokeSnapshot $note) -cne $text.Replace('160,140','200,140')){throw 'Wrong RTL width persisted after outward drag'}
}else{
    foreach($width in @(790,860,960)){
        [void][IATableWindow]::MoveWindow($mainWindow,0,0,$width,730,$true)
        Start-Sleep -Milliseconds 500
        $frame=Capture-Images "width-$width.png";$frame.Dispose()
    }
    if ((Read-SmokeSnapshot $note -Hash) -ne $before){throw 'Reflow changed source'}
}

# Capture a full exact observation in each pointer state before the original drag.
# Coordinates are client pixels of the fixed release fixture on the 96-DPI desktop.
$geometryReceipts=@()
foreach ($phase in 'ordinary','hovered','ordinary-final') {
    $hovered=$phase -ceq 'hovered'
    if ($hovered) { $px=504;$py=353 } else { $px=100;$py=70 }
    Hover-Gesture $px $py
    $until=[Diagnostics.Stopwatch]::StartNew()
    do {
        $bitmap=Capture-Images ''
        try {
            $pos=[Windows.Forms.Cursor]::Position
            $windowInfo=[ReplayObserver]::Window($mainWindow)
            $rail=$bitmap.GetPixel($origin[0]+441,$origin[1]+319).G
            $button=$bitmap.GetPixel($origin[0]+284,$origin[1]+357).G
            $ink=[WidgetCapture]::Pixels($bitmap)
            $ready=($pos.X -eq $origin[0]+$px -and $pos.Y -eq $origin[1]+$py -and
                [NativeSmoke]::GetForegroundWindow() -eq $mainWindow -and
                $windowInfo[3] -eq 1 -and $windowInfo[5] -ne 0 -and $windowInfo[7] -eq $process.Id -and $windowInfo[0] -eq 96 -and
                $ink[0] -gt 200 -and $ink[1] -eq 0)
            $paintMatches=if($hovered){$rail -gt 160 -and $button -gt 90}else{$rail -lt 140 -and $button -lt 70}
            if($ready -and $paintMatches){
                $coords=[GestureGeometry]::Locate($bitmap,$origin[0],$origin[1])
                $bitmap.Save((Join-Path $resultDir "matched-$phase.png"),[Drawing.Imaging.ImageFormat]::Png)
                $geometryReceipts+=@{state=$phase;pointer=@($px,$py);screen_pointer=@($pos.X,$pos.Y);origin=$origin;window=$windowInfo;focus_class=[ReplayObserver]::FocusClass([IntPtr]$windowInfo[5]);geometry=$coords;rail_green=$rail;button_green=$button;decoded=$ink}
                break
            }
            if($until.Elapsed.TotalSeconds -ge 15){
                $bitmap.Save((Join-Path $resultDir "failed-$phase.png"),[Drawing.Imaging.ImageFormat]::Png)
                throw "Pointer state $phase unavailable; rail=$rail button=$button decoded=$ink window=$windowInfo pointer=$pos origin=$origin"
            }
        }finally{$bitmap.Dispose()}
        Start-Sleep -Milliseconds 18
    }while($true)
    $geometryReceipts | ConvertTo-Json -Depth 5 -AsArray | Set-Content (Join-Path $resultDir 'matched-geometry.json')
}

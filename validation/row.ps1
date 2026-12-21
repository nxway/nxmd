# S6 uses three vertical dots, a 22 px hover target and an explicit menu.
# Require the real Graphite control, then its painted Delete row indicator.
$origin = [NativeSmoke]::ScreenPoint($mainWindow,0,0)
$hover = [NativeSmoke]::ScreenPoint($mainWindow,380,209)
[System.Windows.Forms.Cursor]::Position = [Drawing.Point]::new($hover[0],$hover[1])
$grip = [int[]]@(0,0)
Wait-ImageCondition {
    $frame = Capture-Images ''
    try {
        $dot = [Drawing.Color]::FromArgb(145,145,145).ToArgb()
        for ($y=$hover[1]-60; $y -lt $hover[1]+60; $y++) {
            for ($x=$origin[0]+278; $x -lt $hover[0]; $x++) {
                if ($frame.GetPixel($x,$y).ToArgb() -ne $dot) {continue}
                $hits = 0
                foreach ($dy in -5,-4,-1,0,3,4) {
                    if ($frame.GetPixel($x-1,$y+$dy).ToArgb() -eq $dot -and
                        $frame.GetPixel($x,$y+$dy).ToArgb() -eq $dot) {$hits++}
                }
                if ($hits -eq 6) {
                    $grip[0]=$x; $grip[1]=$y
                    return $true
                }
            }
        }
        return $false
    } finally { $frame.Dispose() }
} 'First body row did not expose its menu handle'
$gx=$grip[0]; $gy=$grip[1]
[System.Windows.Forms.Cursor]::Position = [Drawing.Point]::new($gx,$gy)
Wait-ImageCondition {
    $frame = Capture-Images ''
    try {
        $accent = [Drawing.Color]::FromArgb(192,47,54).ToArgb()
        foreach ($dx in -8,8) {
            foreach ($dy in -8,8) {
                if ($frame.GetPixel($gx+$dx,$gy+$dy).ToArgb() -ne $accent) {return $false}
            }
        }
        return $frame.GetPixel($gx,$gy).ToArgb() -eq [Drawing.Color]::White.ToArgb()
    } finally { $frame.Dispose() }
} 'Row handle did not show its active target'
[NativeSmoke]::Click($mainWindow,($gx-$origin[0]),($gy-$origin[1]))
$menuX=$gx+11; $menuY=$gy+11
Wait-ImageCondition {
    $frame = Capture-Images ''
    try {
        $edge = [Drawing.Color]::FromArgb(73,73,73).ToArgb()
        return $frame.GetPixel($menuX,$menuY).ToArgb() -eq $edge -and
            $frame.GetPixel($menuX+201,$menuY+130).ToArgb() -eq $edge
    } finally { $frame.Dispose() }
} 'First body row did not open its four-command menu'
$deleteX=$menuX+110; $deleteY=$menuY+30+3*25+12
[System.Windows.Forms.Cursor]::Position = [Drawing.Point]::new($deleteX,$deleteY)
Wait-ImageCondition {
    $frame = Capture-Images ''
    try {
        return $frame.GetPixel($menuX+2,$deleteY).ToArgb() -eq [Drawing.Color]::FromArgb(255,133,139).ToArgb() -and
            $frame.GetPixel($deleteX,$deleteY).ToArgb() -eq [Drawing.Color]::FromArgb(48,48,48).ToArgb()
    } finally { $frame.Dispose() }
} 'Delete row did not show its destructive action indicator'
$shot=Capture-Images 'editor-table-delete.png';$shot.Dispose()
[NativeSmoke]::Click($mainWindow,($deleteX-$origin[0]),($deleteY-$origin[1]))

# Reuse the S6 native gesture and first-frame validators, adapted to the state model.
function Point-Block([int]$x,[int]$y) {
    Assert-Focus
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($client.X+$x),($client.Y+$y))
    Start-Sleep -Milliseconds 75
}
function Paragraphs {
    $bmp=[Drawing.Bitmap]::new("$out/01-prose.png")
    try {
        $bands=@()
        $prev=-20
        for($y=61;$y -lt 280;$y++){
            $hit=$false
            for($x=295;$x -lt 430;$x++){
                $c=$bmp.GetPixel($x,$y)
                if($c.R -gt 113 -and $c.G -gt 113 -and $c.B -gt 113){ $hit=$true;break }
            }
            if(!$hit){continue}
            if($y-$prev -gt 9){$bands+=@(@{first=$y;last=$y})}
            $bands[-1].last=$y
            $prev=$y
        }
        Write-Observation 'body rows' $bands
        $rows=@($bands|Where-Object {$_.last-$_.first -ge 7}|ForEach-Object {[int](($_.first+$_.last)/2)})
        if($rows.Count -lt 3 -or ($rows[1]-$rows[0]) -notin (46..82)){throw 'Missing paragraph geometry'}
        return $rows
    } finally {$bmp.Dispose()}
}
function Drag-Block([bool]$cancel){
    Point-Block 281 $rows[0]
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try{
        Start-Sleep -Milliseconds 140
        for($i=1;$i -le 6;$i++){
            Point-Block (281+$i*14) ($rows[0]+[int](($rows[1]+8-$rows[0])*$i/6.0))
        }
        if($cancel){
            Save-Frame '03-insertion'
            Send-Keys '{ESC}'
        }
    }finally{ [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    Start-Sleep -Milliseconds 250
    Move-Aside
}
function Set-TablePointer([int]$x,[int]$y) {
    Assert-Focus
    if (!$client.Contains($x+$client.X,$y+$client.Y)){throw 'Point outside NXMD'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x+$client.X,$y+$client.Y)
    Start-Sleep -Milliseconds 230
    Assert-Focus
    Write-Observation 'hover' @{x=$x;y=$y}
}
function Read-Grid([string]$name,[int]$first=160) {
    # Analyze the very first retained frame. The fixed-width fixture has four
    # vertical and five horizontal rails. Each remains visible under the caret.
    $img=[Drawing.Bitmap]::new("$out/$name.png")
    try {
        $border=[Drawing.Color]::FromArgb(87,87,87).ToArgb()
        $xs=@(for ($x=270; $x -lt $img.Width-8; $x++) {
            $count=0
            for ($y=58; $y -lt $img.Height-48; $y++) {
                if ($img.GetPixel($x,$y).ToArgb() -eq $border){$count++}
            }
            if ($count -ge 112){$x}
        })
        if ($xs.Count -ne 4){throw "Missing or unexpected grid rails ($name): $($xs -join ',')"}
        $ys=@(for ($y=58; $y -lt $img.Height-48; $y++) {
            $count=0
            for ($x=$xs[0]; $x -le $xs[3]; $x++) {
                if ($img.GetPixel($x,$y).ToArgb() -eq $border){$count++}
            }
            if ($count -ge $xs[3]-$xs[0]-5){$y}
        })
        Write-Observation 'grid' @{frame=$name;vertical=$xs;horizontal=$ys}
        if ($ys.Count -ne 5){throw "Missing or unexpected row borders ($name): $($ys -join ',')"}
        foreach ($i in 0..2) {
            $delta=$xs[$i+1]-$xs[$i]
            if ([Math]::Abs($delta-@($first,156,138)[$i]) -gt 1){throw "Wrong column width $i at $name"}
        }
        return [pscustomobject]@{x=$xs;y=$ys}
    } finally { $img.Dispose() }
}
function Assert-Handle([string]$name,[int]$x,[int]$y) {
    $img=[Drawing.Bitmap]::new("$out/$name.png")
    try {
        $control=[Drawing.Color]::FromArgb(192,47,54).ToArgb()
        $count=0
        for ($i=$x-9; $i -le $x+9; $i++){
            for ($j=$y-9; $j -le $y+9; $j++){
                if ($img.GetPixel($i,$j).ToArgb() -eq $control){$count++}
            }
        }
        Write-Observation 'menu-target' @{frame=$name;x=$x;y=$y;pixels=$count}
        if ($count -lt 240){throw "Missing hover target ($name)"}
    } finally { $img.Dispose() }
}
function Invoke-TableClick([int]$x,[int]$y) {
    Invoke-Click ($client.X+$x) ($client.Y+$y)
}
function Send-TableMouse([uint32]$down,[uint32]$up) {
    Assert-Focus
    [S5Gui]::mouse_event($down,0,0,0,[UIntPtr]::Zero)
    try { Start-Sleep -Milliseconds 35 } finally { [S5Gui]::mouse_event($up,0,0,0,[UIntPtr]::Zero) }
}
function Select-FirstFolder {
    Send-Keys '^+e'
    Send-Keys '{HOME}'
}
function Invoke-FolderEntry([string]$key,[string]$dest,[string]$label) {
    Select-FirstFolder
    Send-Keys $key
    Set-FieldText $dest
    Send-Keys '^a'
    Check-Copy $dest -Current
    Save-Frame "$label-entry"
    Send-Keys '{ENTER}'
}

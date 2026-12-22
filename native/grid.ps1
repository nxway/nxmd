$relative="Trail.md"
function Assert-Source([string]$name,[string]$expected) {
    $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
    Send-Keys '^s'
    Wait-Check $name { (Read-SmokeSnapshot $note -Hash) -ceq $hash }
    $value=Read-SmokeSnapshot $note
    Write-Observation "saved-$name" @{sha256=$hash;source=$value}
    if (![string]::Equals($value,$expected,[StringComparison]::Ordinal)){throw "Exact Markdown mismatch at $name"}
}
function Set-TablePointer([int]$x,[int]$y) {
    Assert-Focus
    if (!$client.Contains($x+$client.X,$y+$client.Y)){throw 'Point outside NXMD'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x+$client.X,$y+$client.Y)
    Start-Sleep -Milliseconds 230
    Assert-Focus
    Write-Observation 'hover' @{x=$x;y=$y}
}
function Read-Grid([string]$name) {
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
            if ([Math]::Abs($delta-@(160,156,138)[$i]) -gt 1){throw "Wrong column width $i at $name"}
        }
        return [pscustomobject]@{x=$xs;y=$ys}
    } finally { $img.Dispose() }
}
function Send-TableMouse([uint32]$down,[uint32]$up) {
    Assert-Focus
    [S5Gui]::mouse_event($down,0,0,0,[UIntPtr]::Zero)
    try { Start-Sleep -Milliseconds 35 } finally { [S5Gui]::mouse_event($up,0,0,0,[UIntPtr]::Zero) }
}
    $note=Join-Path $vault $relative
    $source=@(
        '# Trail survey',
        'North approach · 12 October',
        '',
        '<!-- table:grid cols=160,156,138 -->',
        '| Station | Elevation | Route |',
        '| :-- | --: | :-- |',
        '| Pine saddle | 1,840 m | North path |',
        '| East pass | 2,165 m | Upper trail |',
        '| Summit | 3,002 m | Main route |'
    ) -join "`r`n"

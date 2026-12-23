# The same CF_DIB clipboard path as scripts/windows-images-smoke.ps1.
function Test-Attachment([string]$mode) {
    $folder=''
    $filename='image-1.png'
    switch ($mode){
        'note' {
            $y=106
            $dest='Trails'
            $prefix=''
        }
        'vault' {
            $y=154
            $dest=''
            $prefix='../'
            $filename='image-2.png'
            [IO.File]::WriteAllBytes("$vault/image-1.png",$ridge)
            $collisionHash=(Get-FileHash "$vault/image-1.png").Hash
        }
        'vault_folder' {
            $y=202
            $folder='Resources/空 白'
            $dest=$folder
            $prefix='../Resources/%E7%A9%BA%20%E7%99%BD/'
        }
        'note_folder' {
            $y=250
            $folder='Images/Field notes'
            $dest="Trails/$folder"
            $prefix='Images/Field%20notes/'
        }
    }
    $target=if ($dest){Join-Path $vault "$dest/$filename"} else {Join-Path $vault $filename}
    $markdown="![]($prefix$filename)"
    $expected=Get-TextHash ([string][char]0xfeff + $source + "`n$markdown`n")
    Write-Observation 'expected-paste' @{target=$target;markdown=$markdown;hash=$expected}
    Start-NativeApp
    Open-Settings
    Invoke-Panel 70 137
    Invoke-Panel 340 $y
    if ($folder) {
        Set-FieldText $folder
        Send-Keys '^a'
        if ((Get-Selection) -cne $folder){throw 'Folder field mismatch'}
    }
    Save-Frame 'destination'
    Assert-Pristine
    Send-Keys '^s'
    Save-Frame 'before'
    if ($mode -eq 'note') {
        if (Test-Path $prefs){throw 'Unchanged note-adjacent default published preferences'}
    } else {
        $state=Read-Preferences 'destination' 'graphite'
        Assert-DefaultEditor $state.editor
        if ($state.attachments.location -cne $mode -or $state.attachments.folder -cne $folder){throw 'Attachment preference mismatch'}
        Stop-NativeApp
        Start-NativeApp
    }
    if ($folder -and (Test-Path -LiteralPath (Join-Path $vault $dest))){throw 'Settings created a folder before import'}
    Send-Keys '^{END}'
    $bitmap=[Drawing.Bitmap]::new(72,48)
    $graphics=[Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.Clear([Drawing.Color]::Lime)
        [Windows.Forms.Clipboard]::SetImage($bitmap)
    } finally { $graphics.Dispose();$bitmap.Dispose() }
    Send-Keys '^v'
    Wait-Check 'native bitmap paste, location and byte-exact autosave' {
        (Test-Path -LiteralPath $target) -and (Read-SmokeSnapshot $note -Hash) -eq $expected
    } 18
    Copy-Item -LiteralPath $note -Destination "$out/pasted.md"
    $png=(Get-FileHash -LiteralPath $target).Hash
    $decoded=[Drawing.Bitmap]::new($target)
    try {
        $rgb=$decoded.GetPixel(36,24).Name
        Write-Observation 'png' @{sha256=$png;width=$decoded.Width;height=$decoded.Height;center=$rgb;source=(Read-SmokeSnapshot $note -Hash)}
        if ($decoded.Width -ne 72 -or $decoded.Height -ne 48 -or $rgb -ne 'ff00ff00'){throw 'Incorrect PNG content'}
    } finally { $decoded.Dispose() }
    Send-Keys '^{HOME}'
    Save-Frame 'pasted'
    $paint=[Drawing.Bitmap]::new("$out/pasted.png")
    try {
        $pixels=0
        for ($x=280; $x -lt $paint.Width; $x+=3){
            for ($line=82; $line -lt $paint.Height-28; $line+=3){
                $color=$paint.GetPixel($x,$line)
                if ($color.R -lt 12 -and $color.G -gt 243 -and $color.B -lt 12){$pixels++}
            }
        }
        Write-Observation 'live-image' @{sampled_lime_pixels=$pixels;stride=3}
        if ($pixels -lt 150){throw 'Inserted image not visible in the editor'}
    } finally { $paint.Dispose() }
    Send-Keys '^z'
    Send-Keys '^s'
    Wait-Check 'undo restores BOM and bytes' { (Read-SmokeSnapshot $note -Hash) -eq $original }
    Send-Keys '^+z'
    Send-Keys '^s'
    Wait-Check 'redo retains exact Markdown' { (Read-SmokeSnapshot $note -Hash) -eq $expected }
    Send-Keys '^z'
    Send-Keys '^s'
    Wait-Check 'second undo' { (Read-SmokeSnapshot $note -Hash) -eq $original }
    Stop-NativeApp
    if ((Get-FileHash -LiteralPath $target).Hash -ne $png){throw 'Undo changed attachment'}
    $count=@(Get-ChildItem $vault -File -Recurse -Filter 'image-*.png').Count
    if ($mode -eq 'vault') {
        if ($count -ne 2 -or (Get-FileHash "$vault/image-1.png").Hash -ne $collisionHash){throw 'Image collision clobbered an existing file'}
    } elseif ($count -ne 1){throw 'Unexpected attachment count'}
}
function Test-InvalidFolder {
    Start-NativeApp
    Open-Settings
    Invoke-Panel 70 137
    Invoke-Panel 340 202
    $i=0
    foreach($bad in '../escaped','.obsidian/files','NUL','Images//Archive'){
        $i++
        Set-FieldText $bad
        Send-Keys '^s'
        Save-Frame "invalid-$i"
        Assert-Pristine
        Send-Keys '^a'
        if ((Get-Selection) -cne $bad){throw 'Invalid edit lost focus or value'}
    }
    Send-Keys '{ESC}'
    Save-Frame 'cancelled'
    Assert-Canvas '171717'
    Stop-NativeApp
    if ((Test-Path "$scratch/escaped") -or (Test-Path $prefs)){throw 'Cancelled folder was published'}
}

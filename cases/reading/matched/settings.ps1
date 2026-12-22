function Assert-Pristine {
    if((Read-SmokeSnapshot $note -Hash) -ne $original){throw 'Source changed during preview'}
    if(Test-Path -LiteralPath $prefs){throw 'Premature settings publication'}
}
function Assert-Palette($actual,$expected) {
    if (@($expected.psobject.Properties).Count -ne 61 -or @($actual.psobject.Properties).Count -ne 61){throw 'Palette size'}
    foreach ($key in $expected.psobject.Properties.Name){
        if ($actual.psobject.Properties.Name -cnotcontains $key -or $actual.$key -cne $expected.$key){throw "Unexpected role $key"}
    }
    Write-Observation 'palette' @{matched=61;canvas=$actual.canvas;selection=$actual.selection_rgba}
}
function Read-Preferences([string]$name,[string]$theme) {
    Wait-Check 'settings publication' { Test-Path -LiteralPath $prefs } 4
    $state=Read-SmokeSnapshot $prefs | ConvertFrom-Json
    Copy-Item -LiteralPath $prefs -Destination "$out/$name.json"
    Write-Observation 'settings' $state
    if ($state.version -ne 2 -or $state.theme -cne $theme -or !$state.editor -or !$state.attachments -or
        @($state.custom.psobject.Properties).Count -ne 61){throw "Invalid v2 settings or wrong theme, expected $theme"}
    return $state
}
function Assert-DefaultEditor($ed) {
    if($null -ne $ed.font_family -or $ed.font_size -ne 18 -or $ed.line_height -ne 145 -or $ed.paragraph_spacing -ne 0 -or
        $ed.heading_spacing -ne 0 -or $ed.content_width -ne 760 -or $ed.horizontal_padding -ne 40){throw 'Wrong default editor preferences'}
}
function Assert-DefaultFiles($files) {
    if ($files.location -cne 'note' -or $files.folder -cne ''){throw 'Wrong default image location'}
}
function Test-Appearance {
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Save-Frame 'graphite-note'
    Assert-Canvas '171717'
    Open-Settings
    Save-Frame 'appearance'
    Assert-Pixel '352124' ($left+127) ($top+65)
    Invoke-Panel 425 138
    Save-Frame 'dark'
    Assert-Pixel '343434' ($left+127) ($top+65)
    Invoke-Panel 581 138
    Save-Frame 'bright'
    Assert-Pixel 'DCDCDC' ($left+127) ($top+65)
    Invoke-Panel 738 138
    Save-Frame 'custom'
    Send-Keys '{ESC}'
    Assert-Pristine
    Send-Keys '^+l'
    Invoke-Click ($client.Right-66) ($client.Y+22)
    Save-Frame 'gear-hidden-explorer'
    Assert-Pixel '352124' ($left+127) ($top+65)
    Invoke-Panel 70 173
    Save-Frame 'shortcuts'
    Assert-Pixel '352124' ($left+127) ($top+173)
    Send-Keys '^{TAB}'
    Save-Frame 'about'
    Assert-Pixel '352124' ($left+127) ($top+209)
    Send-Keys '^+{TAB}'
    Save-Frame 'reverse-navigation'
    Assert-Pixel '352124' ($left+127) ($top+173)
    Invoke-Panel 822 19
    Send-Keys '^+l'
    Open-Settings
    Invoke-Panel 738 138
    Set-WindowSize 650 558
    Save-Frame 'compact-custom'
    Set-WindowSize
    Invoke-Panel 70 101
    Save-Frame 'editor-default'
    Set-WindowSize 650 558
    Save-Frame 'compact-editor'
    Set-WindowSize
    Invoke-Panel 70 137
    Save-Frame 'attachment-default'
    Set-WindowSize 650 558
    Save-Frame 'compact-attachments'
    Set-WindowSize
    Invoke-Panel 70 65
    Invoke-Panel 581 138
    Invoke-Panel 682 553
    Save-Frame 'cancelled'
    Assert-Canvas '171717'
    Assert-Pristine
    Stop-NativeApp
    if (!(Get-Content $session -Raw | ConvertFrom-Json).sidebar_visible){throw 'Explorer not restored'}
}
function Test-Palette {
    Start-NativeApp
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Send-Keys '{UP}{HOME}+{END}'
    $selected=Get-Selection
    if(!$selected.Contains('North approach')){throw 'Wrong original editor selection'}
    Open-Settings
    Invoke-Panel 738 138
    Invoke-Panel 228 290
    Save-Frame 'picker'
    Invoke-Panel 538 261
    Invoke-Panel 419 172
    Invoke-Panel 217 318
    Send-Keys '^a'
    $picked=Get-Selection
    if($picked -ceq '#171717' -or $picked -cnotmatch '^#[0-9A-F]{6}$'){throw 'Plane/hue selection did not change color'}
    Set-FieldText '#182634'
    Save-Frame 'hex'
    Invoke-Panel 325 318
    Send-Keys '^a'
    if ((Get-Selection) -cne '24'){throw 'HEX did not update red'}
    Set-FieldText '256'
    Send-Keys '^s'
    Save-Frame 'invalid-channel'
    Assert-Pristine
    Set-FieldText '18'
    Invoke-Panel 391 318
    Set-FieldText '34'
    Invoke-Panel 459 318
    Set-FieldText '56'
    Invoke-Panel 217 318
    Send-Keys '^a'
    if ((Get-Selection) -cne '#122238'){throw 'RGB did not update HEX'}
    Save-Frame 'rgb'
    Assert-Pristine
    Invoke-Panel 784 554
    Save-Frame 'custom-note'
    $s=Read-Preferences 'saved' 'custom'
    if ($s.custom.canvas -cne '#122238'){throw 'Incorrect saved canvas'}
    Assert-DefaultEditor $s.editor
    Assert-DefaultFiles $s.attachments
    Assert-Canvas '122238'
    if ((Get-Selection) -cne $selected){throw 'Picker replaced source selection'}
    Stop-NativeApp
    Start-NativeApp
    Save-Frame 'restart'
    Assert-Canvas '122238'
    Open-Settings
    Invoke-Panel 739 138
    Invoke-Panel 770 250
    Send-Keys '^s'
    Save-Frame 'reset-group'
    $reset=Read-Preferences 'reset-group' 'custom'
    Assert-Palette $reset.custom $graphite.colors
    Assert-Canvas '171717'
    Open-Settings
    Invoke-Panel 425 138
    Invoke-Panel 250 290
    Save-Frame 'seed-from-dark'
    Invoke-Panel 228 290
    Invoke-Panel 217 318
    Set-FieldText '#182634'
    Save-Frame 'changed-token'
    Invoke-Panel 774 37
    Save-Frame 'token-reset'
    Send-Keys '^s'
    $seed=Read-Preferences 'seeded' 'custom'
    if ($seed.base -cne 'dark' -or $seed.custom.canvas -cne '#202020'){throw 'Reset missed chosen base'}
    Assert-Canvas '202020'
    Stop-NativeApp
}
function Submit-Path([string]$path,[string]$name) {
    Set-FieldText $path
    if ($name -in 'export','import') {
        # Exercise real field editing and independent clipboard publication
        # with the quoted Snow and unquoted Evening paths, both containing CJK.
        Send-Keys 'x'
        Send-Keys '^a'
        if ((Get-Selection) -cne ($path+'x')){throw "Typed suffix or Unicode selection failed for $name"}
        Send-Keys '{END}'
        Send-Keys '{BACKSPACE}'
        Send-Keys '^a'
        if ((Get-Selection) -cne $path){throw "Edited Unicode path mismatch for $name"}
        Send-Keys '{END}'
        Assert-Pristine
    }
    if($name){Save-Frame "$name-path"}
    Send-Keys '{ENTER}'
    Start-Sleep -Milliseconds 240
    Assert-Focus
    if($name){Save-Frame "$name-return"}
}
function Test-Transfer {
    Start-NativeApp
    $file=Join-Path $scratch 'Granite 雪.json'
    $cancelled=Join-Path $scratch 'cancel.json'
    $blocked=Join-Path $config 'forbidden.json'
    $collision=Join-Path $scratch 'existing.json'
    [IO.File]::WriteAllText($collision,'preserve file')
    $bad=Join-Path $scratch 'array.json'
    $colors=Get-Content "$PSScriptRoot/graphite.json" -Raw | ConvertFrom-Json
    $colors.colors.canvas='#243728'
    $colors.colors.selection_rgba='#9370EC6A'
    $incoming=Join-Path $scratch 'Meadow 夕.json'
    [IO.File]::WriteAllText($incoming,($colors | ConvertTo-Json -Depth 6))
    [IO.File]::WriteAllText($bad,('[1,"graphite",'+($colors.colors | ConvertTo-Json -Compress)+']'))
    $inHash=(Get-FileHash $incoming).Hash
    Open-Settings
    Invoke-Panel 738 138
    Invoke-Panel 698 201
    Set-FieldText $cancelled
    Send-Keys '^s'
    Save-Frame 'pending-export'
    Assert-Pristine
    Send-Keys '{ESC}'
    if (Test-Path $cancelled){throw 'Exported without explicit submission'}
    Invoke-Panel 596 201
    Submit-Path $bad 'invalid-import'
    Send-Keys '{ESC}'
    Invoke-Panel 698 201
    Submit-Path $collision 'collision'
    if([IO.File]::ReadAllText($collision) -cne 'preserve file'){throw 'Existing export overwritten'}
    Submit-Path $blocked 'protected'
    if(Test-Path $blocked){throw 'Export entered portable data'}
    Submit-Path ('"'+$file+'"') 'export'
    if (!(Test-Path $file)){throw 'Missing quoted path export'}
    Copy-Item $file "$out/export.json"
    $theme=Get-Content $file -Raw | ConvertFrom-Json
    if ($theme.version -ne 1 -or $theme.base -cne 'graphite' -or @($theme.psobject.Properties).Count -ne 3){throw 'Not a v1 theme-only export'}
    Assert-Palette $theme.colors $graphite.colors
    Assert-Pristine
    Invoke-Panel 596 201
    Submit-Path $incoming 'import'
    Assert-Pristine
    Send-Keys '^s'
    Save-Frame 'saved'
    $s=Read-Preferences 'saved' 'custom'
    Assert-Palette $s.custom $colors.colors
    Assert-Canvas '243728'
    if ((Get-FileHash $incoming).Hash -ne $inHash){throw 'Import changed source theme'}
    Copy-Item $incoming "$out/import.json"
    Copy-Item $bad "$out/invalid.json"
    Stop-NativeApp
}
function Test-Contrast {
    $low=Get-Content "$PSScriptRoot/graphite.json" -Raw | ConvertFrom-Json
    $low.colors.canvas='#181818'
    $low.colors.text='#181818'
    $low.colors.editor_text='#181818'
    $file=Join-Path $scratch 'low.json'
    [IO.File]::WriteAllText($file,($low | ConvertTo-Json -Depth 6))
    Start-NativeApp
    Open-Settings
    Invoke-Panel 738 138
    Invoke-Panel 596 201
    Submit-Path $file 'low-contrast'
    Assert-Pixel '171717' ($left+171) ($top+74)
    Assert-Pristine
    Send-Keys '^s'
    Save-Frame 'saved'
    Assert-Canvas '181818'
    $s=Read-Preferences 'low' 'custom'
    Assert-Palette $s.custom $low.colors
    Open-Settings
    Invoke-Panel 787 201
    Save-Frame 'reset-all'
    Send-Keys '^s'
    $s=Read-Preferences 'restored' 'custom'
    Assert-Palette $s.custom $graphite.colors
    Assert-Canvas '171717'
    Stop-NativeApp
}
function Test-Protected {
    $array='[1,"custom","graphite",'+($graphite.colors | ConvertTo-Json -Compress)+']'
    $unknown='{"version":4294967295,"extension":"preserve"}'
    $broken='{"version":2,"theme":"graphite",'
    $invalidEditor=[ordered]@{
        version=2;theme='bright';base='graphite';custom=$graphite.colors
        editor=@($null,18,145,0,0,760,40); attachments=@{location='note';folder=''}
    } | ConvertTo-Json -Depth 6
    $n=0
    foreach ($wire in $array,$unknown,$broken,$invalidEditor){
        $n++
        [IO.File]::WriteAllText($prefs,$wire)
        $before=(Get-FileHash $prefs).Hash
        Copy-Item $prefs "$out/$n-before.json"
        Start-NativeApp
        Assert-Canvas '171717'
        Open-Settings
        Invoke-Panel 425 138
        Send-Keys '^s'
        Save-Frame "$n-protected"
        Send-Keys '{ESC}'
        Assert-Canvas '171717'
        Stop-NativeApp
        Copy-Item $prefs "$out/$n-after.json"
        if ((Get-FileHash $prefs).Hash -ne $before){throw "Invalid settings replaced $n"}
    }
}
function Test-Legacy {
    $legacy=[ordered]@{version=1;theme='dark';base='graphite';custom=$graphite.colors}
    [IO.File]::WriteAllText($prefs,($legacy | ConvertTo-Json -Depth 6))
    $before=(Get-FileHash $prefs).Hash
    Copy-Item $prefs "$out/original.json"
    Start-NativeApp
    Save-Frame 'legacy'
    Assert-Canvas '202020'
    Open-Settings
    Send-Keys '^s'
    Stop-NativeApp
    if ((Get-FileHash $prefs).Hash -ne $before){throw 'Silent settings upgrade'}
    Start-NativeApp 'bright'
    Save-Frame 'override'
    Assert-Canvas 'FAFAFA'
    Open-Settings
    Send-Keys '^s'
    if ((Get-FileHash $prefs).Hash -ne $before){throw 'CLI override promoted'}
    Open-Settings
    Invoke-Panel 70 101
    Invoke-Panel 803 117
    Send-Keys '^s'
    Save-Frame 'edited'
    $s=Read-Preferences 'upgraded' 'dark'
    if ($s.editor.font_size -ne 19){throw 'No editor change under launch override'}
    Assert-Palette $s.custom $graphite.colors
    Assert-Canvas 'FAFAFA'
    Stop-NativeApp
    Start-NativeApp
    Save-Frame 'restored'
    Assert-Canvas '202020'
    Stop-NativeApp
}
function Test-Conflict {
    Start-NativeApp
    Open-Settings
    Invoke-Panel 425 138
    Send-Keys '^s'
    $s=Read-Preferences 'baseline' 'dark'
    $before=(Get-FileHash $prefs).Hash
    Open-Settings
    Invoke-Panel 581 138
    $hold=[IO.File]::Open($prefs,'Open','Read','Read')
    try {
        Send-Keys '^s'
        Save-Frame 'denied'
        if ((Get-FileHash $prefs).Hash -ne $before){throw 'Denied replacement changed destination'}
    } finally { $hold.Dispose() }
    Send-Keys '{ESC}'
    Assert-Canvas '202020'
    Open-Settings
    Invoke-Panel 581 138
    $s.theme='graphite'
    [IO.File]::WriteAllText($prefs,($s | ConvertTo-Json -Depth 6))
    $otherHash=(Get-FileHash $prefs).Hash
    Copy-Item $prefs "$out/external.json"
    Send-Keys '^s'
    Save-Frame 'external-change'
    Send-Keys '{ESC}'
    Assert-Canvas '202020'
    Stop-NativeApp
    if ((Get-FileHash $prefs).Hash -ne $otherHash){throw 'External update overwritten'}
}
function Get-TextHash([string]$text) {
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text)))
}
function Test-Editor {
    Start-NativeApp
    Send-Keys '^{END}'
    Send-Keys 'x'
    $edited=Get-TextHash ($source+'x')
    Open-Settings
    Invoke-Panel 70 101
    Invoke-Panel 803 117
    Invoke-Panel 803 157
    Save-Frame 'preview'
    Send-Keys '{ESC}'
    if (Test-Path $prefs){throw 'Cancelled editor preview persisted'}
    Send-Keys '^s'
    Wait-Check 'precise pending note save' { (Read-SmokeSnapshot $note -Hash) -eq $edited }
    Save-Frame 'before'
    Open-Settings
    Invoke-Panel 70 101
    Save-Frame 'defaults'
    Invoke-Panel 660 77
    Send-Keys 'c'
    Save-Frame 'fonts'
    Send-Keys '{ENTER}'
    Save-Frame 'font-selected'
    foreach ($y in 117,157,197,237,277,317){Invoke-Panel 803 $y}
    Save-Frame 'adjusted'
    if ((Read-SmokeSnapshot $note -Hash) -ne $edited -or (Test-Path $prefs)){throw 'Editor preview changed disk state'}
    Send-Keys '^s'
    Save-Frame 'applied'
    $s=Read-Preferences 'applied' 'graphite'
    $ed=$s.editor
    if ($ed.font_family -notlike 'c*' -or $ed.font_size -ne 19 -or $ed.line_height -ne 150 -or
        $ed.paragraph_spacing -ne 1 -or $ed.heading_spacing -ne 1 -or $ed.content_width -ne 780 -or $ed.horizontal_padding -ne 44){
        throw "Unexpected editor values $($ed | ConvertTo-Json -Compress)"
    }
    # Enter must also collapse the list. Its open surface covers the two
    # 28 px stepper borders visible at the original font-size row.
    $frame=[Drawing.Bitmap]::new("$out/font-selected.png")
    try {
        $border=0
        for ($x=784; $x -le 792; $x++){
            $xx=$left-$client.X+$x
            $yy=$top-$client.Y+117
            if ($frame.GetPixel($xx,$yy).Name -eq 'ff494949' -and
                $frame.GetPixel($xx+27,$yy).Name -eq 'ff494949'){ $border++ }
        }
        Write-Observation 'stepper-after-enter' @{visible=$border}
        if (!$border){throw 'Font selector still covers the size control after Enter'}
    } finally { $frame.Dispose() }
    Assert-DefaultFiles $s.attachments
    Send-Keys '^z'
    Send-Keys '^s'
    Wait-Check 'Undo through Settings' { (Read-SmokeSnapshot $note -Hash) -eq $original }
    Send-Keys '^+z'
    Send-Keys '^s'
    Wait-Check 'Redo through Settings' { (Read-SmokeSnapshot $note -Hash) -eq $edited }
    Send-Keys '^z'
    Send-Keys '^s'
    Wait-Check 'restored original' { (Read-SmokeSnapshot $note -Hash) -eq $original }
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 2}'
    Save-Frame 'editor-note'
    $persisted=(Get-FileHash $prefs).Hash
    Stop-NativeApp
    Start-NativeApp
    Save-Frame 'restart-note'
    Send-Keys '^f'
    Set-FieldText 'saddle'
    Save-Frame 'find'
    Open-Settings
    Invoke-Panel 70 101
    Save-Frame 'restart-options'
    Send-Keys '{ESC}'
    Send-Keys '^a'
    if((Get-Selection) -cne 'saddle'){throw 'Find field focus or content lost'}
    Send-Keys '{ESC}'
    if ((Get-FileHash $prefs).Hash -ne $persisted){throw 'Editor restart or cancel changed settings'}
    Open-Settings
    Invoke-Panel 70 101
    Invoke-Panel 740 37
    Save-Frame 'reset'
    Send-Keys '^s'
    $reset=Read-Preferences 'reset' 'graphite'
    Assert-DefaultEditor $reset.editor
    Stop-NativeApp
}
function Test-Workspace {
    Start-NativeApp
    # The first folder is Archive. Observe durable expansion after navigation.
    Invoke-Click ($client.X+100) ($client.Y+119)
    # Expanding a tree row does not transfer keyboard focus to Markdown.
    # Reacquire the active document and prove the first line before moving.
    Invoke-Click ($client.X+340) ($client.Y+136)
    Send-Keys '^{HOME}'
    Send-Keys '+{RIGHT 8}'
    if ((Get-Selection) -cne 'Line 000'){throw 'Document focus witness failed after Explorer expansion'}
    Send-Keys '^{HOME}'
    Send-Keys '{DOWN 60}'
    Send-Keys '{HOME}'
    $offset=[Text.Encoding]::UTF8.GetByteCount($source.Substring(0,$source.IndexOf('Q60')))
    Wait-Check 'committed caret, viewport and Explorer expansion' {
        $state=Read-SmokeSnapshot $session | ConvertFrom-Json
        $state -and $state.carets.Count -gt 0 -and $state.carets[0].offset -eq $offset -and $state.carets[0].view -and
            $state.vault.explorer.Count -gt 0 -and $state.vault.explorer[0].expanded -contains 'Archive'
    }
    [IO.File]::WriteAllText("$out/committed.json",(Read-SmokeSnapshot $session))
    Save-Frame 'committed'
    Open-Settings
    Invoke-Panel 70 101
    Invoke-Panel 803 117
    Save-Frame 'reflow-preview'
    Send-Keys '{ESC}'
    Save-Frame 'cancelled'
    Assert-Pristine
    Open-Settings
    Invoke-Panel 425 138
    Send-Keys '^s'
    Save-Frame 'dark'
    Stop-NativeApp
    Copy-Item $session "$out/saved.json"
    $state=Get-Content $session -Raw | ConvertFrom-Json
    if ($state.carets[0].offset -ne $offset -or !$state.carets[0].view -or $state.carets[0].sha256 -ne $original -or
        $state.vault.explorer[0].expanded -notcontains 'Archive'){throw 'Settings lost the committed session'}
    Start-NativeApp
    Save-Frame 'restored'
    Assert-Canvas '202020'
    $saved=[Drawing.Bitmap]::new("$out/dark.png")
    $again=[Drawing.Bitmap]::new("$out/restored.png")
    try {
        $clip=[Drawing.Rectangle]::Intersect($screen,$client)
        $diff=0
        $ink=0
        for($iy=$client.Y+82-$clip.Y; $iy -lt $client.Bottom-28-$clip.Y; $iy++){
            for($ix=$client.X+320-$clip.X; $ix -lt $client.X+561-$clip.X; $ix++){
                $a=$saved.GetPixel($ix,$iy)
                if($a.R -gt 140){$ink++}
                if($a.ToArgb() -ne $again.GetPixel($ix,$iy).ToArgb()){$diff++}
            }
        }
        Write-Observation 'text-band' @{ink=$ink;different=$diff}
        # Keep the original assertion. Collect subsequent restart and
        # resize evidence even if it fails. No substitute frames.
        $originalDifference=$diff
        $originalInk=$ink
    } finally { $saved.Dispose(); $again.Dispose() }
    Send-Keys '+{RIGHT}'
    if((Get-Selection) -cne 'Q'){throw 'Wrong active caret on restart'}
    Send-Keys '{LEFT}'
    Stop-NativeApp
    # Another real launch, sampling first at native dimensions, then performing
    # the explicit resize from 50799204445. No keys between the two frames.
    Start-NativeApp
    Save-Frame 'before-driver-resize'
    [IO.File]::WriteAllText("$out/third-start.json",(Read-SmokeSnapshot $session))
    Set-WindowSize
    Save-Frame 'after-driver-resize'
    Send-Keys '+{RIGHT}'
    if((Get-Selection) -cne 'Q'){throw 'Source offset changed after explicit driver resize'}
    Send-Keys '{LEFT}'
    Stop-NativeApp
    $diff=$originalDifference
    $ink=$originalInk
    if($ink -lt 1000 -or $diff -ne 0){throw 'Visible text differs at unchanged client dimensions'}
}

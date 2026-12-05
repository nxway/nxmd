# Runs inside the existing disposable native fixture, reusing its capture and input primitives.
$mode=$env:FIND_IA_CELL
if ($mode -in 'idle','cycles') {
    $samples=@()
    # Both processes warm the same search path before the matched idle/activity split.
    for($i=0;$i -le 72;$i++){
        if($i -le 3 -or $mode -eq 'cycles'){
            Key '^f';PasteFind 'S42Needle';Ink 'first'
            Key '{ENTER}';Ink 'second';Key '{ESC}';Ink 'empty'
        }else{Start-Sleep -Milliseconds 500}
        if($i -in 3,15,27,39,51,63,72){
            Start-Sleep -Seconds 2
            $samples+=Res $i
            if((Get-FileHash $note).Hash -cne $before){throw 'source changed'}
            $samples | ConvertTo-Json | Set-Content (Join-Path $resultDir 'samples.json')
        }
    }
    Start-Sleep -Seconds 10
    $samples+=Res 73
    $samples | ConvertTo-Json | Set-Content (Join-Path $resultDir 'samples.json')
    return
}
function Shot([string]$n){$b=Capture-Images "$n.png";$b.Dispose()}
function Copy-Equals([string]$expected){
    [Windows.Forms.Clipboard]::SetText('sentinel-ia');Key '^c'
    Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq $expected } 'wrong focus, selection or clipboard bytes'
}
Key '^a';Copy-Equals $text
if($mode -eq 'narrow'){[void][FindFrame]::MoveWindow($mainWindow,0,0,640,520,$true)}
Key '^f';Key 'FindAlpha'
Start-Sleep -Milliseconds 700
Shot 'first-formatted';Key '^a';Copy-Equals 'FindAlpha'
Key '{ENTER}';Start-Sleep -Milliseconds 700;Shot 'overflow-forward'
Key '+{ENTER}';Start-Sleep -Milliseconds 700;Shot 'wrapped-reverse'
PasteFind '---';Start-Sleep -Milliseconds 700;Shot 'hidden'
PasteFind ('no-match-'*80);Start-Sleep -Milliseconds 600;Shot 'long-absent'
Key '{ESC}';Copy-Equals $text
if((Get-FileHash $note).Hash -cne $before){throw 'Search changed on-disk bytes'}
'PASS exact initial and restored selections, immediate typing/copy, exact disk bytes. Frames require independent visual inspection.' | Set-Content (Join-Path $resultDir 'interaction.txt')

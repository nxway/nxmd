# Preserve 49556969291 and 49557498576. Classify their extra EOF observation.
$frame=[IO.File]::ReadAllText("$PSScriptRoot/frame.ps1")
$header=($frame -split '(?m)^function Place-Witness',2)[0]
. ([ScriptBlock]::Create($header))
$endByte=[Text.Encoding]::UTF8.GetByteCount($alpha)
$expected=$body[-1]
function Check-SavedEnd([string]$tag,[bool]$requireView){
    Require-Offset 'Alpha.md' $endByte
    $before=Measure-Row "$tag-end" $false
    Finish
    Validate-Notes
    $exact=(Get-FileHash $session).Hash
    $state=Current
    if($requireView -and !$state.carets[0].view){throw 'Missing a fully visible EOF bookmark at distinct placement'}
    Event eofBefore @{tag=$tag;exact=$exact;state=$state;marker=$before}
    Launch
    Visible 1
    $after=Measure-Row "$tag-restart" $false
    if((Get-FileHash $session).Hash -ne $exact){throw 'changed EOF preimage'}
    if($requireView -and (Log-Text) -notmatch 'workspace viewport Restored\b'){throw 'Missing view completion'}
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '+{HOME}'
    Key '^c'
    Wait-Until {Test-ClipboardText $expected} 'exact EOF line from restored position'
    Event eofComparison @{tag=$tag;end=$before;again=$after;text=[Windows.Forms.Clipboard]::GetText();state=Current}
    Key '{END}'
    return [int[]]@($before,$after)
}
foreach($r in 'M','C'){
    $role=$r
    Seed $r $r
    Launch
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(23,23)
    Key '^{END}'
    $first=Check-SavedEnd "$role-direct" $false
    if([math]::Abs($first[0]-$first[1]) -gt 2){throw 'direct EOF divergent restart'}
    $point=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,0,0)
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(628,320)
    [ViewportWitness]::Down()
    Wait-Until {$y=Read-RowInk $point[0] ($point[1]+83) 704 ''; $y -ge 0 -and $y -lt ($first[0]-15)} 'shift to lower document boundary'
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(23,23)
    if($r -eq 'C'){
        Wait-Until {!!(Current).carets[0].view} 'viewport after downward scroll'
    }
    Start-Sleep -Milliseconds 950
    $second=Check-SavedEnd "$role-lower" ($r -eq 'C')
    if($r -eq 'M'){
       $reference=$first
       $lower=$second
       if([math]::Abs($lower[0]-$lower[1]) -lt 15){throw 'v4 did not discriminate EOF'}
    }else{
       if([math]::Abs($first[0]-$reference[0]) -gt 2 -or [math]::Abs($second[0]-$lower[0]) -gt 2){throw 'unmatched controls'}
       if([math]::Abs($second[0]-$second[1]) -gt 2){throw 'missed lower EOF'}
    }
    Finish
    Validate-Notes
}

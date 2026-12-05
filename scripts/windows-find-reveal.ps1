# Original 900 x 680 hosted Windows fixtures. Measure the actual active fill on
# screen, with a readable instance of the same word as the width reference.
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives -TypeDefinition @'
using System.Drawing;
public static class FindRevealFrame {
    // Limit both probes to the disposable note and the control's DPI/layout.
    public static int[] Active(Bitmap b, int left, int top, int right, int bottom) {
        int lo=right, hi=left-1;
        for(int y=top;y<bottom;y++)
            for(int x=left;x<right;x++) {
                int rgb=b.GetPixel(x,y).ToArgb()&0xffffff;
                if(rgb==0x977c45 || rgb==0x997e48) {
                    if(x<lo)lo=x;
                    if(x>hi)hi=x;
                }
            }
        return hi<lo ? new[]{-1,-1,0} : new[]{lo,hi,hi-lo+1};
    }
    // "1 / 2 · source only" extends into this region. A plain "1 / 2"
    // leaves only the dark query/panel background here; retain the raw frame.
    public static bool ExtendedLabel(Bitmap b, int closeX, int centerY) {
        int ink=0;
        for(int y=centerY-8;y<=centerY+8;y++)
            for(int x=closeX-155;x<closeX-108;x++){
                var c=b.GetPixel(x,y);
                if(c.R>110 && c.G>110 && c.B>110)ink++;
            }
        return ink>5;
    }
}
'@
function Measure-FindFrame([string]$name,[int]$y1,[int]$y2,[int]$reference,[int]$longLabel=-1) {
    $deadline=[DateTime]::UtcNow.AddSeconds(15)
    $ctrl=[FindFrame]::HeaderControl($mainWindow,47)
    do {
        Assert-Alive
        $bmp=Capture-Images ''
        try {
            $extent=[FindRevealFrame]::Active($bmp,$origin[0]+267,$origin[1]+$y1,$origin[0]+865,$origin[1]+$y2)
            $label=[int][FindRevealFrame]::ExtendedLabel($bmp,$origin[0]+$ctrl[0],$origin[1]+$ctrl[1])
            $ok=if($reference -lt 0){$extent[2] -ge (-$reference)}elseif($reference -eq 0){$extent[2] -eq 0}else{[Math]::Abs($extent[2]-$reference) -le 1}
            if($ok -and ($longLabel -eq -1 -or $label -eq $longLabel)){
                $bmp.Save((Join-Path $resultDir "$name.png"),[Drawing.Imaging.ImageFormat]::Png)
                "$name left=$($extent[0]) right=$($extent[1]) width=$($extent[2]) extendedLabel=$label" |
                    Add-Content (Join-Path $resultDir 'extent.txt')
                return $extent[2]
            }
        }finally{$bmp.Dispose()}
        Start-Sleep -Milliseconds 50
    }while([DateTime]::UtcNow -lt $deadline)
    $bmp=Capture-Images "$name-failed.png";$bmp.Dispose()
    throw "$name expected $reference extent and label $longLabel; observed $extent and label $label"
}
Key '^{HOME}';Key '^f'
if($FindReveal -eq 'table'){
    PasteFind 'FindAlpha'
    $reference=Measure-FindFrame 'readable-control' 88 168 -20
    Key '{ENTER}';$null=Measure-FindFrame 'forward-final-column' 178 370 $reference
    Key '{ENTER}';$null=Measure-FindFrame 'wrap-to-first' 88 168 $reference
    Key '+{ENTER}';$null=Measure-FindFrame 'reverse-final-column' 178 370 $reference
}else{
    PasteFind '**'
    $null=Measure-FindFrame 'hidden' 90 255 0 1
    [NativeSmoke]::Click($mainWindow,337,157);Key '^{HOME}';Key '{DOWN}';Key '{HOME}'
    $null=Measure-FindFrame 'revealed' 90 255 -4 0
    Key '^{HOME}'
    $null=Measure-FindFrame 'hidden-again' 90 255 0 1
}
if((Get-FileHash $note).Hash -cne $before){throw 'Projection-only gesture changed note bytes'}

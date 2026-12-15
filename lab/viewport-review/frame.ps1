Add-Type -ReferencedAssemblies @('System.Drawing.Common','System.Drawing.Primitives','System.Runtime.InteropServices') -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Drawing;
public static class ViewportWitness {
 [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
 [DllImport("user32.dll")] static extern void mouse_event(uint flags,int x,int y,int data,UIntPtr extra);
 public static void Detent(){mouse_event(0x800,0,0,120,UIntPtr.Zero);}
 public static void Down(){mouse_event(0x800,0,0,-120,UIntPtr.Zero);}
 // Marker alone extends across this band. Exclude top chrome and bottom status.
 public static int Marker(Bitmap bmp,int left,int top,int bottom){
        int start=-1,end=-1;
        for(int y=top;y<bottom;y++){
            int n=0;
            for(int x=left+510;x<left+562;x++){
                var c=bmp.GetPixel(x,y);
                if(c.R>125&&c.G>125&&c.B>125)n++;
            }
            if(n>=4){if(start<0) start=y; end=y;}
        }
        if(start<0||end-start<7||end-start>20)return -1;
        return start;
 }
}
'@
function Read-RowInk([int]$x,[int]$y,[int]$end,[string]$path){
    $bmp=[Drawing.Bitmap]::new(680,$end+1)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try{
       $g.CopyFromScreen(0,0,0,0,$bmp.Size)
       if($path){$bmp.Save($path,[Drawing.Imaging.ImageFormat]::Png)}
       return [ViewportWitness]::Marker($bmp,$x,$y,$end)
    }finally{$g.Dispose();$bmp.Dispose()}
}
function Measure-Row([string]$tag,[bool]$small){
    $h=$app.MainWindowHandle
    $origin=[NativeSmoke]::ScreenPoint($h,0,0)
    $dpi=[ViewportWitness]::GetDpiForWindow($h)
    if($dpi -ne 96 -or [Windows.Forms.Screen]::PrimaryScreen.Bounds.Width -ne 1024){throw "Unqualified screen for $tag"}
    $left=$origin[0]
    $top=$origin[1]+83
    $bottom=if($small){600}else{704}
    Wait-Until {(Read-RowInk $left $top $bottom '') -ge 0} "visible marker $tag"
    $first=Read-RowInk $left $top $bottom "$results/$tag-first.png"
    Start-Sleep -Milliseconds 250
    $second=Read-RowInk $left $top $bottom "$results/$tag-last.png"
    Frame $tag
    Event frame @{pid=$app.Id;tag=$tag;origin=$origin;top=$top;bottom=$bottom;dpi=$dpi;marker=@($first,$second);time_ms=$clock.Elapsed.TotalMilliseconds;session=Current}
    if($first -lt 0 -or $second -ne $first){throw "Unsettled marker at $tag"}
    return $first
}
function Place-Witness([string]$tag,[bool]$small){
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(23,23)
    Key '^{END}'
    Require-Offset 'Alpha.md' ([Text.Encoding]::UTF8.GetByteCount($alpha))
    Frame "$tag-end"
    Key '{UP 10}'
    Key '{HOME}'
    Require-Offset 'Alpha.md' $offset
    $placed=Measure-Row "$tag-home" $small
    $prev=((Current).carets[0].view|ConvertTo-Json -Compress)
    if($role -eq 'C' -and !(Current).carets[0].view){throw "No initial viewport ($tag)"}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(628,320)
    [ViewportWitness]::Detent()
    if($role -eq 'C'){
        Wait-Until {$v=(Current).carets[0].view; $v -and ($v|ConvertTo-Json -Compress) -cne $prev} 'new committed viewport at same caret'
    }else{
        $origin=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,0,0)
        Wait-Until {(Read-RowInk $origin[0] ($origin[1]+83) 704 '') -gt $placed+10} 'visible wheel movement'
    }
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(23,23)
    $saved=Measure-Row "$tag-wheel" $small
    Require-Offset 'Alpha.md' $offset
    if($saved -le $placed+10){throw 'detent not demonstrated'}
    Finish
    Validate-Notes
    $savedSession=Current
    if($savedSession.carets[0].offset -ne $offset -or $savedSession.active -ne 0){throw 'saved offset or active tab'}
    if($role -eq 'C' -and !$savedSession.carets[0].view){throw 'opaque anchor omitted on close'}
    $exact=(Get-FileHash $session).Hash
    Event deliberate @{tag=$tag;home=$placed;wheel=$saved;hash=$exact;state=$savedSession}
    Launch
    Visible 1
    $expected=if($small){'Fallback'}else{'Restored'}
    if($role -eq 'C'){Wait-Until {(Log-Text) -match "workspace viewport $expected\b"} "$expected viewport outcome"}
    $again=Measure-Row "$tag-restart" $false
    if((Get-FileHash $session).Hash -ne $exact){throw 'restart rewrote preimage before interaction'}
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '+{END}'
    Key '^c'
    Wait-Until {Test-ClipboardText $marker} 'exact marker after unseeded restart'
    $result=@{tag=$tag;home=$placed;wheel=$saved;restart=$again;copied=[Windows.Forms.Clipboard]::GetText();state=Current}
    Event compared $result
    Key '{HOME}'
    if($role -eq 'C' -and !$small -and [math]::Abs($saved-$again) -gt 2){throw 'vertical restoration failed'}
    return $result
}
$roles=@('M','C')
foreach($r in $roles){
    $role=$r
    Seed $r $r
    Launch
    $measurement=Place-Witness $r $false
    if($r -eq 'M'){
        if([math]::Abs($measurement.wheel-$measurement.restart) -lt 20){throw 'baseline did not discriminate viewport from caret'}
        $original=$measurement
    }else{
        if([math]::Abs($measurement.wheel-$original.wheel) -gt 2){throw 'initial placements differed'}
        [void][F4Window]::MoveWindow($app.MainWindowHandle,0,0,830,664,$true)
        Start-Sleep -Milliseconds 500
        $sm=Place-Witness 'narrow' $true
        if([math]::Abs($sm.restart-$original.restart) -gt 2){throw 'fallback differs from v4 caret position'}
    }
    Finish
    Validate-Notes
}

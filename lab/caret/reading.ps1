# Freeze a frame oracle outside the product. The witness is the only long
# plain row. The second oracle compares all visible ink in an offline pass.
Add-Type -ReferencedAssemblies @('System.Drawing.Common','System.Drawing.Primitives','System.Runtime.InteropServices') -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class ReadRow {
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
    [StructLayout(LayoutKind.Sequential)] public struct R{public int x,y,r,b;}
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr w,out R rect);
    public static int[] Size(IntPtr w){GetClientRect(w,out var r);return new[]{r.r,r.b};}
    [DllImport("user32.dll")] static extern void mouse_event(uint flags,int x,int y,int data,UIntPtr extra);
    public static void Scroll(int d){mouse_event(0x800,0,0,d,UIntPtr.Zero);}
    public static int Find(Bitmap b,int h){
        int first=-1,last=-1;
        {
            for(int j=0;j<h;j++){
                int n=0;
                for(int i=0;i<92;i++){
                    var c=b.GetPixel(i,j);
                    if(c.R>=125&&c.G>=125&&c.B>=125)n++;
                }
                if(n>=8){if(first<0)first=j;last=j;}
            }
        }
        return last-first>=7 && last-first<22?first:-1;
    }
}
'@
function Bounds-Reading {
    $script:origin=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,0,0)
    $script:dims=[ReadRow]::Size($app.MainWindowHandle)
    $script:left=[int]$origin[0]+516
    $script:top=[math]::Max(0,[int]$origin[1]+83)
    $script:height=[math]::Min([Windows.Forms.Screen]::PrimaryScreen.Bounds.Height-1,([int]$origin[1]+$dims[1]-29))-$top
    if([ReadRow]::GetDpiForWindow($app.MainWindowHandle) -ne 96 -or $height -lt 235){throw 'unsupported placement'}
    Event 'viewport-client' @{pid=$app.Id;tag=$label;origin=$origin;size=$dims;crop=@($left,$top,$height)}
}
function Marker {
    $bmp=[Drawing.Bitmap]::new(92,$height)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try{
       $g.CopyFromScreen($left,$top,0,0,$bmp.Size)
       return [ReadRow]::Find($bmp,$height)
    }finally{$g.Dispose();$bmp.Dispose()}
}
function Away {[Windows.Forms.Cursor]::Position=[Drawing.Point]::new(54,58)}
function Wheel($step){
   [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(410,309)
   [ReadRow]::Scroll($step)
}
function Check-Viewport($tag) {
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $y=Marker
    Start-Sleep -Milliseconds 180
    $again=Marker
    Frame $tag
    Event 'row' @{pid=$app.Id;tag=$tag;row=$y;again=$again;stamp_ms=$clock.Elapsed.TotalMilliseconds}
    if($y -lt 0 -or $y -ne $again){throw "no stable marker $tag"}
    return $y
}
function Stat-Idle($tag){
   $app.Refresh()
   Event 'idle' @{tag=$tag;pid=$app.Id;handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;cpu_ms=$app.TotalProcessorTime.TotalMilliseconds;user=[B08Read]::GetGuiResources($app.Handle,1);gdi=[B08Read]::GetGuiResources($app.Handle,0)}
}
Add-Type 'using System; using System.Runtime.InteropServices;public class B08Read{ [DllImport("user32.dll")] public static extern int GetGuiResources(IntPtr h,int id); }'
if($Case -eq 'reading'){
    foreach($label in 'aV','bC','cC','dV'){
        $role=$label.Substring(1)
        $depth=if($label -in 'aV','bC'){54}else{121}
        $lines=@(0..165|ForEach-Object {"Line {0:000}  {1}" -f $_,($_*7919)})
        $lines[$depth]="Q$depth READ THIS ROW MMMMMMMMMMMMMMMMMMMM"
        $alpha=$lines -join "`r`n"
        $pos=[Text.Encoding]::UTF8.GetByteCount($alpha.Substring(0,$alpha.IndexOf("Q$depth")))
        Seed $role $label
        Launch
        Bounds-Reading
        Away
        Key '^{HOME}';Key "{DOWN $depth}";Key '{HOME}'
        Require-Offset 'Alpha.md' $pos
        $reference=Check-Viewport "$label-base"
        $dy=if($reference -gt $height/2){-120}else{120}
        $w=[Diagnostics.Stopwatch]::StartNew()
        Wheel $dy
        Wait-Until {$m=Marker; $m -gt 0 -and [math]::Abs($m-$reference) -gt 10} 'detent moved the painted row'
        $motion=$w.Elapsed.TotalMilliseconds
        Away
        Start-Sleep -Milliseconds 820
        $reference=Check-Viewport "$label-saved"
        Require-Offset 'Alpha.md' $pos
        Finish
        Validate-Notes
        $exact=(Get-FileHash $session).Hash
        $saved=Current
        $record=$saved.carets[0]
        if($record.offset -ne $pos -or ($role -eq 'C' -and !$record.view)){throw 'missing viewport'}
        $w.Restart()
        Restart
        $visibleWindow=$w.Elapsed.TotalMilliseconds
        Bounds-Reading
        Wait-Until {(Marker) -ge 0} 'presented reading marker'
        $first=$w.Elapsed.TotalMilliseconds
        Visible 1
        $seen=$w.Elapsed.TotalMilliseconds
        $last=-1;$stable=0
        do{
            $row=Marker
            if($row -eq $last -and $row -ge 0){$stable++}else{$stable=0}
            $last=$row
            Start-Sleep -Milliseconds 35
        }until($stable -ge 3 -or $w.Elapsed.TotalSeconds -gt 15)
        $settled=$w.Elapsed.TotalMilliseconds
        if($stable -lt 3){throw 'no convergence'}
        $again=Check-Viewport "$label-restart"
        if($again -ne $last -or (Get-FileHash $session).Hash -cne $exact){throw 'post-settle drift or publication'}
        Event 'restart-view' @{label=$label;role=$role;offset=$pos;depth=$depth;initial=$reference;restart=$again;wheel_ms=$motion;window_ms=$visibleWindow;first_marker_ms=$first;visible_log_ms=$seen;settled_ms=$settled;record=$record;status=([regex]::Matches([string](Log-Text),'workspace viewport (\w+)')|ForEach-Object Value)}
        if($role -eq 'C' -and ((Log-Text) -notmatch 'workspace viewport Restored\b' -or [math]::Abs($again-$reference) -gt 2)){throw 'viewport missed'}
        Word 'Q'
        Start-Sleep -Milliseconds 950
        Stat-Idle "$label-before"
        $meter=[Writes]::new([IO.Path]::GetFullPath($session))
        try{
            $w.Restart()
            $samples=@()
            for($i=0;$i -lt 16;$i++){
                $old=Marker
                if($old -lt 0){throw 'marker missing during motion'}
                $step=if($old -gt $height/2){-120}else{120}
                $timer=[Diagnostics.Stopwatch]::StartNew()
                Wheel $step
                Wait-Until {$m=Marker; $m -ge 0 -and [math]::Abs($m-$old) -gt 10} 'wheel presented'
                $samples+=$timer.Elapsed.TotalMilliseconds
            }
            $elapsed=$w.Elapsed.TotalMilliseconds
            Away
            Start-Sleep -Milliseconds 925
            Event 'scroll' @{label=$label;total_ms=$elapsed;wheel_to_ink_ms=$samples;writes=$meter.Count;lost=$meter.Lost}
            if($meter.Lost -or $meter.Count -gt (1+[math]::Floor($elapsed/2000))){throw 'unbounded or lost publications'}
        }finally{$meter.Dispose()}
        $timer=[Diagnostics.Stopwatch]::StartNew()
        foreach($c in 'abcdefghijklmnopqrst'.ToCharArray()){Key "$c";Start-Sleep -Milliseconds 22}
        $dispatch=$timer.Elapsed.TotalMilliseconds
        Key '+{HOME}'
        [Windows.Forms.Clipboard]::SetText('sentinel')
        Key '^c'
        Wait-Until {Test-ClipboardText 'abcdefghijklmnopqrst'} 'typed bytes'
        $copied=$timer.Elapsed.TotalMilliseconds
        Event 'typing' @{label=$label;dispatch_ms=$dispatch;through_verified_copy_ms=$copied}
        Key '{DELETE}'; Key '^s'
        Wait-Until {([IO.File]::ReadAllText("$va/Alpha.md")) -ceq $alpha} 'exact original after deleting the test prefix'
        Require-Offset 'Alpha.md' $pos
        Start-Sleep -Milliseconds 1500
        Stat-Idle "$label-after"
        if($role -eq 'C'){
            $current=Marker
            $direction=if($current -gt $reference){-120}else{120}
            if($current -lt 0){throw 'post-edit marker offscreen'}
            if([math]::Abs($current-$reference) -lt 20){
                if($current -gt $height/2){$direction=-120}else{$direction=120}
                Wheel $direction
                Wait-Until {$newY=Marker; $newY -gt 0 -and [math]::Abs($current-$newY) -gt 20} 'second reading position'
            }
            Away;Start-Sleep -Milliseconds 920
            $second=Check-Viewport "$label-lazy-saved"
            if([math]::Abs($second-$reference) -le 10){throw 'lack of separation'}
            Require-Offset 'Alpha.md' $pos
            Open-Tab 1;Finish
            Launch
            if((Current).active -ne 1 -or (Log-Text) -match 'workspace viewport Restored'){throw 'eager activation'}
            Open-Tab 0; Visible 1
            Away; Bounds-Reading
            # A layout receipt can precede the presented frame. Apply the same
            # 3-comparison stabilization predicate as at startup before scoring.
            $samples=@()
            $settle=[Diagnostics.Stopwatch]::StartNew()
            $last=-1;$stable=0
            do{
                $row=Marker
                $samples+=@{ms=$settle.Elapsed.TotalMilliseconds;y=$row}
                if($row -eq $last -and $row -ge 0){$stable++}else{$stable=0}
                $last=$row
                Start-Sleep -Milliseconds 35
            }until($stable -ge 3 -or $settle.Elapsed.TotalSeconds -gt 15)
            Event 'lazy-present' @{label=$label;frames=$samples}
            if($stable -lt 3){throw 'lazy presentation failed to stabilize'}
            $actual=Check-Viewport "$label-lazy-restored"
            if($actual -ne $last){throw 'lazy post-settle drift'}
            Event 'lazy-restart' @{label=$label;offset=$pos;first=$reference;second=$second;restart=$actual;record=(Current).carets}
            if([math]::Abs($actual-$second) -gt 2 -or (Log-Text) -notmatch 'workspace viewport Restored'){throw 'lazy restoration missed'}
            Word 'Q'
        }
        Finish
        Validate-Notes
    }
}

if($Case -eq 'scenes'){
    foreach($label in 'wrapped','mixed','media'){
        $prefix=("Section 東京 迷路`r`n" * 75)
        $mixed="# Header`r`n`r`n**folded** [link](Beta.md) e$([char]0x301) שלום 🌍`r`n`r`n``````rust`r`nlet a = 0;`r`n```````r`n`r`n| File | Detail |`r`n| --- | --- |`r`n| tab | 東京 |`r`n`r`n"
        $prefix+=switch($label){
            'wrapped'{('word é right 東京 ' * 188)+"`r`n"}
            'mixed'{$mixed*4}
            'media'{("![map](z.png)`r`n`r`nShort text line`r`n`r`n"*6)}
        }
        $alpha=$prefix+"Z last marker"+("`r`nEnd 👩‍💻"*8)
        $pos=[Text.Encoding]::UTF8.GetByteCount($prefix)
        Seed C $label
        if($label -eq 'media'){
            $b=[Drawing.Bitmap]::new(410,92)
            $g=[Drawing.Graphics]::FromImage($b)
            $g.Clear([Drawing.Color]::Purple)
            $b.Save("$va/z.png",[Drawing.Imaging.ImageFormat]::Png)
            $g.Dispose();$b.Dispose()
        }
        Launch;Away;Bounds-Reading
        Key '^{END}';Require-Offset 'Alpha.md' ([Text.Encoding]::UTF8.GetByteCount($alpha))
        Start-Sleep -Milliseconds 700
        Key '{UP 8}';Key '{HOME}';Require-Offset 'Alpha.md' $pos
        Start-Sleep -Milliseconds 920
        Frame "$label-source"
        Finish;Validate-Notes
        $c=(Current).carets[0]
        if($c.offset -ne $pos){throw 'source marker offset'}
        Launch;Visible 1
        Start-Sleep -Milliseconds 900
        Frame "$label-restart"
        $outcome=if((Log-Text) -match 'workspace viewport (\w+)'){$Matches[1]}else{'NoAnchor'}
        Event 'scene' @{tag=$label;offset=$pos;record=$c;outcome=$outcome}
        if(($outcome -eq 'NoAnchor' -and $c.view) -or ($outcome -eq 'Restored' -and !$c.view)){throw 'misclassified reveal'}
        if($label -eq 'wrapped' -and $outcome -ne 'Restored'){throw 'wrapped placement missing'}
        Word 'Z'
        Finish;Validate-Notes
    }
}

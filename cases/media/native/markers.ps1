# Match large, solid areas of known fixture colors. Keep all full client
# captures, times and counts, including failed attempts. Ignore low 3 bits
# (each reference channel is centered in its 8-level bin).
$colors=@('EC1C34','14C474','145CEC','F4AC14','AC34E4','0CCCE4','EC4494','94DC2C','7C74EC')
[int[]]$probes=@($colors | ForEach-Object {[Convert]::ToInt32($_,16)})
Add-Type @'
public static class MediaProbe {
 public static int[] Counts(int[] pixels,int[] probes) {
    var counts=new int[probes.Length];
    for(int n=0;n<pixels.Length;n++) {
      int c=pixels[n]&0xf8f8f8;
      for(int i=0;i<probes.Length;i++)
        if(c==(probes[i]&0xf8f8f8)) counts[i]++;
    }
    return counts;
 }
}
'@
function Read-MediaFrame([string]$name,$watch) {
    Assert-Focus
    $b=Get-ClientBounds $hwnd
    $bmp=[Drawing.Bitmap]::new($b.Width,$b.Height)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try {
        $time=$watch.Elapsed.TotalMilliseconds
        $g.CopyFromScreen($b.Location,[Drawing.Point]::Empty,$bmp.Size)
        Assert-Focus
        $bmp.Save("$out/$name.png",[Drawing.Imaging.ImageFormat]::Png)
        $rect=[Drawing.Rectangle]::new(0,0,$b.Width,$b.Height)
        $data=$bmp.LockBits($rect,[Drawing.Imaging.ImageLockMode]::ReadOnly,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            if ($data.Stride -ne $b.Width*4) {throw 'Unexpected pixel stride'}
            $pixels=[int[]]::new($b.Width*$b.Height)
            [Runtime.InteropServices.Marshal]::Copy($data.Scan0,$pixels,0,$pixels.Length)
            $counts=[MediaProbe]::Counts($pixels,$probes)
        } finally {$bmp.UnlockBits($data)}
        $entry=[ordered]@{
            file="$name.png";sha256=(Get-FileHash -LiteralPath "$out/$name.png").Hash
            pid=$proc.Id;hwnd=$hwnd.ToInt64();width=$b.Width;height=$b.Height
            time_ms=$time;counts=$counts
        }
        Write-Observation 'sample' $entry
        return $entry
    } finally { $g.Dispose(); $bmp.Dispose() }
}

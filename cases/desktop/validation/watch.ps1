# One original controller run. The separate sampler never waits for a text
# color, changes focus or feeds frames to the score. Preserve every sample.
$ErrorActionPreference='Stop'
$Expected=(Get-Content 'authentication/archive.json' -Raw | ConvertFrom-Json).exe
$dir=(New-Item -ItemType Directory -Force results/passive).FullName
$observer=Start-Job -ArgumentList $dir,$Expected,$env:RUNNER_TEMP -ScriptBlock {
    param($dest,$hash,$sandbox)
    $ErrorActionPreference='Stop'
    Add-Type -AssemblyName System.Drawing
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Passive {
    [StructLayout(LayoutKind.Sequential)] public struct Point {public int x,y;}
    [StructLayout(LayoutKind.Sequential)] public struct Box {public int l,t,r,b;}
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Box r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref Point p);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
}
'@
    function Observe([IntPtr] $h) {
        [uint32]$owner=0
        $pos=[Passive+Point]::new()
        $box=[Passive+Box]::new()
        $tid=[Passive]::GetWindowThreadProcessId($h,[ref]$owner)
        $valid=[Passive]::GetClientRect($h,[ref]$box) -and [Passive]::ClientToScreen($h,[ref]$pos)
        return [ordered]@{
            stamp=[Diagnostics.Stopwatch]::GetTimestamp();utc=[DateTime]::UtcNow.ToString('O')
            foreground=[Passive]::GetForegroundWindow().ToInt64();hwnd=$h.ToInt64()
            pid=$owner;tid=$tid;dpi=[Passive]::GetDpiForWindow($h);valid=$valid
            x=$pos.x;y=$pos.y;w=$box.r;h=$box.b
        }
    }
    $known=@{}
    $until=[DateTime]::UtcNow.AddSeconds(150)
    $n=0
    [IO.File]::WriteAllText("$dest/ready.txt",[string][Diagnostics.Stopwatch]::Frequency)
    while(!(Test-Path "$dest/stop.txt") -and [DateTime]::UtcNow -lt $until -and $n -lt 400) {
        Start-Sleep -Milliseconds 110
        $hw=[Passive]::GetForegroundWindow()
        if ($hw -eq [IntPtr]::Zero) {continue}
        $s=Observe $hw
        if (!$s.valid -or !$s.pid -or $s.w -ne 1024 -or $s.h -ne 720 -or $s.x -ne 0 -or $s.y -ne 0) {continue}
        $key=[string]$s.pid
        if(!$known.ContainsKey($key)) {
            $p=Get-Process -Id $s.pid -ErrorAction SilentlyContinue
            if (!$p -or $p.ProcessName -ine 'nxmd' -or $p.MainWindowHandle -ne $hw) {continue}
            $path=$p.MainModule.FileName
            if (!$path.StartsWith("$sandbox\",[StringComparison]::OrdinalIgnoreCase) -or
                !$path.EndsWith('\app\nxmd.exe',[StringComparison]::OrdinalIgnoreCase) -or
                (Get-FileHash -LiteralPath $path).Hash -ne $hash) {throw 'Unexpected passive target'}
            $known[$key]=$hw
        }
        if ($known[$key] -ne $hw) {continue}
        $img=[Drawing.Bitmap]::new(241,610)
        $g=[Drawing.Graphics]::FromImage($img)
        try {
            $pre=Observe $hw
            if (!$pre.valid -or $pre.hwnd -ne $pre.foreground -or $pre.pid -ne $s.pid -or
                $pre.x -ne 0 -or $pre.y -ne 0 -or $pre.w -ne 1024 -or $pre.h -ne 720) {continue}
            $g.CopyFromScreen([Drawing.Point]::new(320,82),[Drawing.Point]::Empty,$img.Size)
            $post=Observe $hw
            $n++
            $file=('band-{0:D3}.png' -f $n)
            $img.Save("$dest/$file",[Drawing.Imaging.ImageFormat]::Png)
            $row=[ordered]@{pre=$pre;post=$post;file=$file;exe=$hash;sha=(Get-FileHash "$dest/$file").Hash}
            $row|ConvertTo-Json -Compress -Depth 4|Add-Content -LiteralPath "$dest/passive.jsonl" -Encoding utf8NoBOM
        } finally { $g.Dispose();$img.Dispose() }
    }
    if ($known.Count -ne 3 -or $n -ge 400 -or !(Test-Path "$dest/stop.txt")) { throw "Incomplete passive coverage, $n samples, $($known.Count) processes" }
    "Passive $n samples across $($known.Count) cold starts"
}
try {
    $timeout=[DateTime]::UtcNow.AddSeconds(25)
    while (!(Test-Path "$dir/ready.txt")) {
        if ($observer.State -in ('Failed','Completed') -or [DateTime]::UtcNow -gt $timeout) {throw 'Sampler not ready'}
        Start-Sleep -Milliseconds 100
    }
    & ./validation/control.ps1 -Case reading
} finally {
    [IO.File]::WriteAllText("$dir/stop.txt",[DateTime]::UtcNow.ToString('O'))
    if (!(Wait-Job $observer -Timeout 10)) {Stop-Job $observer;throw 'Sampler did not exit'}
    Receive-Job $observer
    if ($observer.State -ne 'Completed') {throw 'Sampler failed'}
    Remove-Job $observer
}

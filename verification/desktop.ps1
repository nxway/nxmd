# Based on the S5.2 IA, rejected-close and v5 reading drivers. Single interactive
# hosted runner, foreground-owned input only. Capture only NXMD window clients.
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class S5Gui {
 [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
 public struct Point {public int x,y;}
 public struct Rect {public int l,t,r,b;}
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w,int how);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w,uint m,IntPtr wp,IntPtr lp);
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w,int x,int y,int width,int height,bool repaint);
 [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out Rect r);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref Point p);
 [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,int data,UIntPtr extra);
 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr h, uint kind);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr hwnd,StringBuilder result,int n);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,StringBuilder p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr p);
 delegate bool Visitor(IntPtr h,IntPtr u);
 [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent,Visitor cb,IntPtr arg);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder name,int n);
 public static uint Owner(IntPtr h){uint pid; GetWindowThreadProcessId(h,out pid);return pid;}
 public static string Title(IntPtr h){var s=new StringBuilder(256);GetWindowText(h,s,256);return s.ToString();}
 public static IntPtr Button(IntPtr dialog, string label){
    var match=IntPtr.Zero;
    EnumChildWindows(dialog,(h,u)=>{
        var kind=new StringBuilder(128);
        GetClassName(h,kind,kind.Capacity);
        if(string.Equals(kind.ToString(),"Button",StringComparison.OrdinalIgnoreCase)){
            var b=new StringBuilder(512);
            SendMessage(h,13,(IntPtr)512,b);
            if(b.ToString().Replace("&","")==label){match=h;return false;}
        }
        return true;
    },IntPtr.Zero);
    return match;
 }
}
'@
[void][S5Gui]::SetThreadDpiAwarenessContext([IntPtr](-4))
$screen=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$width=[Math]::Min(1100,$screen.Width-10)
$height=[Math]::Min(854,$screen.Height-10)

function Write-Observation([string]$name,$data) {
    $entry=[ordered]@{time=[DateTime]::UtcNow.ToString('o');control=$case;event=$name;data=$data}
    if($name -in @('startup','latency','idle','monitor','end','sample','failure','census') -and $case -notin 'lifecycle','quiet'){
        Write-Host ('OBS '+($entry|ConvertTo-Json -Compress -Depth 10))
    }
    $entry | ConvertTo-Json -Depth 15 -Compress | Add-Content -LiteralPath "$out/events.jsonl" -Encoding utf8NoBOM
}
function Wait-Check([string]$reason,[scriptblock]$check,[int]$seconds=12) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    while(!(& $check)){
        if ($proc.HasExited){throw "NXMD exited while waiting for $reason ($($proc.ExitCode))"}
        if ($timer.Elapsed.TotalSeconds -gt $seconds){throw "Timed out waiting for $reason"}
        Start-Sleep -Milliseconds 70
    }
}
function Assert-Focus([IntPtr]$handle=$hwnd) {
    if($proc.HasExited -or !$handle -or [S5Gui]::GetForegroundWindow() -ne $handle -or [S5Gui]::Owner($handle) -ne $proc.Id){
        throw "Expected NXMD foreground $handle for PID $($proc.Id)"
    }
}
function Set-NativeFocus([IntPtr]$handle) {
    if (![S5Gui]::IsWindowVisible($handle) -or [S5Gui]::Owner($handle) -ne $proc.Id){throw 'Wrong focus target'}
    [void][S5Gui]::SetForegroundWindow($handle)
    Wait-Check "foreground $handle" { [S5Gui]::GetForegroundWindow() -eq $handle }
    Start-Sleep -Milliseconds 180
}
function Get-ClientBounds([IntPtr]$handle) {
    $rect=[S5Gui+Rect]::new()
    $point=[S5Gui+Point]::new()
    if (![S5Gui]::GetClientRect($handle,[ref]$rect) -or ![S5Gui]::ClientToScreen($handle,[ref]$point)){throw 'Invalid client geometry'}
    if ([S5Gui]::GetDpiForWindow($handle) -ne 96){throw 'These pointer controls require the hosted 96 DPI desktop'}
    $area=[Drawing.Rectangle]::new($point.x,$point.y,$rect.r,$rect.b)
    if (!$screen.Contains($area)){throw "Client beyond working area $area"}
    return $area
}
function Move-Aside {
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($screen.Right-2,$screen.Bottom-2)
}
function Set-WindowSize([int]$w=$width,[int]$h=$height) {
    Move-Aside
    if(![S5Gui]::MoveWindow($hwnd,$screen.Left+3,$screen.Top+3,$w,$h,$true)){throw 'Failed to place app'}
    Start-Sleep -Milliseconds 760
    $script:client=Get-ClientBounds $hwnd
    Write-Observation 'client' @{x=$client.X;y=$client.Y;width=$client.Width;height=$client.Height}
    if($w -eq $width -and ($client.Width -lt 864 -or $client.Height -lt 604)){throw 'Small desktop'}
}
function Send-Close([IntPtr]$handle=$hwnd) {
    if([S5Gui]::Owner($handle) -ne $proc.Id -or ![S5Gui]::PostMessage($handle,16,[IntPtr]::Zero,[IntPtr]::Zero)){throw "WM_CLOSE $handle"}
    Write-Observation 'close' $handle.ToInt64()
}
function Confirm-Exit {
    if(!$proc.WaitForExit(15000) -or $proc.ExitCode -ne 0){throw 'NXMD did not exit cleanly'}
    Write-Observation 'exit' @{pid=$proc.Id;code=$proc.ExitCode}
    if ((Get-FileHash -LiteralPath $binary).Hash -ne $ExpectedHash){throw 'Executable changed'}
}
function Stop-NativeApp {
    Send-Close
    Confirm-Exit
}
function Save-Frame([string]$name,[IntPtr]$handle=$hwnd) {
    Start-Sleep -Milliseconds 440
    Assert-Focus $handle
    $bounds=Get-ClientBounds $handle
    $img=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $g=[Drawing.Graphics]::FromImage($img)
    try{
        $g.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$img.Size)
        Assert-Focus $handle
        $img.Save("$out/$name.png",[Drawing.Imaging.ImageFormat]::Png)
        # Keep the first frame even if the client has not painted.
        $colors=[Collections.Generic.HashSet[int]]::new()
        for ($i=4; $i -lt $img.Width; $i+=29) {
            for ($j=4; $j -lt $img.Height; $j+=23) {
                [void]$colors.Add($img.GetPixel($i,$j).ToArgb())
            }
        }
        $proc.Refresh()
        Write-Observation 'frame' ([ordered]@{
            file="$name.png";sha256=(Get-FileHash "$out/$name.png").Hash;sampled_colors=$colors.Count
            pid=$proc.Id;hwnd=$handle.ToInt64();width=$img.Width;height=$img.Height;dpi=[S5Gui]::GetDpiForWindow($handle)
            handles=$proc.HandleCount;threads=$proc.Threads.Count;gdi=[S5Gui]::GetGuiResources($proc.Handle,0)
            user=[S5Gui]::GetGuiResources($proc.Handle,1);private=$proc.PrivateMemorySize64;working_set=$proc.WorkingSet64
        })
        if ($colors.Count -lt 2){throw "Uniform client capture $name"}
    } finally { $g.Dispose(); $img.Dispose() }
}
function Send-Keys([string]$keys) {
    Assert-Focus
    [Windows.Forms.SendKeys]::SendWait($keys)
    Start-Sleep -Milliseconds 170
    Write-Observation 'key' $keys
}
function Invoke-Click([int]$x,[int]$y) {
    Assert-Focus
    if (!$client.Contains($x,$y)){throw 'Pointer outside client'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x,$y)
    Start-Sleep -Milliseconds 70
    Assert-Focus
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
    [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 145
    # Leaving the client in a single jump can retain the previous GPUI hover.
    # Let the app observe a neutral point in the status bar before sampling.
    if ([S5Gui]::GetForegroundWindow() -eq $hwnd) {
        [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($client.X+6,$client.Bottom-12)
    } else {
        Move-Aside
    }
    Write-Observation 'pointer' @{clientX=$x-$client.X;clientY=$y-$client.Y}
}
function Set-FieldText([string]$value) {
    Assert-Focus
    [Windows.Forms.Clipboard]::SetText($value)
    Send-Keys '^a'
    Send-Keys '^v'
}
function Get-Selection {
    Assert-Focus
    $sentinel=[Guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    Send-Keys '^c'
    Wait-Check 'clipboard publication' { [Windows.Forms.Clipboard]::ContainsText() -and [Windows.Forms.Clipboard]::GetText() -cne $sentinel } 4
    $result=[Windows.Forms.Clipboard]::GetText()
    Write-Observation 'copied' $result
    return $result
}

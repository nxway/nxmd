# The exact packaged GPUI application exposes history commit through its Forward action.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class EofWindow {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int l,t,r,b; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int ht,bool paint);
    public static void Size(IntPtr h,int w,int ht) {
        GetClientRect(h,out var client); GetWindowRect(h,out var outer);
        MoveWindow(h,16,16,w+outer.r-outer.l-client.r,ht+outer.b-outer.t-client.b,true);
    }
    public static int[] Client(IntPtr h) { GetClientRect(h,out var r); return new[]{r.r,r.b}; }
}
'@
function EofKey([string]$key) { [Windows.Forms.SendKeys]::SendWait($key) }
function EofPath {
    $s=(Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
    if($s.tabs.Count){return $s.tabs[$s.active]}
}
function EofShot([string]$name) {
    $shot=Capture-Images ("$name.png")
    $shot.Dispose()
}
$scale=[EofWindow]::GetDpiForWindow($mainWindow)/96.0
[EofWindow]::Size($mainWindow,[int](780*$scale),[int](360*$scale))
Start-Sleep -Seconds 2
Wait-SmokeForeground $mainWindow
$report=[ordered]@{
 fixture=$before; executable=(Get-FileHash $exe).Hash
 dpi=[EofWindow]::GetDpiForWindow($mainWindow)
 client=[EofWindow]::Client($mainWindow); origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
 originalSourceBytes=(Get-Item $note).Length
}
$report | ConvertTo-Json | Set-Content (Join-Path $resultDir 'observed.json')
EofKey '^{END}';Start-Sleep -Seconds 3;EofShot 'direct-end'
# Send exactly one departure (a different explorer row), a single Back, then a single Forward.
Open-EditorFixture 1 'Target.md'
Wait-ImageCondition { (EofPath) -ceq 'Target.md' } 'Target did not open'
Start-Sleep -Milliseconds 500
EofKey '^%{LEFT}'
Wait-ImageCondition { (EofPath) -ceq 'Smoke.md' } 'Back did not reopen source tab'
Start-Sleep -Seconds 4
EofShot 'history-end'
# Copy from the actual caret to SOF. The complete byte stream proves the initial offset.
EofKey '^+{HOME}'
[Windows.Forms.Clipboard]::SetText('sentinel')
EofKey '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -cne 'sentinel' } 'Endpoint source copy timed out'
$clip=[Windows.Forms.Clipboard]::GetText()
$report.copyAll=($clip -ceq $text)
$report.clipboardBytes=[Text.Encoding]::UTF8.GetByteCount($clip)
$report | ConvertTo-Json | Set-Content (Join-Path $resultDir 'observed.json')
EofKey '^%{RIGHT}'
$watch=[Diagnostics.Stopwatch]::StartNew()
while((EofPath) -cne 'Target.md' -and $watch.Elapsed.TotalSeconds -lt 12){ Assert-Alive; Start-Sleep -Milliseconds 100 }
$report.forwardTarget=EofPath
$report.forwardMillis=$watch.ElapsedMilliseconds
$report.after=(Get-FileHash $note).Hash
$report | ConvertTo-Json | Set-Content (Join-Path $resultDir 'observed.json')
EofShot 'after-forward'
if(!$report.copyAll -or $before -cne $report.after){ throw 'Endpoint or on-disk fixture bytes differed' }
if($report.forwardTarget -cne 'Target.md'){ throw 'History Forward did not reach its sole return target after Back to EOF' }
'PASS' | Set-Content (Join-Path $resultDir 'result.txt')

# Reuse in the real application and in the standalone native probes.
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Foreground {
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr w,uint flag);
 [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr w);
 [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr w);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr w,StringBuilder name,int n);
 public static string Kind(IntPtr w){var b=new StringBuilder(160);GetClassName(w,b,b.Capacity);return b.ToString();}
}
'@
function Confirm-Seed($tag) {
    $observed=Read-Zone $cu $zone $names
    Receipt $tag $observed
    foreach($n in $names){
        $r=$observed.values[$n]
        if($null -eq $vector[$n]){
            if($r.exists -or $null -ne $r.type -or $null -ne $r.unsigned){throw "Expected absent $n at $tag"}
        } elseif(!$r.exists -or $r.type -cne 'DWord' -or $r.unsigned -ne $vector[$n] -or $r.hex -cne ('0x{0:X8}' -f [int]$vector[$n])){
            throw "Preimage mismatch $n at $tag"
        }
    }
}
function Capture-Desktop($key) {
    $bounds=[Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $ctx=[Drawing.Graphics]::FromImage($image)
    try{
        $ctx.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$bounds.Size)
        $image.Save((Join-Path $base "$key.png"),[Drawing.Imaging.ImageFormat]::Png)
    }finally{$ctx.Dispose();$image.Dispose()}
}
function Modal-Keys([string]$key) {
    if([Foreground]::GetForegroundWindow() -ne $modal){throw 'Modal foreground lost'}
    [Windows.Forms.SendKeys]::SendWait($key)
    Start-Sleep -Milliseconds 140
}
function Read-Entry([string]$hotkey) {
    [Windows.Forms.Clipboard]::SetText('NXMD-field-sentinel')
    Modal-Keys $hotkey
    Modal-Keys '^a'
    Modal-Keys '^c'
    return [Windows.Forms.Clipboard]::GetText()
}
function Exercise-Modal([int]$target,[IntPtr]$parentWindow,[string]$folder,[string]$leaf,[bool]$saving,[string]$choice) {
    $clock=[Diagnostics.Stopwatch]::StartNew()
    do{
        Start-Sleep -Milliseconds 55
        $modal=[Foreground]::GetForegroundWindow()
        [uint32]$ownerId=0
        [void][Foreground]::GetWindowThreadProcessId($modal,[ref]$ownerId)
        if($clock.Elapsed.TotalSeconds -gt 15){throw 'Missing foreground dialog'}
    }until($ownerId -eq $target -and [Foreground]::Kind($modal) -eq '#32770')
    Mark-Zone 'visible'
    Start-Sleep -Milliseconds 660
    $actualOwner=[Foreground]::GetWindow($modal,4)
    $enabled=[Foreground]::IsWindowEnabled($actualOwner)
    Receipt 'modal' @{pid=$ownerId;hwnd=$modal.ToInt64();actualOwner=$actualOwner.ToInt64();parent=$parentWindow.ToInt64();enabled=$enabled}
    if($actualOwner -eq [IntPtr]::Zero -or ($parentWindow -ne [IntPtr]::Zero -and $parentWindow -ne $actualOwner) -or $enabled){throw 'Wrong dialog owner or input enabled'}
    Capture-Desktop 'initial'
    Mark-Zone 'beforeFields'
    $suggestion=if($saving){Read-Entry '%n'}else{''}
    $startPath=Read-Entry '^l'
    Receipt 'initialFields' @{address=$startPath;suggestion=$suggestion;desiredFolder=if($saving){$install}else{'Shell default'}}
    [Windows.Forms.Clipboard]::SetText($folder)
    Mark-Zone 'beforeNavigate'
    Modal-Keys '^a'
    Modal-Keys '^v'
    Modal-Keys '{ENTER}'
    Start-Sleep -Milliseconds 800
    Mark-Zone 'afterNavigate'
    $arrived=Read-Entry '^l'
    Receipt 'navigation' @{address=$arrived;requested=$folder}
    if ($arrived -ine $folder){throw "Wrong folder $arrived"}
    Mark-Zone 'beforeFilename'
    [Windows.Forms.Clipboard]::SetText($leaf)
    Modal-Keys '%n'
    Modal-Keys '^a'
    Modal-Keys '^v'
    $typed=Read-Entry '%n'
    Receipt 'filename' @{actual=$typed;requested=$leaf}
    if($typed -cne $leaf){throw 'Wrong filename'}
    Capture-Desktop 'navigated'
    $key=if($choice -eq 'cancel'){'{ESC}'}else{'{ENTER}'}
    Mark-Zone 'beforeDecision'
    Modal-Keys $key
    $clock.Restart()
    while([Foreground]::IsWindow($modal)){
        if($clock.Elapsed.TotalSeconds -gt 9){throw 'Modal did not close'}
        Start-Sleep -Milliseconds 50
    }
    Mark-Zone 'returned'
    if($parentWindow -ne [IntPtr]::Zero){
        while([Foreground]::GetForegroundWindow() -ne $parentWindow -or ![Foreground]::IsWindowEnabled($parentWindow)){
            if($clock.Elapsed.TotalSeconds -gt 10){throw 'Owner did not regain focus'}
            Start-Sleep -Milliseconds 60
        }
    }
    Start-Sleep -Milliseconds 450
    Receipt 'decision' @{choice=$choice;saving=$saving;pid=$ownerId;path=(Join-Path $folder $leaf);baselineField=(!$saving -or ($startPath -ieq $install -and $suggestion -ceq 'NXMD-theme'));initialOK=(!$saving -or ($startPath -ieq $install -and $suggestion -ceq 'NXMD-theme.json'))}
}

# Exercise the packaged executable or the separately built queue observer.
param([switch]$Packaged)
$ErrorActionPreference='Stop'
if($Packaged){
    . "$PSScriptRoot/../f4-lab.ps1"
    . "$PSScriptRoot/../f4-interaction.ps1"
} else {
    . ./scripts/audit/phase-observe/prepare.ps1
    . $lab
    . "$tmp/audit/f4-interaction.ps1"
}
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class NativeText {
    [StructLayout(LayoutKind.Sequential)] struct INPUT {public int type; public UNION u;}
    [StructLayout(LayoutKind.Explicit)] struct UNION {[FieldOffset(0)] public KEY k; [FieldOffset(0)] public MOUSE m;}
    [StructLayout(LayoutKind.Sequential)] struct KEY {public ushort vk,scan; public uint flags,time; public UIntPtr extra;}
    [StructLayout(LayoutKind.Sequential)] struct MOUSE {public int x,y; public uint data,flags,time; public UIntPtr extra;}
    [DllImport("user32.dll",SetLastError=true)] static extern uint SendInput(uint count,INPUT[] inputs,int size);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string name,uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    static void Send(IntPtr target, IList<ushort> keys,bool unicode) {
        if(target==IntPtr.Zero || GetForegroundWindow()!=target) throw new Exception("Target lacks foreground focus");
        var packet=new INPUT[2*keys.Count]; int i=0;
        foreach(var key in keys) {
            var e=new INPUT(); e.type=1;
            if(unicode){e.u.k.scan=key;e.u.k.flags=4;} else e.u.k.vk=key;
            packet[i++]=e; e.u.k.flags|=2; packet[i++]=e;
        }
        if(SendInput((uint)i,packet,Marshal.SizeOf(typeof(INPUT)))!=i) throw new Exception("Incomplete SendInput");
    }
    public static void DeadAcuteE(IntPtr target){Send(target,new ushort[]{0xde,0x45},false);}
    public static void UnicodeText(IntPtr target,string text){Send(target,Array.ConvertAll(text.ToCharArray(),c=>(ushort)c),true);}
}
'@
$v=(New-Item -Type Directory (Join-Path $root 'notes')).FullName
$a=Join-Path $v '00.md'
$b=Join-Path $v '01.md'
[IO.File]::WriteAllText($a,'first')
[IO.File]::WriteAllText($b,'other')
try {
    Open-App $v @('00.md')
    Copy-All 'first'
    $window=$app.MainWindowHandle
    [uint32]$owner=0
    $uiThread=[F4Window]::GetWindowThreadProcessId($window,[ref]$owner)
    $layout=[NativeText]::LoadKeyboardLayout('00020409',0)
    if($layout -eq [IntPtr]::Zero){throw 'US-International layout unavailable'}
    if(![F4Window]::PostMessage($window,0x50,[IntPtr]::Zero,$layout)){throw 'Input language request failed'}
    Wait-Until {[NativeText]::GetKeyboardLayout($uiThread) -eq $layout} 'US-International layout on target'
    [NativeText]::DeadAcuteE($window)
    Wait-Until {(Read-SmokeSnapshot $a) -ceq 'firsté'} 'dead key and base letter'
    [NativeText]::UnicodeText($window,'東京🧩')
    Wait-Until {(Read-SmokeSnapshot $a) -ceq 'firsté東京🧩'} 'UTF-16 packet including surrogate pair'
    Copy-All 'firsté東京🧩'
    Key '^n'
    Wait-Until {
        $h=[NativeSmoke]::Dialog($app.Id)
        $h -ne 0 -and [F4Window]::GetForegroundWindow() -eq $h -and [NativeSmoke]::GetDlgItem($h,1) -ne [IntPtr]::Zero
    } 'native New note dialog has focus'
    $dialog=[NativeSmoke]::Dialog($app.Id)
    Key '^a'
    [NativeText]::UnicodeText($dialog,'候補')
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Key '^a'
    Key '^c'
    Wait-Until {Test-ClipboardText '候補'} 'exact dialog text'
    Key '{ESC}'
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [F4Window]::GetForegroundWindow() -eq $window} 'editor focus restored'
    Copy-All 'firsté東京🧩'
    Click-Row 1 '01.md'
    Copy-All 'other'
    Key 'x'
    Wait-Until {(Read-SmokeSnapshot $b) -ceq 'otherx'} 'new focused editor'
    Key '^z'
    Wait-Until {(Read-SmokeSnapshot $b) -ceq 'other'} 'focused Undo'
    if((Read-SmokeSnapshot $a) -cne 'firsté東京🧩'){throw 'Previous editor changed after blur'}
    Event 'native-text' @{layout=$layout.ToInt64();first=(Get-FileHash $a).Hash;second=(Get-FileHash $b).Hash}
    Close-App
} finally {
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}

$ErrorActionPreference='Stop'
. "$PSScriptRoot/../phase-observe/prepare.ps1"
. $lab
. "$tmp/audit/f4-interaction.ps1"
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class RSQueue {
 [StructLayout(LayoutKind.Sequential)] struct INPUT {public int type;public UNION u;}
 [StructLayout(LayoutKind.Explicit)] struct UNION {[FieldOffset(0)]public KEY k;[FieldOffset(0)]public MOUSE m;}
 [StructLayout(LayoutKind.Sequential)] struct KEY {public ushort vk,scan;public uint flags,time; public UIntPtr extra;}
 [StructLayout(LayoutKind.Sequential)] struct MOUSE {public int x,y;public uint data,flags,time;public UIntPtr extra;}
 [DllImport("user32.dll",SetLastError=true)]static extern uint SendInput(uint count,INPUT[] inputs,int size);
 [DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
 public static void Keys(IntPtr testWindow,int[] keys){
   if(testWindow==IntPtr.Zero || testWindow!=GetForegroundWindow())throw new Exception("Test window not foreground");
   var a=new INPUT[keys.Length];
   for(int i=0;i<keys.Length;i++){a[i].type=1;a[i].u.k.vk=(ushort)Math.Abs(keys[i]);a[i].u.k.flags=(keys[i]<0?2u:0u)|(Math.Abs(keys[i])==37?1u:0u);}
   if(SendInput((uint)a.Length,a,Marshal.SizeOf(typeof(INPUT)))!=a.Length)throw new Exception("Incomplete diagnostic input delivery");
 }
}
'@
$v=(New-Item -Type Directory (Join-Path $root 'notes')).FullName
$text=[IO.File]::ReadAllText((Join-Path (Fixture 250) 'media/size-4096.md'))
$idx=[int[]]@(0)
$text=[regex]::Replace($text,'Use the original dimensions',{param($m) $s='Use row {0:D8} dimensions' -f $idx[0];$idx[0]++;return $s})
$path=Join-Path $v '01.md'
[IO.File]::WriteAllText($path,$text)
if((Get-FileHash $path).Hash -ne '5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5'){throw 'Fixture identity'}
$env:RS_GATE=(New-Item -Type Directory (Join-Path $root 'rendezvous')).FullName
try{
 Open-App $v @('01.md');Copy-All $text
 Wait-Until {(Read-SmokeSnapshot $env:RS_TRACE) -match 'state end .*len=4194304 start=4194304 end=4194304'} 'EOD baseline'
 [Windows.Forms.Clipboard]::SetText('unpublished')
 # The preceding native End and key-ups must have drained for q to be
 # the first key received in the observed foreground-task window.
 Start-Sleep -Seconds 1
 # Keep the existing selection modifier down before translation. Caps+Shift
 # preserves lowercase q, so the byte and selection oracle remain identical.
 $caps=[Windows.Forms.Control]::IsKeyLocked([Windows.Forms.Keys]::CapsLock)
 if(!$caps){[RSQueue]::Keys($app.MainWindowHandle,[int[]]@(20,-20))}
 Wait-Until {[Windows.Forms.Control]::IsKeyLocked([Windows.Forms.Keys]::CapsLock)} 'Caps indicator active'
 [RSQueue]::Keys($app.MainWindowHandle,[int[]]@(16))
 Start-Sleep -Milliseconds 250
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'align'),'1')
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'armed'),'1')
 Wait-Until {(Test-Path (Join-Path $env:RS_GATE 'ready'))} 'one foreground task paused'
 # Ensure the diagnostic foreground task crosses the backend's 10 ms drain threshold.
 Start-Sleep -Milliseconds 35
 Event 'packet-submit' 'q-down';[RSQueue]::Keys($app.MainWindowHandle,[int[]]@(81));Event 'packet-return' 'q-down'
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'sent'),'1')
 Wait-Until {(Test-Path (Join-Path $env:RS_GATE 'translated'))} 'q translated by filtered loop'
 Event 'packet-submit' 'left-down,q-up,left-up,shift-up,ctrl-down,c-down,c-up,ctrl-up'
 [RSQueue]::Keys($app.MainWindowHandle,[int[]]@(37,-81,-37,-16,17,67,-67,-17))
 Event 'packet-return' 'selection and copy'
 [IO.File]::WriteAllText((Join-Path $env:RS_GATE 'commands'),'1')
 Wait-Until {Test-ClipboardText 'q'} 'original exact q oracle after foreground backlog'
 Wait-Until {(Read-SmokeSnapshot $path) -ceq ($text+'q')} 'appended q autosave'
 Key '^z';Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} 'Undo autosave'
}catch{
 Save-FailureEvidence $path 'backlog' $_.Exception.Message
 # Preserve the wrong bytes and clipboard first. Then independently test Undo.
 if((Read-SmokeSnapshot $path) -ceq ($text.Substring(0,$text.Length-1)+'q')){
  Key '^z';Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} 'Undo after wrong-range edit'
  Event 'undo-restored' (Get-FileHash $path).Hash
 }
 throw
}finally{
 if($app -and !$app.HasExited){
  if([F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle){
   [RSQueue]::Keys($app.MainWindowHandle,[int[]]@(-16))
   if($null -ne $caps -and !$caps -and [Windows.Forms.Control]::IsKeyLocked([Windows.Forms.Keys]::CapsLock)){[RSQueue]::Keys($app.MainWindowHandle,[int[]]@(20,-20))}
  }
  $app.Kill();$app.WaitForExit()
 }
 Capture-Lab
}

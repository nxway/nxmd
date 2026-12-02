$ErrorActionPreference='Stop'
# Same verified diagnostic package controls as the other collector.
$driver=[IO.File]::ReadAllText((Resolve-Path "$PSScriptRoot/../diagnostic/decision-native.ps1"))
$start=$driver.IndexOf('$ErrorActionPreference')
$stop=$driver.IndexOf("if("+ '$Mode' +" -eq 'rapid')")
if($stop -le $start){throw 'Diagnostic setup missing'}
# Evaluate the literal prelude from this checked-in diagnostic, then explicitly load the driver.
. ([scriptblock]::Create($driver.Substring($start,$stop-$start).Replace('$PSScriptRoot/..',"$PSScriptRoot/..")))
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
 public static void QSelectCopy(IntPtr testWindow){
   if(testWindow==IntPtr.Zero || testWindow!=GetForegroundWindow())throw new Exception("Test window not foreground");
   int[] keys={81,-81,16,37,-37,-16,17,67,-67,-17};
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
try{
 Open-App $v @('01.md'); Copy-All $text
 foreach($i in 1..4){
  Key '^{END}'; Wait-Until { (Read-SmokeSnapshot $env:RS_TRACE) -match 'state end .*len=4194304 start=4194304 end=4194304' } 'initial End'
  [Windows.Forms.Clipboard]::SetText('unpublished')
  Event 'batch-submit' @{i=$i;keys='q-down/up shift-down left-down/up shift-up ctrl-down c-down/up ctrl-up'}
  [RSQueue]::QSelectCopy($app.MainWindowHandle)
  Wait-Until {Test-ClipboardText 'q'} 'exact q following ordered native batch'
  Wait-Until {(Read-SmokeSnapshot $path) -ceq ($text+'q')} 'exact appended autosave'
  Key '^z'
  Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} 'exact Undo autosave'
  Event 'batch-complete' $i
 }
}catch{Save-FailureEvidence $path 'ordered-batch' $_.Exception.Message;throw}
finally{if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()};Capture-Lab}

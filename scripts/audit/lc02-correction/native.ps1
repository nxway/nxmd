$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class WindowsIA {
 public delegate bool Each(IntPtr h,IntPtr p);
 [DllImport("user32.dll")] static extern bool EnumWindows(Each cb,IntPtr p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h,uint cmd);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h,int id);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 [StructLayout(LayoutKind.Sequential)] struct Info { public int size,flags; public IntPtr active,focus,capture,menu,move,caret;public int l,t,r,b; }
 [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid,ref Info info);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,IntPtr n,StringBuilder text,uint flags,uint ms,out IntPtr count);
 public static string FocusText(IntPtr dialog){
  uint p;var i=new Info();i.size=Marshal.SizeOf(i);if(!GetGUIThreadInfo(GetWindowThreadProcessId(dialog,out p),ref i)||i.focus==IntPtr.Zero)return "";
  var text=new StringBuilder(2048);IntPtr copied;SendMessageTimeout(i.focus,13,(IntPtr)text.Capacity,text,2,200,out copied);return text.ToString();
 }
 [StructLayout(LayoutKind.Sequential)] struct Pt {public int x,y;}
 [StructLayout(LayoutKind.Sequential)] struct Rect {public int left,top,right,bottom;}
 [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Pt pt);
 [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,int which);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int ht,uint flags);
 public static bool FocusTitle(IntPtr h){
  if(GetForegroundWindow()==h)return true;
  Rect r;if(!GetWindowRect(h,out r))return false;
  int y=r.top+15;
  for(int x=r.left+45;x<r.right-110;x+=14){
   var p=new Pt{x=x,y=y};if(GetAncestor(WindowFromPoint(p),2)!=h)continue;
   SetCursorPos(x,y);mouse_event(2,0,0,0,UIntPtr.Zero);mouse_event(4,0,0,0,UIntPtr.Zero);return true;
  }
  return false;
 }
 public static string Windows(int pid) {
  var log=new StringBuilder();EnumWindows((h,arg)=>{uint p;uint t=GetWindowThreadProcessId(h,out p);if(p!=(uint)pid)return true;
    var c=new StringBuilder(160);var s=new StringBuilder(256);GetClassName(h,c,160);GetWindowText(h,s,256);
    log.AppendLine("hwnd="+h+" owner="+GetWindow(h,4)+" thread="+t+" visible="+IsWindowVisible(h)+" class="+c+" title="+s);return true;},IntPtr.Zero);return log.ToString();
 }
 public static IntPtr Find(int pid,string title,IntPtr owner){
  IntPtr result=IntPtr.Zero;
  EnumWindows((h,arg)=>{GetWindowThreadProcessId(h,out var p);if(p!=pid||!IsWindowVisible(h))return true;
   var s=new StringBuilder(160);if(owner==IntPtr.Zero){GetWindowText(h,s,160);if(s.ToString()!=title)return true;}
   else{GetClassName(h,s,160);if(s.ToString()!="#32770"||GetWindow(h,4)!=owner)return true;}
   result=h;return false;},IntPtr.Zero);return result;
 }
}
'@
function Await([scriptblock]$check,[string]$name){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{if(&$check){return};Start-Sleep -Milliseconds 35}while($clock.Elapsed.TotalSeconds -lt 15)
 $screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds
 $bmp=[Drawing.Bitmap]::new($screen.Width,$screen.Height);$g=[Drawing.Graphics]::FromImage($bmp)
 try{$g.CopyFromScreen($screen.Location,[Drawing.Point]::Empty,$screen.Size);$bmp.Save("$PWD/evidence/watchdog.png")}finally{$g.Dispose();$bmp.Dispose()}
 "deadline=$name foreground=$([WindowsIA]::GetForegroundWindow()) parent=$parent child=$child dlgA=$a dlgB=$b" | Set-Content evidence/watchdog.txt
 [WindowsIA]::Windows($app.Id) | Add-Content evidence/watchdog.txt
 throw "15 s watchdog: $name"
}
function Signal([string]$command){
 "$command fg=$([WindowsIA]::GetForegroundWindow())" | Add-Content evidence/driver.txt
 [IO.File]::WriteAllText(($env:LC_COMMAND+'.new'),$command)
 [IO.File]::Move(($env:LC_COMMAND+'.new'),$env:LC_COMMAND)
 Await {!(Test-Path $env:LC_COMMAND)} "received $command"
}
function Focus($hw){
 [void][WindowsIA]::SetForegroundWindow($hw)
 [void][WindowsIA]::FocusTitle($hw)
 Await {[WindowsIA]::GetForegroundWindow() -eq $hw} "focused $hw"
}
function Modal($owner){
 Await {
  $found=[WindowsIA]::Find($app.Id,'',$owner)
  $found -ne 0 -and [WindowsIA]::GetDlgItem($found,1) -ne 0
 } "modal of $owner"
 return [WindowsIA]::Find($app.Id,'',$owner)
}
function Confirm($dlg){
 $btn=[WindowsIA]::GetDlgItem($dlg,1);if(!$btn){throw 'Missing confirmation button'}
 [void][WindowsIA]::PostMessage($btn,0xf5,0,0)
}
function Receipt([string]$exact){
 Await {(Test-Path $env:LC_RECEIPTS) -and $exact -cin (Get-Content $env:LC_RECEIPTS -Encoding utf8)} $exact
}
$env:LC_WORKERS=Join-Path $PWD evidence/workers.txt
$env:LC_COMMAND=Join-Path $env:RUNNER_TEMP lc-command
$env:LC_RECEIPTS=Join-Path $PWD evidence/modal-results.txt
$env:LC_FIXTURE=(New-Item -Type Directory (Join-Path $env:RUNNER_TEMP '窓 Ω picker')).FullName
$file=Join-Path $env:LC_FIXTURE '日付 Ω.md'
[IO.File]::WriteAllText($file,'原文')
$app=Start-Process target/release/examples/native.exe -PassThru
try{
 Await {[WindowsIA]::Find($app.Id,'LC secondary',0) -ne 0} 'secondary window'
 $parent=[WindowsIA]::Find($app.Id,'LC primary',0);$child=[WindowsIA]::Find($app.Id,'LC secondary',0)
 # Leave both owners' title bars accessible to an actual mouse click.
 [void][WindowsIA]::SetWindowPos($parent,0,15,440,440,260,20)
 [void][WindowsIA]::SetWindowPos($child,0,550,440,440,260,20)
 Focus $child;Signal 'queue';$a=Modal $child
 Await {(Test-Path $env:LC_RECEIPTS) -and (Get-Content $env:LC_RECEIPTS) -match '^limit .*too many pending pickers'} 'bounded owner admission'
 Focus $parent;Signal 'file';$b=Modal $parent
 if($a -eq $b -or ![WindowsIA]::IsWindowVisible($a)){throw 'Independent modal windows required'}
 Focus $b
 [Windows.Forms.Clipboard]::SetText($file)
 foreach($key in '%n','^a','^v'){[Windows.Forms.SendKeys]::SendWait($key)}
 Await {[WindowsIA]::FocusText($b) -ceq $file} 'filename field contains requested Unicode path'
 Confirm $b
 Receipt "file $file"
 if(![WindowsIA]::IsWindowVisible($a)){throw 'Sibling dialog lost'}
 Signal 'remove';Await {![WindowsIA]::IsWindowVisible($a) -and ![WindowsIA]::IsWindowVisible($child)} 'close active owner'
 Await {(Get-Content $env:LC_RECEIPTS) -match '^queue .*Err' -and (Get-Content $env:LC_RECEIPTS) -match '^pending .*Err'} 'cancel active and queued requests'
 Focus $parent;Signal 'save';$save=Modal $parent;Confirm $save
 Receipt ('save '+(Join-Path $env:LC_FIXTURE '新しい Ω.md'))
 Await {[WindowsIA]::GetForegroundWindow() -eq $parent} 'focus after save'
 Signal 'folder';$folder=Modal $parent;Focus $folder;[Windows.Forms.SendKeys]::SendWait('{ESC}');Receipt 'folder cancelled'
 Await {[WindowsIA]::GetForegroundWindow() -eq $parent} 'focus after cancel'
 Signal 'shutdown';$last=Modal $parent;Signal 'quit'
 if(!$app.WaitForExit(15000) -or $app.ExitCode){throw 'Shutdown with active/pending picker failed'}
 Receipt 'platform exited'
 $events=Get-Content $env:LC_WORKERS
 $started=@($events|Where-Object {$_ -like 'initialized *'}|ForEach-Object {$_.Split(' ')[1]}|Sort-Object)
 $ended=@($events|Where-Object {$_ -like 'uninitialized *'}|ForEach-Object {$_.Split(' ')[1]}|Sort-Object)
 if($started.Count -ne 2 -or ($ended -join ',') -cne ($started -join ',')){throw 'Picker STA lifetime mismatch'}
 if(@($events|Where-Object {$_ -like 'dispatched *'}).Count -ne 5){throw 'Cancelled queued picker reached worker'}
}finally{if(!$app.HasExited){$app.Kill();$app.WaitForExit()}}

Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class MeasuredWindow {
    [StructLayout(LayoutKind.Sequential)] public struct Rect {public int Left,Top,Right,Bottom;}
    [DllImport("user32.dll")] public static extern bool GetClientRect(System.IntPtr h,out Rect r);
    [DllImport("user32.dll")] public static extern bool MoveWindow(System.IntPtr h,int x,int y,int w,int ht,bool repaint);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(System.IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint x,uint y,uint data,uint extra);
}
'@
function Key($k) {[Windows.Forms.SendKeys]::SendWait($k)}
function Path-Test($n) {
 $s=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
 return $s.tabs[$s.active] -ceq $n
}
function Wait-Path($n,$gesture) {
 Wait-ImageCondition {Path-Test $n} "$gesture expected $n"
 "$gesture => $n"|Add-Content (Join-Path $resultDir 'traversals.txt')
}
function Click-Arrow($forward) {
 $scr=[MeasuredWindow+Rect]::new()
 if(![MeasuredWindow]::GetClientRect($mainWindow,[ref]$scr)){throw 'Missing client rect'}
 $scale=[MeasuredWindow]::GetDpiForWindow($mainWindow)/96.0
 $rightInset=if($forward){13}else{39}
 $p=[NativeSmoke]::ScreenPoint($mainWindow,($scr.Right-[int]($rightInset*$scale)),[int](22*$scale))
 [void][MeasuredWindow]::SetCursorPos($p[0],$p[1])
 [MeasuredWindow]::mouse_event(2,0,0,0,0)
 [MeasuredWindow]::mouse_event(4,0,0,0,0)
}
function Copy-Line($expected) {
 [Windows.Forms.Clipboard]::SetText('sentinel')
 Key '+{END}'
 Key '^c'
 Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq $expected } "Incorrect restored source caret; expected '$expected'"
}
function Copy-All($expected) {
 [Windows.Forms.Clipboard]::SetText('sentinel')
 Key '^a';Key '^c'
 Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq $expected } 'Incorrect complete live source'
}
function Draft {
 @(Get-ChildItem $config -Recurse -Filter draft.json |Where-Object {([IO.File]::ReadAllText($_.FullName)|ConvertFrom-Json).draft.text.EndsWith('native dirty')})
}
if ($env:HISTORY_RETEST) {
 Wait-SmokeForeground $mainWindow
 Key '^{END}';Key '{HOME}';Key '^{ENTER}';Wait-Path '東京 Notes.md' 'departure'
 Key '^{HOME}';Key '^{ENTER}';Wait-Path 'Nested\Smoke.md' 'return link'
 Key '^w';Wait-Path '東京 Notes.md' 'source close'
 $old=Join-Path $vault 'Nested';$moved=Join-Path $vault 'Moved';Move-Item $old $moved
 $originalPath=Join-Path $moved 'Smoke.md'
 $altBody='changed-or-alternate file has a sufficiently long first line'
 if ($env:HISTORY_RETEST -eq 'redirect') {
    $other=New-Item -ItemType Directory -Path (Join-Path $vault 'Alternate')
    [IO.File]::WriteAllText((Join-Path $other 'Smoke.md'),$altBody)
    [void](New-Item $old -ItemType Junction -Target $other.FullName)
 } elseif ($env:HISTORY_RETEST -eq 'reopen') {
    [void](New-Item -ItemType Directory $old)
    [IO.File]::WriteAllText((Join-Path $old 'Smoke.md'),$altBody)
 }
 try {
   Key '^%{LEFT}';Start-Sleep -Milliseconds 500
   $s=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
   if($env:HISTORY_RETEST -eq 'reopen'){
       Wait-Path 'Nested\Smoke.md' 'changed closed file reopen'
       Copy-Line $altBody
   }else{
       if($s.tabs.Count -ne 1 -or $s.tabs[$s.active] -cne '東京 Notes.md'){throw 'Failed traversal left the active editor'}
       Copy-Line '[[Nested/Smoke]]'
   }
   if((Get-FileHash $originalPath).Hash -cne $before -or @(Get-ChildItem $config -Recurse -Filter draft.json).Count){throw 'Unexpected source or recovery mutation'}
   (Capture-Images 'after-history.png').Dispose()
   @{case=$env:HISTORY_RETEST;session=$s;expectedOriginal=$before;clipboard=[Windows.Forms.Clipboard]::GetText()}|ConvertTo-Json -Depth 5|Set-Content (Join-Path $resultDir 'checked.json')
 } finally {if ($env:HISTORY_RETEST -eq 'redirect'){[IO.Directory]::Delete($old)}}
 return
}
Wait-SmokeForeground $mainWindow
[void][MeasuredWindow]::MoveWindow($mainWindow,0,0,900,740,$true)
Start-Sleep -Milliseconds 500
$originalTarget=(Get-FileHash $linkTarget).Hash
$thirdPath=Join-Path $vault 'Third.md'
$thirdHash=(Get-FileHash $thirdPath).Hash
$lease=[IO.File]::Open($note,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try {
 Key '^{END}';[Windows.Forms.Clipboard]::SetText("`r`nnative dirty");Key '^v'
 Wait-ImageCondition {@(Draft).Count -eq 1} 'Expected original dirty checkpoint'
 $draftPath=(@(Draft)[0]).FullName
 $draftHash=(Get-FileHash $draftPath).Hash
 Key '^{HOME}';Key '^{ENTER}';Wait-Path '東京 Notes.md' 'link'
 (Capture-Images 'before-toolbar.png').Dispose()
 Click-Arrow $false;Wait-Path 'Smoke.md' 'mouse back'
 Click-Arrow $true;Wait-Path '東京 Notes.md' 'mouse forward'
 Copy-Line '# Deep'
 Key '{HOME}'
 $samples=@()
 foreach($round in 1..16){
  Key '^%{LEFT}';Wait-Path 'Smoke.md' 'keyboard back'
  Key '^%{RIGHT}';Wait-Path '東京 Notes.md' 'keyboard forward'
  if ($round -in 1,8,16){$process.Refresh();$samples+=@{round=$round;handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64}}
 }
 Copy-Line '# Deep';Key '^%{LEFT}';Wait-Path 'Smoke.md' 'return to dirty note'
 Copy-All ($text+"`r`nnative dirty")
 if((Get-FileHash $draftPath).Hash -cne $draftHash){throw 'History changed recovery checkpoint'}
 if((Get-FileHash $note).Hash -cne $before){throw 'History changed underlying source'}
 Key '^z';Copy-All $text
 Key '^{END}';Key '{HOME}';Key '^{ENTER}';Wait-Path 'Third.md' 'new branch'
 Key '^%{RIGHT}';Start-Sleep -Milliseconds 450;Wait-Path 'Third.md' 'invalidated Forward'
 Key '^{END}';Key '{HOME}';Key '^{ENTER}';Start-Sleep -Milliseconds 450
 Copy-Line '# Local';Key '{HOME}';Key '^%{LEFT}';Start-Sleep -Milliseconds 350
 Copy-Line '[[#Local]]';Key '{HOME}';Key '^%{RIGHT}';Start-Sleep -Milliseconds 350;Copy-Line '# Local'
 if((Get-FileHash $linkTarget).Hash -cne $originalTarget -or (Get-FileHash $thirdPath).Hash -cne $thirdHash){throw 'History changed target sources'}
 @{samples=$samples;source=$before;draft=$draftHash;target=$originalTarget;third=$thirdHash;clipboard=[Windows.Forms.Clipboard]::GetText()}|ConvertTo-Json -Depth 4|Set-Content (Join-Path $resultDir 'checked.json')
} finally {$lease.Dispose()}

Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class Pointer {
 [DllImport("user32.dll")] public static extern bool MoveWindow(System.IntPtr h,int x,int y,int width,int height,bool repaint);
 [DllImport("user32.dll")] public static extern void keybd_event(byte k,byte scan,uint flags,uint extra);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern void mouse_event(uint flags,int x,int y,uint data,uint extra);
}
'@
function Key($k){[Windows.Forms.SendKeys]::SendWait($k)}
function Shot($name){Start-Sleep -Milliseconds 400;(Capture-Images "$name.png").Dispose()}
function State {Read-SmokeSnapshot (Join-Path $config 'session.json') |ConvertFrom-Json}
$sessionFile=Join-Path $config 'session.json'
$lastWrite=[IO.File]::GetLastWriteTimeUtc($sessionFile)
$lastExpected='Nested/Smoke.md'
function PathIs($expected){
    if($expected -cne $script:lastExpected){
        Wait-ImageCondition { [IO.File]::GetLastWriteTimeUtc($sessionFile) -ne $script:lastWrite } "Missing session publication for $expected"
    }
    $s=State
    if($s.tabs[$s.active].Replace('\','/') -cne $expected){throw "Unexpected persisted path for $expected"}
    $script:lastWrite=[IO.File]::GetLastWriteTimeUtc($sessionFile);$script:lastExpected=$expected
}
function CopySelection {
    $sentinel=[Guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel);Key '^c'
    Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -cne $sentinel } 'No selection copied'
    [Windows.Forms.Clipboard]::GetText()
}
function ClickAt($x,$y,$ctrl){
    [void][Pointer]::SetCursorPos($x,$y)
    if($ctrl){[Pointer]::keybd_event(17,0,0,0)}
    try{[Pointer]::mouse_event(2,0,0,0,0);[Pointer]::mouse_event(4,0,0,0,0)}
    finally{if($ctrl){[Pointer]::keybd_event(17,0,2,0)}}
}
function SaveReceipt {$receipt|ConvertTo-Json -Depth 6|Set-Content (Join-Path $resultDir 'checks.json')}
function BackHome {Key '^{HOME}';Key '^{ENTER}';PathIs 'Nested/Smoke.md'}
$receipt=@{}
$initial=@{}
Get-ChildItem $vault -Recurse -Filter '*.md'|ForEach-Object{$initial[$_.FullName]=(Get-FileHash $_.FullName).Hash}
[void][Pointer]::MoveWindow($mainWindow,0,0,950,660,$true)
Start-Sleep -Milliseconds 400
Wait-SmokeForeground $mainWindow
Key '^{END}';Shot 'source'
$bmp=Capture-Images ''
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
# Detect the four independently separated link-coloured text bands.
$bands=@();$prev=-100
for($y=$origin[1]+100;$y -lt [Math]::Min($bmp.Height,$origin[1]+370);$y++){
 for($x=$origin[0]+289;$x -lt [Math]::Min($bmp.Width,$origin[0]+500);$x++){
  if(($bmp.GetPixel($x,$y).ToArgb() -band 0xffffff) -eq 0xb3cfa2){
   if($y-$prev -gt 6){$bands+=@{x=$x+3;y=$y+5}}
   $prev=$y;break
  }
 }
}
$bmp.Dispose()
$receipt.bands=$bands;SaveReceipt
if($bands.Count -ne 4){throw "Expected four distinct painted links, found $($bands.Count)"}
ClickAt $bands[1].x $bands[1].y $true;PathIs 'Targets/東京 Note.md';Shot 'far-heading'
Key '+{END}'
if((CopySelection) -cne '# Far'){throw 'Wrong far heading selection'}
$receipt.ctrlClick='# Far';SaveReceipt
# Hold the target against replacement to keep the edited heading genuinely unsaved throughout.
$hold=[IO.File]::Open($linkTarget,'Open','Read','Read')
try{
 Key '^{END}';[Windows.Forms.Clipboard]::SetText("`r`n# Changed");Key '^v'
 Wait-ImageCondition { @(Get-ChildItem $config -Recurse -Filter draft.json|Where-Object {([IO.File]::ReadAllText($_.FullName)|ConvertFrom-Json).draft.text.EndsWith('# Changed')}).Count -eq 1 } 'Dirty heading did not checkpoint'
 $draft=(Get-ChildItem $config -Recurse -Filter draft.json|Select-Object -First 1).FullName
 $draftHash=(Get-FileHash $draft).Hash
 BackHome
 Key '^{HOME}';Key '^{ENTER}';PathIs 'Targets/東京 Note.md';Shot 'live-heading'
 Key '+{END}';if((CopySelection) -cne '# Changed'){throw 'Did not reach live unsaved heading'}
 if((State).tabs.Count -ne 2 -or (Get-FileHash $draft).Hash -cne $draftHash){throw 'Tab duplication or recovery mutation'}
 $receipt.alias='same open target, exact live # Changed, unchanged checkpoint';SaveReceipt
 BackHome;Key '^{END}';Start-Sleep -Milliseconds 350
 $lineHeight=$bands[3].y-$bands[2].y
 $y=$bands[3].y+$lineHeight
 $x=$origin[0]+305
 ClickAt $x $y $false
 Key 'X';Key '+{LEFT}'
 if((CopySelection) -cne 'X'){throw 'Ordinary click did not focus editable text'}
 Key '^z';Key '^{END}'
 Start-Sleep -Milliseconds 350
 [void][Pointer]::SetCursorPos($x,$y);[Pointer]::mouse_event(2,0,0,0,0)
 for($i=0;$i -lt 10;$i++){[void][Pointer]::SetCursorPos(($x+$i*8),$y);Start-Sleep -Milliseconds 20}
 [Pointer]::mouse_event(4,0,0,0,0)
 $selected=CopySelection
 if($selected.Length -lt 4 -or !'SELECTABLE ordinary text example'.Contains($selected)){throw "Unexpected drag selection: $selected"}
 $receipt.drag=$selected;Shot 'drag-selection';SaveReceipt
 foreach($case in @(@(2,'missing'),@(3,'ambiguous'))){
  $pt=$bands[$case[0]];ClickAt $pt.x $pt.y $true;Shot $case[1]
  PathIs 'Nested/Smoke.md'
  if((CopySelection) -cne $selected -or (State).tabs.Count -ne 2){throw "Selection or tabs changed on $($case[1])"}
  $receipt[$case[1]]=$selected;SaveReceipt
 }
 foreach($p in $initial.Keys){if((Get-FileHash $p).Hash -cne $initial[$p]){throw "Disk bytes changed: $p"}}
 if((Get-FileHash $draft).Hash -cne $draftHash){throw 'Recovery bytes changed'}
 $receipt.files=$initial;$receipt.draft=$draftHash;$receipt.session=State;SaveReceipt
}finally{$hold.Dispose()}

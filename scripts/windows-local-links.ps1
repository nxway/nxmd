# Native input on two disposable notes. Each round returns to the same tab.
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class LinkInput {
    [DllImport("user32.dll")] public static extern void keybd_event(byte key,byte scan,uint flags,uint extra);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,int x,int y,uint data,uint extra);
}
'@
function LinkKey([string]$key) {
    if ($env:NXMD_STRESS_CLOCK) {$script:linkBegin=[Diagnostics.Stopwatch]::StartNew();$script:linkGesture=$key}
    [Windows.Forms.SendKeys]::SendWait($key)
}
function Wait-LinkPath([string]$name) {
    Wait-ImageCondition {
        $state=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
        $state.tabs[$state.active] -ceq $name
    } "Navigation did not select $name"
    if ($env:NXMD_STRESS_CLOCK) {
        @{key=$script:linkGesture;path=$name;ms=$script:linkBegin.Elapsed.TotalMilliseconds} |
            ConvertTo-Json -Compress >> (Join-Path $resultDir 'path-ack.jsonl')
    }
}
function Back-ToSource {
    LinkKey '^{HOME}'
    LinkKey '^{ENTER}'
    Wait-LinkPath 'Smoke.md'
}
function Sample-LinkResources($stage) {
    $process.Refresh()
    @{stage=$stage;handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64}
}
Wait-SmokeForeground $mainWindow
$targetHash=(Get-FileHash $linkTarget).Hash
$resources=@()
foreach ($i in 0..20) {
    LinkKey '^{HOME}'
    LinkKey '^{ENTER}'
    Wait-LinkPath '東京 Notes.md'
    if ($i -eq 0) {
        Start-Sleep -Milliseconds 500
        (Capture-Images 'offscreen-heading.png').Dispose()
        LinkKey '+{END}'
        [Windows.Forms.Clipboard]::SetText('sentinel')
        LinkKey '^c'
        Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq '# Deep' } 'Incorrect heading source caret'
    }
    Back-ToSource
    if ($i -in 0,10,20) { $resources+=Sample-LinkResources $i }
}
LinkKey '^{END}'
Start-Sleep -Milliseconds 400
$bmp=Capture-Images 'formatted-link.png'
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
# The last link-coloured text row in the document is the bold Markdown link.
$hit=$null
for ($y=$origin[1]+100;$y -lt [Math]::Min($bmp.Height,$origin[1]+440);$y++) {
    for ($x=$origin[0]+300;$x -lt [Math]::Min($bmp.Width,$origin[0]+540);$x++) {
        $c=$bmp.GetPixel($x,$y)
        if (($c.ToArgb() -band 0xffffff) -eq 0xb3cfa2) { $hit=@($x,$y);break }
    }
}
$bmp.Dispose()
if (!$hit) { throw 'No painted link in document' }
[void][LinkInput]::SetCursorPos($hit[0],$hit[1])
[LinkInput]::keybd_event(17,0,0,0)
try {
    [LinkInput]::mouse_event(2,0,0,0,0)
    [LinkInput]::mouse_event(4,0,0,0,0)
} finally { [LinkInput]::keybd_event(17,0,2,0) }
Wait-LinkPath '東京 Notes.md'
if ((Get-FileHash $note).Hash -cne $before -or (Get-FileHash $linkTarget).Hash -cne $targetHash) {throw 'Link navigation changed source'}
if (@(Get-ChildItem $config -Recurse -Filter draft.json).Count) {throw 'Link navigation created a draft'}
@{resources=$resources;mouse=$hit;exe=(Get-FileHash $exe).Hash;source=$before;target=$targetHash} |ConvertTo-Json -Depth 4|Set-Content (Join-Path $resultDir 'links.json')

# The original Ctrl+click ended on Deep. Traverse this pair repeatedly using
# production key dispatch. Reading the persisted active path acknowledges each hop.
$historySamples=@()
foreach ($i in 0..20) {
    LinkKey '^%{LEFT}'
    Wait-LinkPath 'Smoke.md'
    LinkKey '^%{RIGHT}'
    Wait-LinkPath '東京 Notes.md'
    if ($i -in 0,10,20) { $historySamples+=Sample-LinkResources ($i+1) }
}
LinkKey '+{END}'
[Windows.Forms.Clipboard]::SetText('history sentinel')
LinkKey '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq '# Deep' } 'Forward did not restore the heading offset'
if ((Get-FileHash $note).Hash -cne $before -or (Get-FileHash $linkTarget).Hash -cne $targetHash) {throw 'History changed source'}
if (@(Get-ChildItem $config -Recurse -Filter draft.json).Count) {throw 'History created a draft'}
@{resources=$historySamples;exe=(Get-FileHash $exe).Hash;source=$before;target=$targetHash} |ConvertTo-Json -Depth 4|Set-Content (Join-Path $resultDir 'history.json')

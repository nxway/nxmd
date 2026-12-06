# Exercise the packaged UI on a disposable mixed vault. Observe publication
# from the portable verbose log and independently sample the presented pixels.
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.Runtime.InteropServices -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class VaultFrame {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool repaint);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,UIntPtr w,IntPtr l,uint flags,uint ms,out UIntPtr result);
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    public static void ActivateNextResult() {
        foreach (byte key in new byte[]{0x0d, 0x28, 0x0d}) {
            uint flags = key == 0x28 ? 1u : 0u;
            keybd_event(key, 0, flags, UIntPtr.Zero);
            keybd_event(key, 0, flags | 2u, UIntPtr.Zero);
        }
    }
    public static bool Ping(IntPtr h) {return SendMessageTimeout(h,0,UIntPtr.Zero,IntPtr.Zero,2,2000,out _)!=IntPtr.Zero;}
    public static int Row(Bitmap b,int x,int y) {
        for(int i=x;i<x+24;i++) {
            int run=0;
            for(int j=y+100;j<Math.Min(b.Height,y+610);j++) {
                if((b.GetPixel(i,j).ToArgb()&0xffffff)==0xb3cfa2) {
                    if(++run>=25)return j-y-12;
                }else run=0;
            }
        }
        return -1;
    }
    public static bool Ink(Bitmap b,int x,int y) {
        for(int j=y+60;j<Math.Min(b.Height,y+640);j+=2){
            int run=0;
            for(int i=x+268;i<Math.Min(b.Width,x+875);i+=2){
                var c=b.GetPixel(i,j);
                // Single-range navigation uses the editor's FF9500DD active
                // fill. Look for its painted band inside the document body.
                if(c.R>=219 && c.R<=230 && c.G>=126 && c.G<=139 && c.B<=12){
                    if(++run>=12)return true;
                }else run=0;
            }
        }
        return false;
    }
}
'@
[void][VaultFrame]::MoveWindow($mainWindow,0,0,900,680,$true)
Wait-SmokeForeground $mainWindow
$origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
$log=(Get-ChildItem $logDir -Filter '*.log' | Select-Object -First 1).FullName
function Key([string]$k){[Windows.Forms.SendKeys]::SendWait($k)}
function Query([string]$q){Key '^a';[Windows.Forms.Clipboard]::SetText($q);Key '^v'}
function Res([string]$stage){
    $process.Refresh()
    @{stage=$stage;handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64;working=$process.WorkingSet64}
}
function Wait-Row([bool]$visible){
    $until=[DateTime]::UtcNow.AddSeconds(20)
    do{
        Assert-Alive
        $img=Capture-Images ''
        try{$row=[VaultFrame]::Row($img,$origin[0],$origin[1])}finally{$img.Dispose()}
        if(($row -ge 0) -eq $visible){return $row}
        Start-Sleep -Milliseconds 15
    }while([DateTime]::UtcNow -lt $until)
    throw "Search selection pixels did not reach expected visible=$visible"
}
function Scan([string]$q,[int]$expectedHits,[string]$name){
    $offset=([string](Read-SmokeSnapshot $log)).Length
    $watch=[Diagnostics.Stopwatch]::StartNew()
    Query $q
    $firstFrame=if($expectedHits){$null=Wait-Row $true;$watch.Elapsed.TotalMilliseconds}else{$null}
    $peak=0L;$pings=@()
    do{
        $t=[Diagnostics.Stopwatch]::StartNew()
        if(![VaultFrame]::Ping($mainWindow)){throw 'Main window did not acknowledge WM_NULL during search'}
        $pings+=$t.Elapsed.TotalMilliseconds
        $process.Refresh();$peak=[Math]::Max($peak,$process.PrivateMemorySize64)
        $records=([string](Read-SmokeSnapshot $log)).Substring($offset)
        if($records -match "vault search publication first=(true|false) done=true files=$VaultSearchFiles matches=$expectedHits elapsed_ms=(\d+)"){
            $done=[int]$Matches[2];$first=$null
            if($records -match 'vault search publication first=true done=(true|false) files=\d+ matches=\d+ elapsed_ms=(\d+)'){$first=[int]$Matches[2]}
            if(!$expectedHits){$null=Wait-Row $false}
            return @{name=$name;firstPublicationMs=$first;completedPublicationMs=$done;firstObservedRowMs=$firstFrame;endToObservedMs=$watch.Elapsed.TotalMilliseconds;sampledPeakPrivate=$peak;heartbeatMs=$pings;matches=$expectedHits}
        }
        Start-Sleep -Milliseconds 20
    }while($watch.Elapsed.TotalSeconds -lt 100)
    throw "Missing publication for $name with $expectedHits matches across $VaultSearchFiles files. $records"
}
if ($VaultActivation) {
    . "$PSScriptRoot/windows-vault-activation.ps1"
    return
}
$samples=@();$resources=@(Res 'before')
Start-Sleep -Seconds 3
$resources+=Res 'pre-search idle'
Key '^+f'
$samples+=Scan 'strasse-43' 2 'first scan, existing OS cache'
$firstRow=Wait-Row $true
$shot=Capture-Images 'grouped-results.png';$shot.Dispose()
$activation=[Diagnostics.Stopwatch]::StartNew()
Key '{DOWN}';Key '{ENTER}'
Wait-ImageCondition {
    $img=Capture-Images ''
    try{[VaultFrame]::Ink($img,$origin[0],$origin[1])}finally{$img.Dispose()}
} 'Expected the activated match to paint in the document'
$activationMs=$activation.Elapsed.TotalMilliseconds
$expected='B café/Notes/План.md'
Wait-ImageCondition {
    $session=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    $session.tabs.Count -and $session.tabs[$session.active].Replace('\','/') -ceq $expected
} 'Wrong file selected from duplicate filenames'
$shot=Capture-Images 'activated.png';$shot.Dispose()
Key '{ESC}'
Key '+{END}'
[Windows.Forms.Clipboard]::SetText('sentinel')
Key '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq 'Straße-43 in B café' } 'Caret or clipboard mismatch'
Key '^+f'
$null=Scan 'strasse-43' 2 'return to results after copying from the note'
Wait-ImageCondition { (Wait-Row $true) -eq $firstRow } 'Keyboard did not return to first result'
[NativeSmoke]::Click($mainWindow,42,$firstRow)
Wait-ImageCondition {
    $session=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    $session.tabs.Count -and $session.tabs[$session.active].Replace('\','/') -ceq 'A 東京/Notes/План.md'
} 'Mouse opened the wrong duplicate'
# The previous mouse activation kept query focus. Navigate again with no refocus.
Key '{DOWN}'
Key '{ENTER}'
Wait-ImageCondition {
    $s = Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    $s.tabs[$s.active].Replace('\','/') -ceq $expected
} 'Repeated keyboard activation did not open B after clicking A'
# Click inside the body, leaving the sidebar visible. Document shortcuts now
# belong to B. Clicking the same result explicitly returns focus to the query.
[NativeSmoke]::Click($mainWindow,450,160)
Key '^a'
[Windows.Forms.Clipboard]::SetText('editor-focus-sentinel')
Key '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq "Title`r`nStraße-43 in B café" } 'Document click did not transfer focus'
$rowB=Wait-Row $true
[NativeSmoke]::Click($mainWindow,42,$rowB+5)
Key '^a'
[Windows.Forms.Clipboard]::SetText('query-focus-sentinel')
Key '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq 'strasse-43' } 'Result click did not restore query focus'
for($i=0;$i -lt 6;$i++){
    Key '^+f'
    $samples+=Scan "absent-$i" 0 "empty-$i"
    if($i -eq 0){$shot=Capture-Images 'no-results.png';$shot.Dispose()}
    $samples+=Scan 'dense-key' $denseTotal "dense-$i"
    if($i -eq 0){$shot=Capture-Images 'truncated.png';$shot.Dispose()}
    # A query replacement is issued immediately after another native paste.
    $burst=[Diagnostics.Stopwatch]::StartNew()
    Query 'no-match-superseded'
    $null=Wait-Row $false
    $sample=Scan 'strasse-43' 2 "supersession-$i"
    $sample.burstMs=$burst.Elapsed.TotalMilliseconds
    $samples+=$sample
    Key '{ESC}';$null=Wait-Row $false
    $resources+=Res "closed-$i"
}
# Dismiss immediately after paste. Distinguish cancellation and physical
# worker retirement from the first paint after the sidebar has gone.
Key '^+f'
$offset=([string](Read-SmokeSnapshot $log)).Length
Query 'dense-key'
$watch=[Diagnostics.Stopwatch]::StartNew()
Key '{ESC}'
$null=Wait-Row $false
$dismissMs=$watch.Elapsed.TotalMilliseconds
Wait-ImageCondition { ([string](Read-SmokeSnapshot $log)).Substring($offset).Contains('vault search worker idle') } 'Cancelled worker did not retire'
$retireObservedMs=$watch.Elapsed.TotalMilliseconds
Start-Sleep -Seconds 3
$resources+=Res 'settled'
Start-Sleep -Seconds 3
$resources+=Res 'idle control'
if((Get-FileHash $note).Hash -cne $before -or [IO.File]::ReadAllText((Join-Path $vault $expected)) -cne "Title`r`nStraße-43 in B café"){throw 'Search changed note bytes'}
$sorted=@($sizes|Sort-Object)
@{files=$VaultSearchFiles;bytes=($sizes|Measure-Object -Sum).Sum;min=$sorted[0];median=$sorted[[int]($sorted.Count/2)];max=$sorted[-1];denseMatches=$denseTotal;dismissObservedMs=$dismissMs;workerIdleObservedMs=$retireObservedMs;activationToPaintMs=$activationMs;samples=$samples;resources=$resources;sha256=(Get-FileHash $exe).Hash} |
    ConvertTo-Json -Depth 7 | Set-Content (Join-Path $resultDir 'vault-search.json')

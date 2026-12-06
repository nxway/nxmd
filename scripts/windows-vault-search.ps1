# Exercise the packaged UI on a disposable mixed vault. Observe publication
# from the portable verbose log and independently sample the presented pixels.
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.Runtime.InteropServices -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class VaultFrame {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool repaint);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,UIntPtr w,IntPtr l,uint flags,uint ms,out UIntPtr result);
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
    public static int[] Extent(Bitmap b,int x,int y) {
        int lo=b.Width, hi=-1;
        for(int j=y+70;j<Math.Min(b.Height,y+400);j++)
            for(int i=x+268;i<Math.Min(b.Width,x+880);i++){
                var c=b.GetPixel(i,j);
                if(c.R>=219 && c.R<=230 && c.G>=126 && c.G<=139 && c.B<=12){
                    lo=Math.Min(lo,i);hi=Math.Max(hi,i);
                }
            }
        return new[]{lo,hi,hi<lo?0:hi-lo+1};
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
if($env:IA_MODE -eq 'narrow'){
    Key '^+f';$null=Scan 'strasse-43' 2 'narrow duplicate groups';$first=Wait-Row $true
    $bmp=Capture-Images 'narrow-groups.png';$bmp.Dispose()
    Key '{DOWN}';Key '{ENTER}'
    function IsB{
        $d=(Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
        return $d.tabs[$d.active].Replace('\','/') -ceq 'B café/Notes/План.md'
    }
    Wait-ImageCondition {(IsB)} 'Wrong narrow result'
    Key '^+f';$null=Scan 'dense-key' $denseTotal 'scrolling'
    Key '{DOWN 24}';Start-Sleep -Milliseconds 250
    $bmp=Capture-Images 'narrow-scrolled.png';$bmp.Dispose()
    # Quick Open has its own new empty field; the editor selection is recoverable on Escape.
    Key '^p';Start-Sleep -Milliseconds 200;Query 'Smoke.md';Key '{ENTER}'
    Wait-ImageCondition {
        $d=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
        $d.tabs[$d.active] -ceq 'Smoke.md'
    } 'Quick Open failed to reuse the original tab'
    Key '^+f';$null=Scan 'strasse-43' 2 'before find'
    Key '^f';Start-Sleep -Milliseconds 200;Query 'Native'
    $bmp=Capture-Images 'in-note-find.png';$bmp.Dispose();Key '{ESC}'
    Key '^+f';$null=Scan 'strasse-43' 2 'before explorer'
    [NativeSmoke]::Click($mainWindow,37,85);$null=Wait-Row $false
    $bmp=Capture-Images 'explorer.png';$bmp.Dispose()
    Key '^+f';$null=Scan 'strasse-43' 2 'before sidebar hide';Key '^+l'
    Wait-ImageCondition {
        $d=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
        $d.sidebar_visible -eq $false -and $d.sidebar_width -eq 190
    } 'Sidebar did not hide'
    Key '^+f';$null=Scan 'strasse-43' 2 'reopened after sidebar hide';Key '{ESC}'
    $null=Wait-Row $false
    if((Get-FileHash $note).Hash -cne $before){throw 'Search changed initial note bytes'}
    if([IO.File]::ReadAllText((Join-Path $vault 'B café/Notes/План.md')) -cne "Title`r`nStraße-43 in B café"){throw 'Search changed duplicate note bytes'}
    if(@(Get-ChildItem (Join-Path $installation 'data') -Filter draft.json -Recurse).Count){throw 'Search created a draft'}
    '190px sidebar, correct second duplicate, scrolled rows, Quick Open, Find, Explorer, sidebar hide/reopen, Escape, bytes and drafts'|Set-Content (Join-Path $resultDir 'narrow.txt')
    return
}
if($env:IA_MODE -in 'paired','serial'){
    Key '^+f';$null=Scan 'strasse-43' 2 'two selectable notes'
    $rowA=Wait-Row $true
    Key '{DOWN}';$rowB=Wait-Row $true
    if($rowB -le $rowA){Wait-ImageCondition { (Wait-Row $true) -gt $rowA } 'Missing second row';$rowB=Wait-Row $true}
    Key '{UP}';Wait-ImageCondition {(Wait-Row $true) -eq $rowA} 'Missing first row'
    function ActivePath{
        $st=(Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
        return $st.tabs[$st.active].Replace('\','/')
    }
    $ta='A 東京/Notes/План.md';$tb='B café/Notes/План.md'
    $watch=[Diagnostics.Stopwatch]::StartNew()
    [NativeSmoke]::Click($mainWindow,42,$rowA+5)
    $first=$watch.Elapsed.TotalMilliseconds
    if($env:IA_MODE -eq 'serial'){
        Wait-ImageCondition {(ActivePath) -ceq $ta} 'First click did not open A'
        Start-Sleep -Milliseconds 750
    }
    [NativeSmoke]::Click($mainWindow,42,$rowB+10)
    $second=$watch.Elapsed.TotalMilliseconds
    $until=[DateTime]::UtcNow.AddSeconds(12)
    do{
        Assert-Alive;$seen=ActivePath
        if($seen -ceq $tb){break}
        Start-Sleep -Milliseconds 100
    }while([DateTime]::UtcNow -lt $until)
    $bmp=Capture-Images 'last-opened.png';$bmp.Dispose()
    @{firstMs=$first;secondMs=$second;row1=$rowA;row2=$rowB;expected=$tb;actual=$seen;session=(Read-SmokeSnapshot (Join-Path $config 'session.json'))} |ConvertTo-Json|Set-Content (Join-Path $resultDir 'ordered.json')
    if($seen -cne $tb){throw "Latest result activation targeted B, persisted active tab was $seen"}
    return
}
if($env:IA_MODE -eq 'hidden'){
    Key '^+f';$null=Scan 'vaultalpha' 2 'before hidden syntax'
    Key '^a';[Windows.Forms.Clipboard]::SetText('|');Key '^v'
    Start-Sleep -Seconds 2
    # Smoke.md is first in the catalog. Three-column grid has four pipes per row.
    # Skip header and separator to target the last pipe of the first data row.
    for($i=0;$i -lt 11;$i++){Key '{DOWN}'}
    Key '{ENTER}';Start-Sleep -Seconds 1
    $bmp=Capture-Images 'hidden-pipe.png';$bmp.Dispose()
    Key '+{RIGHT}';[Windows.Forms.Clipboard]::SetText('sentinel');Key '^c'
    $clip=[Windows.Forms.Clipboard]::GetText()
    $clip|Set-Content (Join-Path $resultDir 'pipe.txt')
    if($clip -cne '|'){throw "Expected exact pipe at the active source position, got '$clip'"}
    if((Get-FileHash $note).Hash -cne $before){throw 'Search changed the note bytes'}
    return
}
if($env:IA_MODE -eq 'extent'){
    function Extent([string]$name,[int]$min){
        $timer=[diagnostics.stopwatch]::StartNew()
        do{
            $bmp=Capture-Images ''
            try{$box=[VaultFrame]::Extent($bmp,$origin[0],$origin[1])}finally{$bmp.Dispose()}
            if($box[2] -ge $min){break}
            Start-Sleep -Milliseconds 50
        }while($timer.Elapsed.TotalSeconds -lt 8)
        $shot=Capture-Images "$name.png";$shot.Dispose()
        "$name $box $($timer.Elapsed.TotalMilliseconds)" | Add-Content (Join-Path $resultDir 'extent.txt')
        return $box[2]
    }
    Key '^+f';$null=Scan 'vaultalpha' 2 'two table matches';Key '{ENTER}'
    $ref=Extent 'fully-readable-first-cell' 55
    if($ref -lt 55){throw "Missing positive control, painted width $ref"}
    Key '^+f';Key '{DOWN}';Key '{ENTER}'
    Start-Sleep -Milliseconds 500
    $final=Extent 'last-column' ($ref-1)
    if([Math]::Abs($ref-$final) -gt 1){throw "Fitting final match clipped: readable=$ref actual=$final"}
    Key '+{RIGHT 10}';[Windows.Forms.Clipboard]::SetText('sentinel');Key '^c'
    Wait-ImageCondition {[Windows.Forms.Clipboard]::GetText() -ceq 'VaultAlpha'} 'Caret differs from the matched source range'
    if((Get-FileHash $note).Hash -cne $before){throw 'Source changed during navigation'}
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
Key '+{END}'
[Windows.Forms.Clipboard]::SetText('sentinel')
Key '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq 'Straße-43 in B café' } 'Caret or clipboard mismatch'
Key '^+f';Key '{UP}'
Wait-ImageCondition { (Wait-Row $true) -eq $firstRow } 'Keyboard did not return to first result'
[NativeSmoke]::Click($mainWindow,42,$firstRow)
Wait-ImageCondition {
    $session=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    $session.tabs.Count -and $session.tabs[$session.active].Replace('\','/') -ceq 'A 東京/Notes/План.md'
} 'Mouse opened the wrong duplicate'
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
# Independently interrupt after a useful row and before completion.
Key '^+f'
$null=Scan 'IA-empty-control' 0 'empty before cancellation'
$offset=([string](Read-SmokeSnapshot $log)).Length
Query 'dense-key';$null=Wait-Row $true
if((([string](Read-SmokeSnapshot $log)).Substring($offset)) -match 'done=true'){throw 'No in-progress dense scan to cancel'}
$cancel=[Diagnostics.Stopwatch]::StartNew();Key '{ESC}';$null=Wait-Row $false
$closed=$cancel.Elapsed.TotalMilliseconds
Wait-ImageCondition {([string](Read-SmokeSnapshot $log)).Substring($offset).Contains('vault search worker idle')} 'Matcher failed to retire'
@{closedMs=$closed;idleMs=$cancel.Elapsed.TotalMilliseconds} |ConvertTo-Json|Set-Content (Join-Path $resultDir 'active-cancel.json')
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

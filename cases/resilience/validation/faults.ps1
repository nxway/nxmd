# Fresh installation per case, no profile fixups or shared vault content.
param([ValidateSet("conflicts","boundary","portable","storage")][string]$Group)
. "$PSScriptRoot/common.ps1"
# Only fault-oracle jobs request verbose product diagnostics to authenticate
# refusals. Do not mix their telemetry with default-logging latency results.
$env:NXMD_DIAGNOSTICS='verbose'
$reportCases=[ordered]@{}
$planned=switch($Group){
    'conflicts' {'locked';'same-size';'external';'rename';'deleted';'checkpoint-denied';'clipboard'}
    'portable' {'preferences';'draft-malformed';'session-broken';'session-future';'session-duplicate';'session-conflict';'session-retry'}
    'boundary' {'pre-replace';'installed';'checkpoint';'folder'}
    'storage' {'denied';'space'}
}
$label='Report.md'
$plain="# Report `r`n`r`n- [x] café — 影`r`nExact A"
$tail=" xyλ🙂"
function Log-Count([string]$pattern){
    $count=0
    foreach($log in Get-ChildItem "$install/data/logs" -File){
        $count+=[regex]::Matches([string](Read-SmokeSnapshot $log.FullName),$pattern).Count
    }
    return $count
}
function Require-Lease([string]$slot,[bool]$live) {
    $lease=[IO.File]::Open((Join-Path $slot 'lease'),'Open','ReadWrite',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    $locked=$false
    try {
        try {$lease.Lock(0,1); $lease.Unlock(0,1)}
        catch [IO.IOException] {
            if (($_.Exception.GetBaseException().HResult -band 0xffff) -ne 33){throw}
            $locked=$true
        }
    }finally{$lease.Dispose()}
    Write-Observation 'lease' @{slot=$slot;locked=$locked;expected=$live}
    if($locked -ne $live){throw 'Lease owner or lifetime mismatch'}
}
function Read-Draft {
    $paths=@(Get-ChildItem "$config/recovery-v1" -File -Filter draft.json -Recurse)
    if($paths.Count -gt 1){throw 'Unexpected additional draft'}
    if(!$paths.Count){return $null}
    $wire=Read-SmokeSnapshot $paths[0].FullName
    if(!$wire){return $null}
    $record=$wire|ConvertFrom-Json
    if($record.text_sha256 -ne (Get-Sha $record.draft.text) -or $record.draft.baseline -ne $sourceHash -or
       $record.draft.note -cne $label -or $record.draft.vault -cne $vault -or $record.draft.generation -lt 1){
        throw 'Invalid draft checksum or ownership'
    }
    $script:slot=$paths[0].Directory.FullName
    return $record.draft
}
function Observe-Draft([string]$text,[string]$stage) {
    Wait-Check "published draft at $stage" {
        $snapshot=Read-Draft
        $snapshot -and [string]::Equals($snapshot.text,$text,[StringComparison]::Ordinal)
    }
    $snapshot=Read-Draft
    if(![string]::Equals($snapshot.text,$text,[StringComparison]::Ordinal)){throw 'Checkpoint shifted'}
    Require-Lease $slot $true
    Copy-Item "$slot/draft.json" "$out/$stage.json"
    Write-Observation 'published' @{sha256=Get-Sha $text;gen=$snapshot.generation;stage=$stage}
    return $snapshot.generation
}
function Require-File([string]$file,[string]$expected) {
    $hash=Read-SmokeSnapshot $file -Hash
    if ($hash -cne $expected){throw "Unexpected file digest $file actual=$hash expected=$expected"}
    Write-Observation 'intact' @{path=$file;sha256=$hash}
}
function Open-Draft([string]$expected,[string]$name) {
    Input-Key '^+r' 0
    Wait-Check "owned review $name" {
       $d=[S5Gui]::GetForegroundWindow()
       $d -ne $hwnd -and [S5Gui]::Owner($d) -eq $proc.Id -and [S5Gui]::Title($d).EndsWith('Recovered draft')
    }
    $hwnd=[S5Gui]::GetForegroundWindow() # scoped to this function
    if(![S5Gui]::MoveWindow($hwnd,7,9,735,460,$true)){throw 'Failed to place review'}
    Set-NativeFocus $hwnd
    Check-Copy $expected
    Save-Frame "review-$name" $hwnd
    Write-Observation 'review' @{pid=$proc.Id;hwnd=$hwnd.ToInt64();sha256=Get-Sha $expected;name=$name}
    return $hwnd
}
function Check-External {
    $w=Read-SmokeSnapshot $note -Hash
    $held=if(Test-Path "$vault/Other.md"){ Read-SmokeSnapshot "$vault/Other.md" -Hash }else{$null}
    Write-Observation 'external-disk' @{main=$w;renamed=$held;expected=$outside}
    if ($case -in 'deleted','rename'){
        if(Test-Path $note){throw 'Deleted name was recreated'}
        if ($case -eq 'rename' -and $held -cne $sourceHash){throw 'Renamed bytes changed'}
    }elseif($w -cne $outside){throw 'External or original file changed'}
    Require-File "$vault/Beacon.gif" $gifHash
}
function Check-Veto {
    $prior=Log-Count 'Window close blocked'
    Send-Close
    Wait-Check 'positive window-close refusal' {(Log-Count 'Window close blocked') -gt $prior}
    Assert-Focus
    Write-Observation 'veto' @{pid=$proc.Id;stage=$case}
}
function Test-Conflict {
    Start-Subject
    Check-Copy $sourceText
    Input-Key '^{END}'
    $lock=$null
    $outside=$sourceHash
    try{
        switch($case) {
            'same-size' {
                $external=$sourceText.Replace('Exact A','Exact B')
                [IO.File]::WriteAllText("$scratch/new",$external)
                if([IO.FileInfo]::new($note).Length -ne [IO.FileInfo]::new("$scratch/new").Length){throw 'Not same size'}
                [IO.File]::Replace("$scratch/new",$note,"$scratch/competitor-backup")
                Require-File "$scratch/competitor-backup" $sourceHash
                $outside=Get-Sha $external
            }
            'external' {
                $external='External Привет'
                [IO.File]::WriteAllText($note,$external)
                $outside=Get-Sha $external
            }
            'deleted' {[IO.File]::Delete($note)}
            'rename' {[IO.File]::Move($note,"$vault/Other.md")}
            'locked' {$lock=[IO.File]::Open($note,'Open','Read',[IO.FileShare]::ReadWrite)}
        }
        Check-External
        Paste-Literal $tail
        Input-Key '^s' 140
        $generation=Observe-Draft $edited 'first'
        Wait-Check 'save rejected' {(Log-Count 'Save blocked:') -ge 1}
        Check-Copy $edited
        Check-Veto
        Check-External
        Save-Frame 'veto'
    }finally{if($lock){$lock.Dispose()}}
    if($case -eq 'locked'){
        if((Log-Count 'os error 32') -lt 1){throw 'No sharing violation in log'}
        Save-Bytes $note $edited
        Require-None
        Stop-Subject
        Start-Subject
        Check-Copy $edited
        Stop-Subject
        return
    }
    Kill-Subject 'after-rejected-save'
    Require-Lease $slot $false
    Check-External
    Start-Subject
    $review=Open-Draft $edited 'reopened'
    if ((Observe-Draft $edited 'read-only') -ne $generation){throw 'Viewing consumed a draft generation'}
    Check-External
    Kill-Subject 'after-first-restore'
    Require-Lease $slot $false
    Start-Subject
    $review=Open-Draft $edited 'again'
    & {
        $hwnd=$review
        Input-Key '^{END}'; Input-Key 'q'
    }
    $next=Observe-Draft ($edited+'q') 'second'
    if($next -le $generation){throw 'Replacement generation not newer'}
    Kill-Subject 'after-new-checkpoint'
    Require-Lease $slot $false
    Start-Subject
    $review=Open-Draft ($edited+'q') 'latest'
    Check-External
    Send-Close $review
    Wait-Check 'review closed' {![S5Gui]::IsWindowVisible($review)}
    Stop-Subject
    $last=Read-Draft
    if($last.generation -ne $next -or $last.text -cne ($edited+'q')){throw 'Recovered bytes disappeared'}
    Require-Lease $slot $false
    Check-External
}
function Test-CheckpointDenied {
    Start-Subject
    $lock=[IO.File]::Open($note,'Open','Read',[IO.FileShare]::ReadWrite)
    try{
        Input-Key '^{END}'; Paste-Literal $tail
        Input-Key '^s' 50
        $first=Observe-Draft $edited 'published'
        $draftLock=[IO.File]::Open("$slot/draft.json",'Open','Read',[IO.FileShare]::ReadWrite)
        try{
            Input-Key 'z'
            Input-Key '^s' 150
            Check-Veto
            Check-Copy ($edited+'z')
            if((Observe-Draft $edited 'previous') -ne $first){throw 'Previous checkpoint not preserved'}
            Require-File $note $sourceHash
            Save-Frame 'checkpoint-denied'
        }finally{$draftLock.Dispose()}
        Input-Key '^s'
        $second=Observe-Draft ($edited+'z') 'unblocked'
        if($second -le $first){throw 'Failed to recover after denial'}
    }finally{$lock.Dispose()}
    Save-Bytes $note ($edited+'z')
    Require-None
    Stop-Subject
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Threading;
public class Hold : IDisposable {
 [DllImport("user32.dll")] static extern bool OpenClipboard(IntPtr handle);
 [DllImport("user32.dll")] static extern bool CloseClipboard();
 [DllImport("user32.dll")] public static extern IntPtr GetOpenClipboardWindow();
 [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
 static extern IntPtr CreateWindowExW(uint ex,string kind,string text,uint style,
   int x,int y,int width,int height,IntPtr parent,IntPtr menu,IntPtr instance, IntPtr param);
 [DllImport("user32.dll",SetLastError=true)] static extern bool DestroyWindow(IntPtr window);
 public IntPtr Window;
 volatile bool acquired,closed;
 ManualResetEvent signal=new ManualResetEvent(false),release=new ManualResetEvent(false);
 Thread t;
 public Hold() {
   t=new Thread(()=>{
      Window=CreateWindowExW(0,"STATIC","S6 test lock",0,0,0,0,0,(IntPtr)(-3),
          IntPtr.Zero,IntPtr.Zero,IntPtr.Zero);
      acquired=Window!=IntPtr.Zero && OpenClipboard(Window);
      signal.Set();
      if(acquired){release.WaitOne(12000); closed=CloseClipboard();}
      if(Window!=IntPtr.Zero) DestroyWindow(Window);
   }){IsBackground=true};
   t.Start();
   if(!signal.WaitOne(5000)||!acquired)throw new Exception("No clipboard lock");
 }
 public void Dispose(){
   release.Set();
   if(!t.Join(5000)||!closed)throw new Exception("Failed releasing clipboard");
   signal.Dispose();
   release.Dispose();
 }
}
'@
function Test-Clipboard {
    Start-Subject
    Check-Copy $sourceText
    foreach($key in '^c','^x','^v'){
        Set-Clip 'unavailable'
        $logged=Log-Count 'Clipboard write failed; selection retained'
        $blocked=[Hold]::new()
        try{
            if([Hold]::GetOpenClipboardWindow() -ne $blocked.Window){throw 'Missing clipboard owner'}
            Write-Observation 'locked' @{hwnd=$blocked.Window.ToInt64();pid=[S5Gui]::Owner($blocked.Window);driver=$PID}
            $number=[Tracker]::GetClipboardSequenceNumber()
            if([Tracker]::OpenClipboard([IntPtr]::Zero)){
                [void][Tracker]::CloseClipboard()
                throw 'No concurrent exclusion'
            }
            Assert-Focus
            $vk=[byte][char]$key.ToUpper()[1]
            [S5Gui]::keybd_event(17,0,0,[UIntPtr]::Zero)
            try{
                [S5Gui]::keybd_event($vk,0,0,[UIntPtr]::Zero)
                [S5Gui]::keybd_event($vk,0,2,[UIntPtr]::Zero)
            }finally{[S5Gui]::keybd_event(17,0,2,[UIntPtr]::Zero)}
            Start-Sleep -Milliseconds 1150
            Assert-Focus
            if([Hold]::GetOpenClipboardWindow() -ne $blocked.Window){throw 'Lock was released early'}
            if($key -ne '^v'){
                Wait-Check 'positive refusal' {(Log-Count 'Clipboard write failed; selection retained') -gt $logged} 5
                Save-Frame ("refusal"+$key[1])
            }
            if([Tracker]::GetClipboardSequenceNumber() -ne $number){throw 'Clipboard changed while held'}
        }finally{$blocked.Dispose()}
        Write-Observation 'clipboard-busy' @{chord=$key;sequence=$number}
        Check-Copy $sourceText -Current
        Check-Copy $sourceText
        Require-File $note $sourceHash
    }
    Save-Frame 'busy-source'
    Input-Key '^{END}'; Paste-Literal $tail
    Save-Bytes $note $edited
    Require-None
    Stop-Subject
}

. "$PSScriptRoot/portable.ps1"
. "$PSScriptRoot/boundaries.ps1"
. "$PSScriptRoot/storage.ps1"
function Write-Summary {
    $s=[ordered]@{pin=$pin;planned=@($planned);results=$reportCases}
    $s|ConvertTo-Json -Depth 9|Set-Content "$report/summary.json" -Encoding utf8NoBOM
}
Write-Summary
foreach($fixture in $planned){
    New-Isolate $fixture
    $script:slot=$null
    $script:queued=$null
    Write-Host "Running $fixture"
    $row=[ordered]@{status='INCOMPLETE';start=[DateTime]::UtcNow.ToString('o')}
    $reportCases[$case]=$row
    Write-Summary
    try {
        $sourceText=$plain
        if($case -in 'checkpoint','pre-replace','installed'){
            $sourceText+=("`r`n"+('b'*97))*1760
        }
        $sourceHash=Get-Sha $sourceText
        $edited=$sourceText+$tail
        $note=Join-Path $vault $label
        $gifHash=(Get-FileHash "$PSScriptRoot/Beacon.gif").Hash
        Copy-Item "$PSScriptRoot/Beacon.gif" $vault
        [IO.File]::WriteAllText($note,$sourceText)
        Write-Observation 'note-fixture' @{case=$case;note=$note;source=$sourceHash;attachment=$gifHash}
        if($case -ne 'space'){New-Session @($label)}
        switch($case) {
            {$_ -in 'locked','same-size','external','rename','deleted'} {Test-Conflict}
            'checkpoint-denied' {Test-CheckpointDenied}
            'clipboard' {Test-Clipboard}
            'preferences' {Test-Preferences}
            {$_ -in 'session-broken','session-future','session-duplicate'} {Test-BadSession}
            {$_ -in 'session-retry','session-conflict'} {Test-SessionAction}
            'draft-malformed' {Test-BadDraft}
            {$_ -in 'pre-replace','installed'} {Test-SaveInterrupt}
            'checkpoint' {Test-DraftInterrupt}
            'folder' {Test-FolderInterrupt}
            'denied' {Test-Denied}
            'space' {Test-LimitedStorage}
            default {throw 'Unknown probe'}
        }
        Require-File "$vault/Beacon.gif" $gifHash
        if($proc -and !$proc.HasExited){throw 'Probe failed to retire process'}
        $row.status='PASS'
    }catch{
        $row.status='FAILED'
        $row.message=$_.Exception.Message
        $row.source=$_.ScriptStackTrace
        Write-Host "Failed $case ($($row.message))"
    }finally{
        try{
            Save-Diagnostics
            Copy-Item -Recurse -LiteralPath $vault -Destination "$out/final-vault"
        }finally{
            $row.end=[DateTime]::UtcNow.ToString('o')
            Write-Summary
        }
    }
}
foreach($entry in $reportCases.Keys){if($reportCases[$entry].status -ne 'PASS'){throw "$entry failed"}}

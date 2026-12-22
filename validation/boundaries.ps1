# Interrupt a single authenticated child process only. The observer sees external
# filesystem milestones, never application internals or durability barriers.
Add-Type @'
using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
public class Boundary {
    public string start,trigger,finish,error,witness;
    private Thread t;
    private Process child;
    private ManualResetEvent ready=new ManualResetEvent(false);
    public Boundary(int id, string exe, string mode, string path, long length) {
        child=Process.GetProcessById(id);
        if (!string.Equals(child.MainModule.FileName,exe,StringComparison.OrdinalIgnoreCase)) throw new Exception("Wrong image");
        var handle=child.Handle;
        t=new Thread(()=>{
          try{
            var elapsed=Stopwatch.StartNew();
            start=DateTime.UtcNow.ToString("O");
            using var observer=mode=="checkpoint" ? new FileSystemWatcher(path):null;
            var created=new System.Threading.Tasks.TaskCompletionSource<string>();
            if(observer!=null) {
                observer.NotifyFilter=NotifyFilters.FileName;
                observer.Created+=(sender,e)=>{
                    if(e.Name!="draft.json" && e.Name!="lease") created.TrySetResult(e.Name);
                };
                observer.Error+=(sender,e)=>created.TrySetException(e.GetException());
                observer.EnableRaisingEvents=true;
            }
            ready.Set();
            while(elapsed.Elapsed.TotalSeconds<14 && !child.HasExited) {
              if(mode=="installed") {
                 var f=new FileInfo(path);
                 if(f.Exists && f.Length==length) witness="new length";
              } else if(mode=="checkpoint") {
                 if(!created.Task.Wait(13500))throw new Exception("Staging creation not observed");
                 witness=created.Task.Result;
              } else if(Directory.Exists(path)) witness="directory observed";
              if(witness!=null) {
                 trigger=DateTime.UtcNow.ToString("O");
                 child.Kill();
                 if(!child.WaitForExit(6000))throw new Exception("Exit timeout");
                 finish=DateTime.UtcNow.ToString("O");
                 return;
              }
              if(elapsed.ElapsedMilliseconds>250)Thread.Sleep(1);
              else Thread.Yield();
            }
            throw new Exception("Boundary not observed");
          } catch(Exception e) {error=e.Message;}
        }) {IsBackground=true};
        t.Start();
        if(!ready.WaitOne(5000))throw new Exception("Failed to arm");
    }
    public void Wait() {
       if(!t.Join(22000))throw new Exception("No observation");
       child.Dispose();
       ready.Dispose();
    }
}
'@
function Cut-At([string]$path,[string]$key,[long]$length=0) {
    Assert-Focus
    if($proc.Path -ine $binary -or (Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'Wrong PID'}
    $watch=[Boundary]::new($proc.Id,$binary,$case,$path,$length)
    $message=''
    try {Input-Key $key 0}catch{$message=$_.Exception.Message}finally{$watch.Wait()}
    Write-Observation 'boundary' @{id=$proc.Id;armed=$watch.start;trigger=$watch.trigger;path=$path;witness=$watch.witness
       command=$key;send_error=$message;finish=$watch.finish;error=$watch.error}
    if($watch.error -or !$watch.finish -or !$proc.HasExited){throw "Unobserved interruption $case $($watch.error)"}
    Stop-Meter
    $state=Read-Session
    if(!$state -or $state.version -ne 5 -or $state.vault.current -cne $vault -or $state.tabs.Count -ne 1 -or $state.tabs[0] -cne $label -or $state.active -ne 0){
        throw 'Session corrupt after interruption'
    }
    Copy-Item $session "$out/interrupted-session.json"
    Copy-Item -Recurse "$install/data/profile" "$out/interrupted-profile"
    Copy-Item -Recurse $vault "$out/interrupted-vault"
}
function Test-SaveInterrupt {
    Start-Subject
    Check-Copy $sourceText
    Input-Key '^{END}'; Input-Key 'x' 45
    $desired=$sourceText+'x'
    $length=[Text.Encoding]::UTF8.GetByteCount($desired)
    $journal=Join-Path $vault ('.nxmd-save-'+(Get-Sha $label.ToLowerInvariant()).ToLowerInvariant())
    if($case -eq 'pre-replace'){
        Cut-At $journal '^s'
    }else{
        Cut-At $note '^s' $length
    }
    $now=Read-SmokeSnapshot $note -Hash
    $newHash=Get-Sha $desired
    $savedDraft=Read-Draft
    $present=Test-Path $journal
    $trace=[ordered]@{journal=$present;atTarget=$now;draft=!!$savedDraft;old=$sourceHash;new=$newHash}
    foreach($part in 'target.json','editor','displaced'){
        if(Test-Path "$journal/$part"){$trace[$part]=Read-SmokeSnapshot "$journal/$part" -Hash}
    }
    Write-Observation 'interrupt-snapshot' $trace
    if($now -notin @($sourceHash,$newHash)){throw 'Torn or missing target after interruption'}
    if($case -eq 'installed' -and $now -cne $newHash){throw 'Installed bytes differ'}
    if($now -eq $sourceHash -and !$savedDraft){throw 'No draft after observed save journal'}
    if($savedDraft){
        if($savedDraft.text -cne $desired){throw 'Unexpected interrupted draft'}
        Require-Lease $slot $false
    }
    if($trace.editor -and $trace.editor -cne $newHash){throw 'Unexpected editor stage'}
    if($trace.displaced -and $trace.displaced -cne $sourceHash){throw 'Unexpected displaced stage'}
    Start-Subject
    Check-Copy (Read-SmokeSnapshot $note)
    Save-Frame 'reopened-interruption'
    if($savedDraft){
        $r=Open-Draft $desired 'after-interruption'
        Send-Close $r
        Wait-Check 'review dismissal' {![S5Gui]::IsWindowVisible($r)}
    }
    Stop-Subject
    Require-File $note $now
    if($savedDraft -and (Read-Draft).text -cne $desired){throw 'Draft consumed on restart'}
    if($present -and !(Test-Path $journal)){throw 'Pending journal consumed on restart'}
    foreach($part in 'target.json','editor','displaced'){
        if($trace[$part]){Require-File "$journal/$part" $trace[$part]}
    }
}
function Test-DraftInterrupt {
    Start-Subject
    Input-Key '^{END}'
    $lock=[IO.File]::Open($note,'Open','Read',[IO.FileShare]::ReadWrite)
    try{
        Paste-Literal $tail
        Input-Key '^s' 50
        $first=Observe-Draft $edited 'before'
        Wait-Check 'first veto' {(Log-Count 'Save blocked:') -gt 0}
        # Only the checkpoint slot is watched. Triggering on staging creation
        # can leave either committed generation depending on kill scheduling.
        Cut-At $slot 'y'
    }finally{$lock.Dispose()}
    $draft=Read-Draft
    Require-Lease $slot $false
    if(!$draft -or $draft.text -cnotin @($edited,($edited+'y'))){throw 'Missing committed draft'}
    if(($draft.generation -eq $first) -ne ($draft.text -ceq $edited)){throw 'Wrong draft generation'}
    Require-File $note $sourceHash
    Start-Subject
    $r=Open-Draft $draft.text 'checkpoint'
    Send-Close $r
    Wait-Check 'review closed' {![S5Gui]::IsWindowVisible($r)}
    Stop-Subject
    Require-File $note $sourceHash
    if((Read-Draft).text -cne $draft.text){throw 'Reopening consumed committed generation'}
}
function Test-FolderInterrupt {
    $old="$vault/00Original"; $new="$vault/01Moved"
    [void](New-Item -ItemType Directory -Force "$old/deep")
    Copy-Item "$PSScriptRoot/Beacon.gif" "$old/deep/image.gif"
    $body="# Contained`r`n`r`n![Local](image.gif)"
    [IO.File]::WriteAllText("$old/deep/Local.md",$body)
    Start-Subject
    Check-Copy $sourceText
    Send-Keys '^+e';Send-Keys '{HOME}';Send-Keys '{F2}'
    Set-FieldText '01Moved'
    Input-Key '^a'
    Check-Copy '01Moved' -Current
    Save-Frame 'proposed'
    Cut-At $new '{ENTER}'
    foreach($stage in 'after','restart'){
        if($stage -eq 'restart'){
            Start-Subject
            Check-Copy $sourceText
            Save-Frame 'restarted'
            Stop-Subject
        }
        if(Test-Path $old){throw 'Old path remains'}
        Require-File "$new/deep/Local.md" (Get-Sha $body)
        Require-File "$new/deep/image.gif" $gifHash
        Require-File $note $sourceHash
        if(@(Get-ChildItem "$config/recovery-v1" -File -Recurse -Filter draft.json).Count){throw 'Unexpected draft'}
    }
}

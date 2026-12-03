"""Install a diagnostic vault-switch observer in a disposable copy of the audit driver."""
from pathlib import Path

path = Path("scripts/audit/f4-interaction.ps1")
source = path.read_text()
begin = source.index("function Switch-Vault(")
end = source.index("function Save-Exact(", begin)
switch = source[begin:end]
before = " Key '^o'"
assert switch.count(before) == 1
# Freeze the expectation before the gesture. Arm the directory watch immediately
# before the native confirmation which can publish, excluding earlier dialog activity.
switch = switch.replace(before, """ $publication = $null
 if(!$cancel){
  $priorJson=Read-SmokeSnapshot $session
  $expectedJson=Get-ExpectedSwitchJson $priorJson ([NativeSmoke]::LongPath($vault))
 }
 try {
""" + before)
confirm = "  [void][NativeSmoke]::SendMessage($btn,0xF5,"
assert switch.count(confirm) == 1
switch = switch.replace(confirm, "  $publication=[B08Publication]::new($session)\n" + confirm)
pred = "Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'"
assert switch.count(pred) == 1
switch = switch.replace(pred, "Wait-Until {$publication.Consume() -and (Test-PublishedSwitch $session $expectedJson)} 'switch persisted'")
if "stored=(Current).vault" in switch:
    switch = switch.replace("stored=(Current).vault", "storedBeforeGesture=if(!$cancel){($priorJson|ConvertFrom-Json).vault}")
assert switch.endswith("}\n")
switch = switch[:-2] + " }finally{if($publication){$publication.Dispose()}}\n}\n"
source = source[:begin] + switch + source[end:]
definition = r""". "$PSScriptRoot/b08/session-expectation.ps1"
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Threading;
public sealed class B08Publication : IDisposable {
    readonly FileSystemWatcher watch;
    int seen, failed;
    public B08Publication(string path) {
        watch = new FileSystemWatcher(Path.GetDirectoryName(path), Path.GetFileName(path));
        watch.NotifyFilter = NotifyFilters.FileName;
        watch.Renamed += (s,e) => {
            if (String.Equals(e.FullPath,path,StringComparison.OrdinalIgnoreCase))
                Interlocked.Exchange(ref seen,1);
        };
        watch.Error += (s,e) => Interlocked.Exchange(ref failed,1);
        watch.EnableRaisingEvents = true;
    }
    public bool Consume() {
        if (Volatile.Read(ref failed)!=0) throw new IOException("Session directory observation failed");
        return Interlocked.Exchange(ref seen,0)!=0;
    }
    public void Dispose() {watch.Dispose();}
}
'@
"""
path.write_text(definition + source)

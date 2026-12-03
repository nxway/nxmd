"""Install a diagnostic vault-switch observer in a disposable copy of the audit driver."""
from pathlib import Path

path = Path("scripts/audit/f4-interaction.ps1")
source = path.read_text()
begin = source.index("function Switch-Vault(")
end = source.index("function Save-Exact(", begin)
switch = source[begin:end]
before = " Key '^o'"
assert switch.count(before) == 1
# Cancel still has no publication requirement. The timed oracle below still
# parses the real session, including its canonical path, after a rename.
switch = switch.replace(before, """ $publication = if(!$cancel){[B08Publication]::new($session)}
 try {
""" + before)
pred = "Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'"
assert switch.count(pred) == 1
switch = switch.replace(pred, pred.replace("{(Current)", "{$publication.Consume() -and (Current)"))
# Standard-account diagnostic telemetry also opened the target after confirmation.
# Timestamp the last stable receipt before the gesture and label its provenance.
if "stored=(Current).vault" in switch:
    switch = switch.replace(" $publication =", " $priorVault=(Current).vault\n $publication =")
    switch = switch.replace("stored=(Current).vault", "storedBeforeGesture=$priorVault")
assert switch.endswith("}\n")
switch = switch[:-2] + " }finally{if($publication){$publication.Dispose()}}\n}\n"
source = source[:begin] + switch + source[end:]
definition = r"""Add-Type -TypeDefinition @'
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

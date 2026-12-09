"""Prepare controlled copies of the pinned native drivers. Preserve upstream oracles."""
import hashlib
import json
from pathlib import Path


MEMORY = Path('memory/scripts')
INITIATIVE = Path('initiative/scripts')


def replace(source, old, new):
    if source.count(old) != 1:
        raise ValueError(f'expected one occurrence of {old!r}')
    return source.replace(old, new)


def write(path, source):
    path.write_text(source, encoding='utf-8', newline='\n')
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    stamps = {}
    # Close-App has already verified the real exit code when it reaches disposal.
    # Join the optional memory reader while its shared Process object is still valid.
    path = MEMORY / 'audit/f4-lab.ps1'
    source = path.read_text(encoding='utf-8')
    dispose = ' $app.Dispose(); $script:app=$null'
    source = replace(source, dispose, " if ('MemWatch' -as [type]) { [MemWatch]::Finish() }\n" + dispose)
    stamps[str(path)] = write(path, source)
    path = MEMORY / 'memory/original.ps1'
    original = path.read_text(encoding='utf-8')
    styles = "$(if($Replicate%2){@('formatted','plain')}else{@('plain','formatted')})"
    for style in ('plain', 'formatted'):
        name = path.with_name(f'original-{style}.ps1')
        one = replace(original, styles, f"@('{style}')")
        one = replace(one, "private=$app.PrivateMemorySize64;", "cpu_ms=$app.TotalProcessorTime.TotalMilliseconds;handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;")
        stamps[str(name)] = write(name, one)
    path = MEMORY / 'memory/scaling.ps1'
    one = replace(path.read_text(encoding='utf-8'), "small {'10-plain','100-plain','256-plain','512-plain','1024-plain'}", "small {'100-plain'}")
    one = replace(one, "phase=$phase;private=", "phase=$phase;cpu_ms=$app.TotalProcessorTime.TotalMilliseconds;handles=$app.HandleCount;threads=$app.Threads.Count;private=")
    stamps['scaling-100.ps1'] = write(path.with_name('scaling-100.ps1'), one)
    path = INITIATIVE / 'windows-find.ps1'
    source = path.read_text(encoding='utf-8')
    source = replace(source, '$i -lt 12;', '$i -lt 20;')
    source = replace(source, '$watch.Elapsed.TotalSeconds -lt 20', '$watch.Elapsed.TotalSeconds -lt 15')
    source = replace(source, '$i -in -1,5,11', '$i -in -1,5,11,19')
    for array, op in [('queries','query-ink'), ('reveals','reveal-ink'), ('rapid','rapid-ink')]:
        old = 'if($i -ge 0){$' + array + '+=$timer.Elapsed.TotalMilliseconds}'
        source = replace(source, old, '''$elapsed=$timer.Elapsed.TotalMilliseconds
    @{index=$i;op='OP';ms=$elapsed} | ConvertTo-Json -Compress | Add-Content (Join-Path $resultDir 'actions.jsonl')
    if($elapsed -gt 15000){throw '15 s watchdog: OP'}
    '''.replace('OP', op) + old.replace('$timer.Elapsed.TotalMilliseconds', '$elapsed'))
    source = replace(source, 'bytes=([IO.FileInfo]$note).Length;', 'fixture_sha256=$before;bytes=([IO.FileInfo]$note).Length;')
    stamps[str(path)] = write(path, source)
    path = INITIATIVE / 'windows-smoke.ps1'
    source = path.read_text(encoding='utf-8')
    # The retained source/ink oracle runs on a shipping package with default product logging.
    source = replace(source, "$env:NXMD_DIAGNOSTICS='verbose'", "Remove-Item Env:NXMD_DIAGNOSTICS -ErrorAction SilentlyContinue")
    source = replace(source, "$before = (Get-FileHash $note -Algorithm SHA256).Hash", """$before = (Get-FileHash $note -Algorithm SHA256).Hash
@{sha=$before;bytes=(Get-Item $note).Length;executable=(Get-FileHash $exe).Hash} | ConvertTo-Json | Set-Content (Join-Path $resultDir 'fixture.json')""")
    anchor = " -RedirectStandardError (Join-Path $resultDir 'stderr.txt')"
    source = replace(source, anchor, anchor + '''
    $sensor=Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList "-NoProfile -File `"$env:MEMORY_LAB/scripts/audit/f4-sample.ps1`" -TargetPid $($process.Id) -Executable `"$exe`" -Csv `"$($resultDir.FullName)/resources.csv`" -Seconds 1800"
    @{pid=$process.Id;start=$process.StartTime.ToUniversalTime().ToString('o');screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString()} | ConvertTo-Json | Set-Content (Join-Path $resultDir 'process.json')''')
    source = replace(source, '    if (Test-Path $logDir)', "    if ($sensor) { $sensor.WaitForExit(); if ($sensor.ExitCode -ne 0) { throw 'Find resource sampler failed' } }\n    if (Test-Path $logDir)")
    stamps[str(path)] = write(path, source)
    Path('evidence/adapted-sources.json').write_text(json.dumps(stamps, indent=2), encoding='utf-8')


if __name__ == '__main__':
    main()

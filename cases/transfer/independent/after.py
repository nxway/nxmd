"""Supplementary walk only. Keep the approved terminal and require recording progress beyond it."""
from pathlib import Path
from prepare import HERE, instrument

def guard(text, record):
    needle = f"Wait-RecordingWitness ${record} $scratch $pml terminal"
    if text.count(needle) != 1:
        raise ValueError("Missing or repeated terminal")
    lines = text.splitlines(keepends=True)
    i = next(i for i,s in enumerate(lines) if needle in s)
    indent = lines[i].split('Wait-')[0]
    # The unindexed terminal in run 50799204445 was sampled immediately
    # before termination. Wait one settle interval, then require a fresh
    # GUID to be visible *as well as* the actual terminal. This progress
    # test can never substitute for the closed PML and CSV terminal check.
    wait = """$guard = [ordered]@{}
Start-Sleep -Milliseconds 500
try {
    Wait-RecordingWitness $guard $scratch $pml ready @([IO.Path]::GetFileName($OWNER.terminal.path))
} finally {
    $OWNER.guard = $guard.ready
}
if (!$OWNER.guard.observed -or $OWNER.guard.requested -le $OWNER.terminal.observed -or
    $OWNER.guard.path -eq $OWNER.terminal.path) {throw 'Post-terminal recording progress absent'}"""
    lines[i+1:i+1] = [indent+s+'\n' for s in wait.replace('OWNER', record).splitlines()]
    return ''.join(lines)

def main():
    scratch = Path('footprint-raw')
    scripts = HERE.parent / 'scripts'
    template = instrument(scripts)   # checks the exact pinned observer files
    original = scratch/'extended.ps1'
    if template != original.read_text(encoding="utf-8"):
        raise ValueError('Workload mismatch')
    source = (scripts/'footprint/qualify.ps1').read_text(encoding="utf-8")
    isolated = source.replace('$PSScriptRoot/', '$PSScriptRoot/../scripts/footprint/')
    route = '$PSScriptRoot/../scripts/footprint/qualify.ps1'
    if template.count(route) != 1:
        raise ValueError('Qualification route changed')
    driver = template.replace(route, '$PSScriptRoot/guarded-qualify.ps1')
    for path, body in [('guarded-qualify.ps1', guard(isolated, 'record')),
                       ('guarded-walk.ps1', guard(driver, 'identity'))]:
        with (scratch/path).open("x", encoding='utf-8', newline='\n') as out:
            out.write(body)

if __name__ == '__main__':
    main()

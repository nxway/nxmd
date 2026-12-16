from pathlib import Path
import runpy, os, json,subprocess
from difflib import unified_diff
from hashlib import sha256

trace=Path('trace')
trace.mkdir()
target='770f35aeaa06ed91183f47f980325ebcde69db28'
pkg=runpy.run_path('.github/ci/package.py')
a=json.loads(pkg['api']('artifacts/16893180036'))
assert a['workflow_run']['id']==49559950229 and a['workflow_run']['head_sha']==target and str(a['workflow_run']['repository_id'])==os.environ['GITHUB_REPOSITORY_ID']
assert a['name']=='nxmd-windows-x64-v0.4.0-alpha-'+target and not a['expired'] and a['id']==16893180036
digest,exe=pkg['extract'](pkg['api']('artifacts/16893180036/zip'),a,Path('artifacts'),target,'0.4.0-alpha')
assert digest=='16be67778de75be6fc141cc4e4dfd0eed690a02f155378086f3dcdf9fc8ef1bc'
assert exe=='b1b16d51421e2f6c43d51c23e9b748fa6b59bf0b4adb1eb1c926c5b3fee66fa4'
assert subprocess.check_output(['git','rev-parse','HEAD^^'],text=True).strip()==target
subprocess.run(['git','diff','--exit-code',target,'--','scripts','tests','.github/ci'],check=True)
(trace/'identity.json').write_text(json.dumps(dict(run=49559950229,artifact=a['id'],driver=os.environ['GITHUB_SHA'],product=target,zip=digest,executable=exe)))
# Add timestamp markers only. Original observations and scores execute in place.
ps=Path('scripts/windows-smoke.ps1')
qa=Path('scripts/windows-selection-smoke.ps1')
def patch(path,changes):
 src=path.read_text(encoding='utf-8')
 out=src
 for anchor,before,after in changes:
  assert out.count(anchor)==1,anchor
  out=out.replace(anchor,before+anchor+after)
 assert [x for x in unified_diff(src.splitlines(),out.splitlines()) if x.startswith('-') and not x.startswith('---')]==[]
 path.write_text(out, encoding='utf-8')
mark=lambda n:f'[ValObserve]::Mark({n})\n'
bind="""Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class ValObserve {
    [DllImport(@"DLLPATH")] public static extern void Begin(IntPtr h);
    [DllImport(@"DLLPATH")] public static extern void Mark(int n);
    [DllImport(@"DLLPATH")] public static extern void Finish();
}
'@
""".replace('DLLPATH',str(Path('observe.dll').resolve()))
patch(ps,[("$ErrorActionPreference = 'Stop'",bind,''),
 ('    $g.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)\n','    '+mark(7),'    '+mark(8)),
 ('    $env:NXMD_DIAGNOSTICS=$previousDiagnostics','    [ValObserve]::Finish()\n','')])
patch(qa,[("Open-EditorFixture 2 '03 Table.md'\nforeach","""[ValObserve]::Begin($mainWindow)
Read-SmokeSnapshot (Join-Path $config 'session.json') | Set-Content trace/before.json
""",''),
 ('    [void][EditorSmokeWindow]::MoveWindow($mainWindow,0,0,$width,760,$true)\n','    [ValObserve]::Mark($width)\n','    '+mark(1)),
 ('        [SelectionQA]::Wheel($mainWindow,-18)\n','        [ValObserve]::Mark($width+$cycle)\n','        '+mark(3)),
 ('        [SelectionQA]::Wheel($mainWindow,36)\n','        '+mark(4),'        '+mark(5)),
 ('        $shot=Capture-Images "qa-grid-$width-$cycle.png"\n','        '+mark(6),'        '+mark(9)),
 ('if ((Get-FileHash $tableTest).Hash -ne $tableHash)',"""[ValObserve]::Finish()
Read-SmokeSnapshot (Join-Path $config 'session.json') | Set-Content trace/after.json
""",'')])
(trace/'instrumentation.diff').write_bytes(subprocess.check_output(['git','diff','--','scripts']))

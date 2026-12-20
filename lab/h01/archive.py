"""Only launch the specific Actions ZIP identified by pin.json."""
import json, os, runpy, shutil, subprocess
from pathlib import Path
assert __debug__ and os.environ['GITHUB_REPOSITORY']=='nxway/nxmd'
driver = subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert driver == os.environ['GITHUB_SHA'] == os.environ['GITHUB_WORKFLOW_SHA']
ev=Path('evidence')
ev.mkdir()
pin=json.loads(Path('lab/h01/pin.json').read_bytes())
(ev/'pin.json').write_text(json.dumps(dict(pin,driver=driver),indent=2))
pkg=runpy.run_path('.github/ci/package.py')
api=pkg['api']
run=json.loads(api(f"runs/{pin['run']}"))
assert run['id']==pin['run'] and run['head_sha']==pin['source'] and run['path']=='.github/workflows/windows.yml'
assert run['repository']['id']==1453714810
meta=json.loads(api(f"artifacts/{pin['artifact']}"))
(ev/'artifact.json').write_text(json.dumps(meta,indent=2))
assert meta['id']==pin['artifact'] and not meta['expired']
assert meta['name']=='nxmd-windows-x64-v0.4.0-alpha-'+pin['source']
w=meta['workflow_run']
assert w['repository_id']==1453714810 and w['id']==pin['run'] and w['head_sha']==pin['source']
source=Path('archive')
digest=pkg['extract'](api(f"artifacts/{pin['artifact']}/zip"),meta,source,pin['source'],'0.4.0-alpha')
assert digest==(pin['zip'],pin['exe'])
assert not (source/'data').exists()
for f in source.iterdir():
    if f.is_file() and (f.suffix.lower() in ('.md','.json') or f.name in ('SHA256.txt','commit.txt')):
        shutil.copy(f,ev/f.name)
print(driver,pin,digest)

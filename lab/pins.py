from pathlib import Path
import runpy,json,os
assert os.environ['RUNNER_ENVIRONMENT']=='github-hosted'
ci=runpy.run_path('.github/ci/package.py')
p=Path('lab/switch/pins.json')
pins=json.loads(p.read_bytes())
root=Path('evidence')
root.mkdir(exist_ok=True)
for k in ('V','C'):
 t=pins[k]
 source=t['source']
 run=json.loads(ci['api']('runs/'+str(t['run'])))
 assert run['head_sha']==source and run['conclusion']=='success' and run['path']=='.github/workflows/windows.yml'
 a=json.loads(ci['api']('artifacts/'+str(t['artifact'])))
 assert a['workflow_run']['head_sha']==source and a['workflow_run']['id']==t['run'] and a['id']==t['artifact']
 assert str(a['workflow_run']['repository_id'])==os.environ['GITHUB_REPOSITORY_ID'] and not a['expired']
 assert a['name']=='nxmd-windows-x64-v0.4.0-alpha-'+source
 assert ci['extract'](ci['api']('artifacts/'+str(t['artifact'])+'/zip'),a,Path(k),source,'0.4.0-alpha')==(t['zip'],t['exe'])
 (root/(k+'-archive.json')).write_text(json.dumps(a,indent=2))
 print(k, t)
Path('probes.json').write_bytes(p.read_bytes())
(root/'pins.json').write_bytes(p.read_bytes())

from pathlib import Path
import runpy, os, json
kit=runpy.run_path(".github/ci/package.py")
out=Path('evidence')
out.mkdir()
pins=json.loads(Path('review/packages.json').read_text())
for label,p in pins.items():
    item=json.loads(kit['api']("artifacts/"+str(p['artifact'])))
    origin=item['workflow_run']
    assert item['id']==p['artifact'] and not item['expired']
    assert origin['id']==p['run'] and origin['head_sha']==p['source']
    assert str(origin['repository_id'])==os.environ['GITHUB_REPOSITORY_ID']
    assert item['name']=='nxmd-windows-x64-v0.4.0-alpha-'+p['source']
    zip_sha,exe_sha=kit['extract'](kit['api']("artifacts/"+str(p['artifact'])+"/zip"),item,Path(label),p['source'],'0.4.0-alpha')
    assert zip_sha==p['zip'] and exe_sha==p['exe']
    (out/(label+'.json')).write_text(json.dumps(dict(package=p,driver=os.environ['GITHUB_SHA'],run=os.environ['GITHUB_RUN_ID']),indent=2))

"""Verify the independently pinned Windows run, driver and both subjects."""
import json, os, re, runpy, subprocess, tomllib
from pathlib import Path
package = runpy.run_path('.github/ci/package.py')
api, require = package['api'], package['require']
env = os.environ
def git(*args):
    return subprocess.check_output(['git', *args], text=True).strip()
pin = json.loads(Path('verification/pin.json').read_text())
driver = git('rev-parse', 'HEAD')
require(env['GITHUB_REPOSITORY'] == 'nxway/nxmd' and env['GITHUB_RUN_ATTEMPT'] == '1'
        and driver == env['GITHUB_SHA'] == env['GITHUB_WORKFLOW_SHA'], 'Unexpected driver or attempt')
require(git('rev-parse','HEAD^') == pin['source'], 'Wrong source parent')
changes = git('diff','--name-only','HEAD^','HEAD').splitlines()
require(changes and all(f == '.github/workflows/windows.yml' or f.startswith('verification/') for f in changes), 'Driver-only change required')
prior=json.loads(Path('verification/prior.json').read_text())
require(pin['version'] == tomllib.loads(Path('Cargo.toml').read_text())['package']['version'], 'Wrong Cargo version')
for subject, a in [('current',pin),('prior',prior)]:
    if subject=='prior' and env.get('TRACK')!='performance':
        continue
    run=json.loads(api(f"runs/{a['run']}"))
    require(run['repository']['id']==1453714810 and run['id']==a['run']
            and run['path']=='.github/workflows/windows.yml' and run['head_sha']==a['source']
            and run['run_attempt']==(2 if subject=='current' else a['attempt']) and run['event']=='push' and run['conclusion']=='success', 'Run mismatch')
    # Only the failed functional job and aggregate continued. Authenticate build attempt 1 separately.
    if subject=='current':
        jobs=json.loads(api(f"runs/{a['run']}/attempts/1/jobs?per_page=100"))
        require(len(jobs['jobs'])==jobs['total_count'],'Incomplete attempt 1')
        build,=[j for j in jobs['jobs'] if j['name']=='build']
        require(build['run_id']==a['run'] and build['id']==164602966301 and build['head_sha']==a['source']
                and build['run_attempt']==a['attempt']==1 and build['conclusion']=='success','Build mismatch')
        require(run['head_branch']=='fix/sec-01-locked-dependencies' and run['run_attempt']==2,'Aggregate mismatch')
    item=json.loads(api(f"artifacts/{a['artifact']}"))
    owner=item['workflow_run']
    require(item['id']==a['artifact'] and not item['expired']
            and item['name']==f"nxmd-windows-x64-v{a['version']}-{a['source']}"
            and owner['repository_id']==1453714810 and owner['id']==a['run']
            and owner['head_sha']==a['source'], 'Artifact mismatch')
    dest=Path(subject)
    digest=package['extract'](api(f"artifacts/{a['artifact']}/zip"),item,dest,a['source'],a['version'])
    require(digest==(a['zip'],a['exe']) and not (dest/'data').exists(), 'Unexpected archived package')
    record=dict(a,driver=driver,observedRun=env['GITHUB_RUN_ID'], aggregateAttempt=run['run_attempt'], aggregateConclusion=run['conclusion'])
    root=Path('results')
    root.mkdir(exist_ok=True)
    (root/(subject+'.json')).write_text(json.dumps(record,indent=2))
    print(record)

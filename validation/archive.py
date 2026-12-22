"""Driver-only authentication of the archived paired optimized and S6 development builds."""
import json
import os
import sys
from pathlib import Path
import runpy
import subprocess

env = os.environ
parent = json.loads(Path('validation/pin.json').read_bytes())
baseline = sys.argv[1:] == ['--baseline']
pin = json.loads(Path('validation/s6.json').read_bytes()) if baseline else parent
package = runpy.run_path('.github/ci/package.py')
api, require = package['api'], package['require']
driver = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
require(env['GITHUB_REPOSITORY'] == 'nxway/nxmd' and env['GITHUB_RUN_ATTEMPT'] == '1'
        and driver == env['GITHUB_SHA'] == env['GITHUB_WORKFLOW_SHA'], 'Unexpected driver or attempt')
require(subprocess.check_output(['git', 'rev-parse', 'HEAD^'], text=True).strip() == parent['source'],
        'Wrong product parent')
subprocess.run(['git', 'diff', '--exit-code', 'HEAD^', 'HEAD', '--', 'scripts', '.github/ci', 'Cargo.toml', 'Cargo.lock', 'vendor', 'assets', 'src', 'tests', 'docs'], check=True)
run = json.loads(api(f"runs/{pin['run']}"))
require(run['repository']['id'] == 1453714810 and run['id'] == pin['run']
        and run['path'] == '.github/workflows/windows.yml' and run['head_sha'] == pin['source']
        and run['run_attempt'] == pin['attempt'] and run['event'] == 'push' and ((not baseline and run['status'] in ('queued','in_progress')) or run['conclusion']=='success') and run['head_branch']==('main' if baseline else parent['branch']), 'Source run mismatch')
jobs = json.loads(api(f"runs/{pin['run']}/jobs"))['jobs']
build, = [j for j in jobs if j['name']=='build' and j['head_sha']==pin['source']]
require(build['conclusion']=='success' and any(v['name']=='Upload Windows executable' and v['conclusion']=='success' for v in build['steps']), 'Unauthenticated build')
item = json.loads(api(f"artifacts/{pin['artifact']}"))
owner = item['workflow_run']
require(item['id'] == pin['artifact'] and not item['expired']
        and item['name'] == 'nxmd-windows-x64-v0.4.0-alpha-' + pin['source']
        and owner['repository_id'] == 1453714810 and owner['id'] == pin['run']
        and owner['head_sha'] == pin['source'], 'Artifact mismatch')
dest = Path('baseline' if baseline else 'artifacts')
digest = package['extract'](api(f"artifacts/{pin['artifact']}/zip"), item, dest, pin['source'], '0.4.0-alpha')
require(digest == (pin['zip'], pin['exe']) and not (dest/'data').exists(), 'Unexpected archived package')
result = Path('authentication')
result.mkdir(parents=True, exist_ok=True)
receipt = dict(pin, driver=driver, observedRun=env['GITHUB_RUN_ID'], originalAttempt=run['run_attempt'])
print(json.dumps(receipt))
(result/('prior.json' if baseline else 'archive.json')).write_text(json.dumps(receipt, indent=2), encoding='utf-8')

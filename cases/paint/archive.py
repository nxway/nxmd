"""Driver-only authentication of the archived paired SEC-01 and prior exFAT builds."""
import json
import os
import sys
from pathlib import Path
import runpy
import subprocess

env = os.environ
parent = json.loads(Path('validation/pin.json').read_bytes())
baseline = sys.argv[1:] == ['--baseline']
pin = json.loads(Path('validation/s5.json').read_bytes()) if baseline else parent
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
        and run['run_attempt'] == (pin['attempt'] if baseline else 2) and run['event'] == 'push' and run['conclusion']=='success' and run['head_branch']==('fix/exfat-vault-and-icons' if baseline else 'fix/sec-01-locked-dependencies'), 'Source run mismatch')
if not baseline:
    # Separate origin of package from the release run's aggregate continuation.
    path = f"runs/{pin['run']}/attempts/1/jobs?per_page=100"
    jobs = json.loads(api(path))
    require(len(jobs['jobs']) == jobs['total_count'], 'Incomplete original jobs')
    build, = [j for j in jobs['jobs'] if j['name'] == 'build']
    require(build['run_id']==pin['run'] and build['id']==164602966301 and build['head_sha']==pin['source']
            and build['run_attempt']==pin['attempt']==1 and build['conclusion']=='success', 'Original package build mismatch')
item = json.loads(api(f"artifacts/{pin['artifact']}"))
owner = item['workflow_run']
require(item['id'] == pin['artifact'] and not item['expired']
        and item['name'] == 'nxmd-windows-x64-v0.5.0-beta-' + pin['source']
        and owner['repository_id'] == 1453714810 and owner['id'] == pin['run']
        and owner['head_sha'] == pin['source'], 'Artifact mismatch')
dest = Path('baseline' if baseline else 'artifacts')
digest = package['extract'](api(f"artifacts/{pin['artifact']}/zip"), item, dest, pin['source'], '0.5.0-beta')
require(digest == (pin['zip'], pin['exe']) and not (dest/'data').exists(), 'Unexpected archived package')
result = Path('authentication')
result.mkdir(parents=True, exist_ok=True)
receipt = dict(pin, driver=driver, observedRun=env['GITHUB_RUN_ID'], originalAttempt=pin['attempt'], aggregateAttempt=run['run_attempt'])
print(json.dumps(receipt))
(result/('prior.json' if baseline else 'archive.json')).write_text(json.dumps(receipt, indent=2), encoding='utf-8')

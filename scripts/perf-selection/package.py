"""Verify the Actions metadata and bytes of the archived, integrated shipping package."""
from pathlib import Path
import hashlib
import json
import zipfile

root=Path('probe-results/meta')
record=json.loads((root/'artifact.json').read_bytes())
source='33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5'
expected_zip='ccba676167f1ea96dd8ec2f94cc63385e758d87fbabeec94c01e5010fc7a13f2'
expected_exe='01e67eaccef2427eafcac025dcb15bf1ad71336aeefc33c2d57bc659deb8d0fd'
assert record['id']==16204512557 and record['workflow_run']['id']==48139647636
assert record['workflow_run']['head_sha']==source and not record['expired']
path=Path('integrated.zip')
digest=hashlib.sha256(path.read_bytes()).hexdigest()
assert digest==expected_zip and record['digest']=='sha256:'+digest
with zipfile.ZipFile(path) as z:
    assert z.testzip() is None
    meta=json.loads(z.read('package.json').decode('utf-8-sig'))
    assert z.read('commit.txt').decode('utf-8-sig').strip()==meta['commit']==source
    assert meta['target']=='x86_64-pc-windows-msvc' and meta['authenticode']=='NotSigned'
    assert hashlib.sha256(z.read('nxmd.exe')).hexdigest()==meta['executable_sha256']==expected_exe
    z.extractall('release-under-test')
(root/'package.json').write_text(json.dumps({'archive_sha256':digest,**meta},indent=2))

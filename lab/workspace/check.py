"""Offline cross-checks. No requirement for the original Windows machine."""
import hashlib, json, re, runpy, subprocess, sys
from pathlib import Path
if not __debug__: raise RuntimeError('Assertions required')
if len(sys.argv)!=1: raise SystemExit('Run check.py without arguments')
runpy.run_path('verify.py',run_name='__main__')
r=Path('results')
for name,n in [('attempt1/windows',21),('windows',22),('linux',20)]:
    rows=[json.loads(line) for line in (r/(name+'.jsonl')).read_bytes().splitlines()]
    byid={o['name']:o for o in rows}
    assert len(byid)==len(rows)==n and not any('failure' in row for row in rows)
    persistent=byid['persistent']['events']
    assert [row['result'] for row in persistent]==['retry']*4+['blocked','saved']
    assert persistent[-1]['ack']==501
    for case in ('external','directory','midflush','redirect','hardlink','deleted','same-bytes-new-id'):
        assert all(e['result']=='conflict' and e['pubs']==0 for e in byid[case]['events'])
    for stage in ('created','written','synced','published'):
        case=byid['kill-'+stage]
        assert case['exit']!=0 and (case['before']==case['after'])==(stage!='published')
    for case in rows:
        if 'session' in case:
            n0=int(case['session']['tabs'][1].split('.')[0])
            assert case['session']==dict(active=n0%2,recent=[f'C:/Fixture/Vault{n0%2}'],
                vault=f'C:/Fixture/Vault{n0%2}',tabs=['東京.md',f'{n0}.md'],
                sidebar_width=256+n0%80,sidebar_visible=n0%3!=0)
    if name=='windows':
        assert json.loads((r/'volume.json').read_bytes())['FileSystem']=='NTFS'
        assert byid['ntfs-acl']['create_winerror']==5
        for c in ('sharing','share-delete'):
            assert byid[c]['events'][0]['error'][1]==5
    print(name,n,'receipts')
gpui=(r/'gpui.txt').read_text()
assert gpui.count('LAB ')==28 and '2 passed; 0 failed' in gpui
assert 'PreviousVault' in (r/'attempt1/previous-vault.txt').read_text()
assert '1 passed; 0 failed' in (r/'restart.txt').read_text()
assert len(json.loads((r/'model.json').read_bytes()))==77
assert len(json.loads((r/'policies.json').read_bytes())['negative'])==18
for row in json.loads((r/'metadata.json').read_bytes())['samples']:
    assert row['threads_after']==1 and row['retired']
    assert row['publications']==22 and row['offers']==54
    for field in row.values():
        if isinstance(field,dict):
            assert field['n']==len(field['ms']) and field['max']==max(field['ms'])
print('model, policies, metadata and GPUI receipts checked')

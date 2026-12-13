"""Offline independent review. Arguments are Windows release ZIP and independent replay ZIP."""
from pathlib import Path
from zipfile import ZipFile
from datetime import datetime
import hashlib, json, struct, sys
if not __debug__: raise RuntimeError("Enable assertions")
root = Path(__file__).parent
manifest = json.loads((root / 'github.json').read_bytes())
source = '20db44feb1e19282c353d400d381d921fbf3989d'
driver = 'f7b730a7cdc43a207638c0cef0a4e28f9d7637c2'
arch = 'e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e'
exe = 'bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
def sha(blob):
    return hashlib.sha256(blob).hexdigest()
def pairs(values):
    out = dict(values)
    assert len(out) == len(values)
    return out
def load(raw):
    return json.loads(raw,object_pairs_hook=pairs)
def archive(idx,workflow,commit):
    meta = manifest[idx]
    assert meta['workflow_run']['id'] == workflow and meta['workflow_run']['head_sha'] == commit
    f = Path(sys.argv[idx+1])
    assert f.stat().st_size == meta['size_in_bytes']
    assert 'sha256:'+sha(f.read_bytes()) == meta['digest']
    with ZipFile(f) as z:
        assert len(z.namelist()) == len(set(z.namelist()))
        assert z.testzip() is None
        return {k:z.read(k) for k in z.namelist()}

release = archive(0,49056082516,source)
assert manifest[0]['digest'] == 'sha256:'+arch and manifest[0]['id'] == 16652400263
assert release['commit.txt'].decode().strip() == source
meta = load(release['package.json'])
assert meta['target']=='x86_64-pc-windows-msvc' and meta['commit']==source
assert meta['product']=='nxmd' and meta['version']=='0.4.0-alpha'
img=release['nxmd.exe']
assert sha(img)==meta['executable_sha256']==exe and exe.upper().encode() in release['SHA256.txt']
assert img[:2] == b'MZ' and struct.unpack_from('<4sH',img,struct.unpack_from('<I',img,60)[0])==(b'PE\x00\x00',0x8664)
print('x64, release, ZIP and EXE verified',source,arch,exe)
replay = archive(1,49159097906,driver)
rows=[load(s) for s in replay['zone.jsonl'].splitlines()]
assert len(set(s['at'] for s in rows))==len(rows)
assert all(s['route']=='dialogs' and s['seed']=='different' for s in rows)
times=[datetime.fromisoformat(s['at']) for s in rows]
assert sorted(times)==times
data=pairs([(row['stage'],row['data']) for row in rows])
names=('ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect')
def state(s):
    assert s['keyExists'] and set(s['values'])==set(names)
    values=[]
    for name in names:
        entry=s['values'][name]
        n=entry['unsigned']
        assert type(n) is int and n in (0,1)
        assert entry==dict(exists=True,type='DWord',unsigned=n,hex='0x%08X'%n)
        values.append(str(n))
    return ''.join(values)
observed={}
for event in rows:
    d=event['data']
    if isinstance(d,dict) and 'values' in d:
        observed[event['stage']]=state(d)
        print(event['at'],event['stage'],state(d),d['lastWrite'])
print('process',data['process'],'exit',data['exit'])
assert manifest[1]['id']==16694764080
assert manifest[1]['digest']=='sha256:cd0256dc326608a699a32af65266ade3934fe371723cc1f1053348d7923c14ee'
env=data['environment']
assert (env['head'],env['source'],env['archive'],env['executable'],int(env['run']))==(driver,source,arch,exe,49159097906)
before='beforeLaunch launched beforeSettings beforeExportMouseDown'.split()
after='exportModal exportConfirm afterExport beforeImport beforeImportMouseDown importModal importConfirm afterImport beforeExit afterExit'.split()
assert list(observed)==['original']+before+after
assert observed['original']=='1110'
assert all(observed[s]=='0001' and data[s]==data['beforeLaunch'] for s in before)
assert all(observed[s]=='1110' and data[s]==data['afterExit'] for s in after)
assert int(data['beforeExportMouseDown']['lastWrite'])<int(data['exportModal']['lastWrite'])
timestamp={s['stage']:datetime.fromisoformat(s['at']) for s in rows}
assert timestamp['beforeLaunch']<datetime.fromisoformat(data['process']['start'])<timestamp['launched']
for policy in [data['policyBefore'],data['policyAfter']]:
    missing={'exists':False,'type':None,'unsigned':None,'hex':None}
    for hive in ['HKEY_CURRENT_USER','HKEY_LOCAL_MACHINE']:
        for k in ['machineOnly','localMachineOnly']:
            assert policy[hive][k]['values']=={'Security_HKLM_only':missing}
        assert policy[hive]['policyZoneMap']['values']==dict.fromkeys(names,missing)
    zero={'exists':True,'type':'DWord','unsigned':0,'hex':'0x00000000'}
    assert policy['machineZoneMap']['values']==dict(zip(names,[missing,missing,zero,zero]))
pid=data['process']['pid']
assert pid==7164
assert data['exit']==dict(code=0,pid=pid,source='controlledx',sha256=sha(b'controlledx').upper())
assert data['negativeControl']==dict(source='controlledx',observed='1110',expected='1110')
obs=load(replay['portable/observations.jsonl'])
assert (obs['pid'],obs['frame'],obs['executable_sha256'].lower())==(pid,'applied',exe)
initial,export,incoming,saved=[load(replay['portable/'+s+'.json']) for s in ['initial','export','import','imported']]
assert initial['custom']==export['colors'] and len(initial['custom'])==61
assert initial['base']==export['base'] and export['version']==1
assert initial['custom']['canvas']=='#171717'
assert incoming['colors']==saved['custom']==dict(initial['custom'],canvas='#243728',selection_rgba='#9370EC6A')
print('Negative control reproduced. No claim about import alone or effective zone policy.')

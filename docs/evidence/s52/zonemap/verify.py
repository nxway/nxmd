"""Read-only cross-check of the two frozen matrices. No registry calls."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import sys
import zipfile

ROOT = Path(__file__).resolve().parent
NAMES = ['ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect']
VECTORS = {'missing':'----','matching':'1110','different':'0001'}
PRODUCT = '20db44feb1e19282c353d400d381d921fbf3989d'
ZIP = 'e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e'
EXE = 'bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
RUNS = {49149658219:'e1dcc7c6aa3c82ce0187d378d49b3f35afdac05f',
        49150009197:'7270e18fe6c9f49d2fb1fc03fe754b0ff72664ac'}

def unique(rows):
    assert len(dict(rows))==len(rows)
    return dict(rows)

def decode(data):
    return json.loads(data,object_pairs_hook=unique)

def vector(key,names=NAMES):
    assert key['keyExists'] or key['lastWrite'] is None
    assert set(key['values'])==set(names)
    result=''
    for name in names:
        item=key['values'][name]
        if not item['exists']:
            assert item==dict(exists=False,type=None,unsigned=None,hex=None)
            result+='-'
        else:
            assert key['keyExists'] and item['type']=='DWord'
            data=item['unsigned']
            assert type(data)==int and data in (0,1) and item['hex']==f'0x{data:08X}'
            result+=str(data)
    return result

def policy(p):
    for hive in ('HKEY_CURRENT_USER','HKEY_LOCAL_MACHINE'):
        assert vector(p[hive]['policyZoneMap'])=='----'
        for key in ('machineOnly','localMachineOnly'):
            assert vector(p[hive][key],['Security_HKLM_only'])=='-'
    assert vector(p['machineZoneMap'])=='--00'

def read(folder,file,seed,route):
    rows=[decode(s) for s in (folder/file).read_bytes().splitlines()]
    assert all(r['seed']==seed and r['route']==route for r in rows)
    d=unique([(r['stage'],r['data']) for r in rows])
    clock={r['stage']:r['at'] for r in rows}
    assert sorted(clock.values())==list(clock.values())
    for k in ('policyBefore','policyAfter'): policy(d[k])
    assert vector(d['original'])==vector(d['restored'])=='1110'
    assert all(v['keyExists'] for v in d.values() if isinstance(v,dict) and 'values' in v)
    if seed=='matching':
        assert d['original']==d['restored']

    return d,clock

def shell(folder,seed):
    d,t=read(folder,'shell.jsonl',seed,'shell')
    assert d['process']['apartment']=='STA' and d['result']=={'hr':0}
    assert d['process']['head']==RUNS[49150009197]
    assert t['prepared']<t['beforeCOM']<t['afterCOM']<t['afterParse']<t['afterRelease']
    for k in ('prepared','beforeCOM','afterCOM'): assert vector(d[k])==VECTORS[seed]
    for k in ('afterParse','afterRelease'): assert vector(d[k])=='1110'
    return d['process']['pid']

def check(item):
    folder=ROOT/item['name']
    experiment,seed,route=folder.name.split('-')
    direct=experiment=='direct'
    v=VECTORS[seed]
    d,t=read(folder,'zone.jsonl',seed,route)
    env=d['environment']
    assert int(env['run'])==item['run'] and RUNS[item['run']]==env['head']
    assert env['archive']==ZIP and env['executable']==EXE and env['source']==PRODUCT
    assert env['host']=='github-hosted'
    pid=d['process']['pid']
    assert d['exit']['pid']==pid and d['exit']['code']==0
    source=b'controlledx' if route=='dialogs' else b'controlled'
    assert hashlib.sha256(source).hexdigest()==d['exit']['sha256'].lower()
    assert vector(d['beforeLaunch'])==v and vector(d['afterExit'])=='1110'
    assert t['beforeLaunch']<d['process']['start']<t['launched']<t['beforeExit']<t['afterExit']
    assert vector(d['launched'])==(v if direct else '1110')
    if not direct and seed!='matching':
        updated=int(d['launched']['lastWrite'])
        start=datetime.fromisoformat(d['process']['start'])
        assert int(d['beforeLaunch']['lastWrite'])<updated
        assert datetime.fromtimestamp((updated-116444736000000000)/1e7,timezone.utc)<start
    if route=='dialogs':
        for k in ('beforeSettings','beforeExport'):
            assert vector(d[k])==(v if direct else '1110')
        for k in ('afterExport','beforeImport','afterImport','beforeExit'):
            assert vector(d[k])=='1110'
        assert t['beforeExport']<t['afterExport']<t['beforeImport']<t['afterImport']<t['beforeExit']
        initial,export,imported,final=[decode((folder/'portable'/(s+'.json')).read_bytes())
                                       for s in ('initial','export','import','imported')]
        assert initial['custom']==export['colors'] and len(initial['custom'])==61
        assert imported['colors']==final['custom']==dict(initial['custom'],canvas='#243728',selection_rgba='#9370EC6A')
        observed=decode((folder/'portable/observations.jsonl').read_bytes())
        assert observed['pid']==pid and observed['executable_sha256'].lower()==EXE
        assert observed['frame']=='applied'
    out=dict(name=folder.name,pid=pid,states={k:vector(d[k]) for k in d if isinstance(d[k],dict) and 'values' in d[k]})
    if direct:
        assert d['beforeLaunch']==d['launched']==d['beforeSettings']==d['unassisted']==d['prepared']==d['beforeExport']
        assert d['afterExport']==d['beforeImport']==d['afterImport']==d['afterExit']
        assert t['enabled']<t['beforeExport']<t['afterExport']
        if seed=='missing':
            # Preserve the absent loss receipt. Positive rows survive a failed
            # stop, but they cannot establish completeness or an exact total.
            assert 'loss' not in d and t['afterExport']<t['stopError']
            assert 'ControlTrace 4201' in d['stopError']
            out['coverage']='partial, loss unknown'
        else:
            assert t['afterExport']<t['loss'] and 'stopError' not in d
            assert d['loss'][:3]==[0]*3
            out['coverage']='zero loss reported during export interval'
        witness=d['witness']
        assert witness['joined']==8 and witness['otherIds']==0
        assert [x['name'] for x in witness['sets']]==NAMES*2
        for e in witness['sets']:
            assert e['matchedOpen']['destination']=='ZoneMap'
            assert e['matchedOpen']['thread']==e['thread']
            assert t['beforeExport']<=e['matchedOpen']['when']<=e['utc']<=t['afterExport']
            assert (e['pid'],e['type'],e['bytes'],e['status'])==(pid,'4','4','0')
            assert e['priorSizeCaptured']==e['dataSizeCaptured']=='0'
        assert len({x['matchedOpen']['when'] for x in witness['sets']})==2
        out.update(shell_pid=shell(folder,seed),observed_sets=8,off_pid_discarded=witness['otherPids'])
    elif 'witnessError' in d:
        assert seed=='different' and route=='dialogs' and '4201' in d['witnessError']
        out['witness']='unavailable, ControlTrace 4201'
    else:
        assert d['witness']['joined']==0
        assert len(d['witness']['sets'])==(0 if route=='launch' else 8)
        out['witness']='no positive key join'
    return out

if __name__=='__main__':
    if not __debug__: raise RuntimeError('Assertions required')
    archives=decode((ROOT/'archives.json').read_bytes())
    assert {a['name'] for a in archives}=={f'{r}-{s}-{t}' for s in VECTORS for r,t in
                  [('zone','launch'),('zone','dialogs'),('direct','dialogs')]} and len(archives)==9
    if len(sys.argv)>1:
        for a in archives:
            path=Path(sys.argv[1])/(a['name']+'.zip')
            assert path.stat().st_size==a['bytes']
            assert 'sha256:'+hashlib.sha256(path.read_bytes()).hexdigest()==a['zip']
            with zipfile.ZipFile(path) as z:
                assert z.testzip() is None
                for n in z.namelist():
                    if not n.endswith('/'): assert z.read(n)==(ROOT/a['name']/n).read_bytes()
    print(json.dumps([check(i) for i in archives],indent=2))

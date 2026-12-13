"""Verify retained evidence of a failed feasibility gate. Does not launch Windows."""
from datetime import datetime
import hashlib
import itertools
import json
from pathlib import Path
import zipfile

HERE = Path(__file__).parent
KEYS = ['ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect']
SEEDS = {'matching':'1110','missing':'----','different':'0001'}
PRODUCT = '20db44feb1e19282c353d400d381d921fbf3989d'
ARCHIVE = 'e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e'
EXE = 'bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
RUNS = {49159246981:'8b73a535df72fd43bd53a14bcfc2ad0eb7393578',
        49159503328:'1d53818b57e2f4adca5e390b34f9cb71ba75b120',
        49159601393:'d3a0630078f9ac8ced1958fc469986a8f91f8da3',
        49159723352:'7c9516ed78ffcea7027ff760812d72ccbc63b9fb'}

def sha(b):
    return hashlib.sha256(b).hexdigest()

def unique(pairs):
    assert len(pairs)==len(dict(pairs))
    return dict(pairs)

def read(raw):
    return json.loads(raw,object_pairs_hook=unique)

def vector(state, names=KEYS):
    values=state['values']
    assert set(values)==set(names)
    result=''
    for name in names:
        entry=values[name]
        if entry['exists']:
            d=entry['unsigned']
            assert type(d) is int and d in (0,1)
            assert state['keyExists'] and entry==dict(exists=True,type='DWord',unsigned=d,hex=f'0x{d:08X}')
            result+=str(d)
        else:
            assert entry==dict(exists=False,type=None,unsigned=None,hex=None)
            result+='-'
    return result

def policy(p):
    for hive in ('HKEY_CURRENT_USER','HKEY_LOCAL_MACHINE'):
        c=p[hive]
        assert vector(c['policyZoneMap'])=='----'
        for name in ('machineOnly','localMachineOnly'):
            assert vector(c[name],['Security_HKLM_only'])=='-'
    assert vector(p['machineZoneMap'])=='--00'

def read_native(raw,route,owner,partial):
    rows=[line.split('\t') for line in raw.decode().splitlines()]
    assert rows.pop(0)==['owner',str(owner)]
    if not partial:
        assert rows.pop(-2)==['exactPath','1']
    stages=['beforeCOM','afterCOM']
    if route=='pidl':
        stages+=['beforeParse','afterParse','beforeFolder','afterFolder']
    stages+=(['beforeOptions','afterOptions'] if route=='open' else ['beforeName','afterName'])
    stages+=['beforeShow']
    if not partial:
        stages+=['afterShow','afterResult','released']
    assert [r[0] for r in rows]==stages
    assert [int(r[1]) for r in rows]==sorted(int(r[1]) for r in rows)
    result={}
    expected='0001'
    for name,_,*values in rows:
        if name in ('afterParse','afterShow'):
            expected='1110'
        assert values==['0:4:4:0x0000000'+d for d in expected]
        result[name]=expected
    return result

def check_receipt(entry):
    run=entry['run']
    assert entry['filename']==str(run)+'-'+entry['name']+'.zip'
    assert RUNS[run]==entry['commit']
    path=HERE/'archives'/entry['filename']
    assert 'sha256:'+sha(path.read_bytes())==entry['sha']
    with zipfile.ZipFile(path) as a:
        assert len(a.namelist())==len(set(a.namelist())) and a.testzip() is None
        files={name:a.read(name) for name in a.namelist()}
    rows=[read(s) for s in files['zone.jsonl'].splitlines()]
    data=unique([(r['stage'],r['data']) for r in rows])
    times={r['stage']:datetime.fromisoformat(r['at']) for r in rows}
    assert sorted(times.values())==list(times.values())
    env=data['environment']
    assert int(env['run'])==run and env['head']==RUNS[run] and env['host']=='github-hosted'
    assert env['build']=='20261207.335.1' and env['os']=='10.0.26100.0' and env['urlmon'].startswith('11.00.26100.33296 ')
    state={s:vector(d) for s,d in data.items() if isinstance(d,dict) and 'values' in d}
    pid=data['process']['pid']
    owner=data['modal']['actualOwner']
    assert data['modal']['pid']==pid and owner and not data['modal']['enabled']
    assert times['beforeLaunch']<datetime.fromisoformat(data['process']['start'])<times['visible']
    assert state['original']=='1110'
    policy(data['policyBefore'])
    partial=run==49159601393
    reference=entry['name'].startswith('reference-')
    out=dict(run=run,job=entry['job'],pid=pid,case=entry['name'],workflow=entry['result'],states=state)
    if reference:
        _,seed,route,choice=entry['name'].split('-')
        assert run==(49159246981 if seed=='different' and choice=='confirm' else 49159503328)
        assert env['source']==PRODUCT and env['archive']==ARCHIVE and env['executable']==EXE
        assert data['beforeLaunch']==data['launched']==data['beforeSettings']==data['beforeAction']
        assert times['beforeAction']<times['visible']
        assert data['assigned']['decision']==choice and data['modal']['parent']==owner
    else:
        _,route=entry['name'].split('-')
        seed,choice='different','confirm'
        assert env['source'].lower()=='5f9bcd417d41e7919004e9806485f364959932204990203233547303f9525783'
        out['native']=read_native(files['native.tsv'],route,owner,partial)
        out['standalone_exe']=env['executable'].lower()
    assert all(r['seed']==seed and r['route']==route for r in rows)
    assert state['beforeLaunch']==SEEDS[seed]
    assert state['visible']==(SEEDS[seed] if route in ('open','import') else '1110')
    if partial:
        assert entry['result']=='failure' and data['failure']['error']=='Wrong dialog owner or input enabled'
        assert data['modal']['parent']==0 and 'exit' not in data and state['errorState']=='1110'
        out['result']='interrupted at placeholder comparison'
        return out
    policy(data['policyAfter'])
    assert data['exit']['code']==0 and data['exit']['pid']==pid
    checkpoints=['visible','beforeFields','beforeNavigate','afterNavigate','beforeFilename','beforeDecision','returned','afterExit']
    assert [times[k] for k in checkpoints]==sorted(times[k] for k in checkpoints)
    assert all(state[k]=='1110' for k in checkpoints[1:])
    fields=data['initialFields']
    nav=data['navigation']
    assert nav['address']==nav['requested']
    assert data['decision']['choice']==choice and data['decision']['pid']==pid
    save=route not in ('open','import')
    assert data['decision']['saving']==save
    leaf='explicit.json' if save else 'incoming.json'
    assert data['filename']==dict(actual=leaf,requested=leaf)
    assert data['decision']['path']==nav['address']+'\\'+leaf
    assert files['initial.png'] and files['navigated.png']
    if route=='absolute':
        assert fields['address']=='Documents' and fields['suggestion']==fields['desiredFolder']+'\\NXMD-theme'
    elif save:
        assert fields['address']==fields['desiredFolder'] and fields['address'].endswith('\\trace-install')
        assert fields['suggestion']=='NXMD-theme'
    else:
        assert fields['address']=='Documents'
    out['initial']=fields
    if not reference:
        assert data['screen']['exactReturnedPath'] and entry['result']=='success'
        assert data['screen']['observedReference']==(route!='absolute')
        out['result']='rejected, changed user values'
        return out
    note=b'controlledx'
    assert data['exit']['sha256'].lower()==sha(note) and data['exit']['source']==note.decode()
    assert state['beforeExit']=='1110' and data['verified']['palette']==61
    assert data['verified']['destination']==(save and choice=='confirm')
    def palette(stem):
        return read(files['portable/'+stem+'.json'])
    start=palette('initial')
    changed=palette('import')['colors']
    assert len(start['custom'])==61
    assert changed==dict(start['custom'],canvas='#243728',selection_rgba='#9370EC6A')
    assert data['verified']['input'].lower()==sha(files['portable/import.json'])
    if save and choice=='confirm':
        assert palette('export')['colors']==start['custom']
    after='initial'
    if not save and choice=='confirm':
        after='imported'
        assert palette(after)['custom']==changed
    assert data['verified']['settings'].lower()==sha(files['portable/'+after+'.json'])
    painted=read(files['portable/observations.jsonl'])
    assert painted['pid']==pid and painted['hwnd']==owner and painted['executable_sha256'].lower()==EXE
    assert painted['frame']==('applied' if after=='imported' else 'dismissed')
    if run==49159246981 and save:
        assert entry['result']=='failure' and data['failure']['error']=='Initial directory or filename did not match'
        assert times['exit']<times['failure']
    else:
        assert entry['result']=='success'
    assert data['decision']['initialOK']==(not save)
    out['result']={'different':'overwrite','missing':'initialization','matching':'equal endpoints'}[seed]
    return out

if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Assertions required')
    entries=read((HERE/'manifest.json').read_bytes())
    ref={'reference-'+'-'.join(k) for k in itertools.product(SEEDS,['export','import'],['cancel','confirm'])}
    assert len(entries)==len({r['artifact'] for r in entries})==18
    assert {r['name'] for r in entries if r['run'] in (49159246981,49159503328)}==ref
    for run in (49159601393,49159723352):
        assert {r['name'] for r in entries if r['run']==run}=={'alternative-'+k for k in ('pidl','absolute','open')}
    print(json.dumps([check_receipt(r) for r in entries],indent=2))

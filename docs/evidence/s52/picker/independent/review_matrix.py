"""Offline screen adjudication. Supply archives/ of unmodified ZIPs, optionally cases/ to compare extracted members."""
import hashlib, json, sys, zipfile, itertools
from pathlib import Path
if not __debug__: raise RuntimeError("Enable assertions")
sha=lambda b:hashlib.sha256(b).hexdigest()
runs={'49159246981':'8b73a535df72fd43bd53a14bcfc2ad0eb7393578','49159503328':'1d53818b57e2f4adca5e390b34f9cb71ba75b120','49159601393':'d3a0630078f9ac8ced1958fc469986a8f91f8da3','49159723352':'7c9516ed78ffcea7027ff760812d72ccbc63b9fb'}
seed={'different':'0001','matching':'1110','missing':'----'}
names=['ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect']
def unique(pairs):
    p=list(pairs)
    assert len(dict(p))==len(p)
    return dict(p)
def load(blob):return json.loads(blob,object_pairs_hook=unique)
def vector(row):
    assert set(row['values'])==set(names)
    out=''
    for n in names:
        v=row['values'][n]
        if v['exists']:
            x=v['unsigned']
            assert type(x)==int and x in [0,1] and row['keyExists']
            assert v==dict(exists=True,type='DWord',unsigned=x,hex='0x%08X'%x)
            out+=str(x)
        else:
            assert v==dict(exists=False,type=None,unsigned=None,hex=None)
            out+='-'
    return out
def check(a):
    with zipfile.ZipFile(a) as z:
        assert z.testzip() is None
        files=unique((k,z.read(k)) for k in z.namelist() if not k.endswith('/'))
    if len(sys.argv)>2:
        for k,b in files.items():assert (Path(sys.argv[2])/a.stem/k).read_bytes()==b
    entries=[load(b) for b in files['zone.jsonl'].splitlines()]
    assert sorted(e['at'] for e in entries)==[e['at'] for e in entries]
    r=unique((e['stage'],e['data']) for e in entries)
    tag=entries[0]['seed']; route=entries[0]['route']
    assert all((e['route'],e['seed'])==(route,tag) for e in entries)
    env=r['environment'];run=str(env['run'])
    assert env['head']==runs[run] and env['host']=='github-hosted' and env['build']=='20261207.335.1'
    for k in ['policyBefore','policyAfter']:
        if k not in r:
            assert run=='49159601393' and k=='policyAfter'
            continue
        p=r[k]
        for h in ('HKEY_CURRENT_USER','HKEY_LOCAL_MACHINE'):
            assert vector(p[h]['policyZoneMap'])=='----'
            for root in ('localMachineOnly','machineOnly'):
                assert not p[h][root]['values']['Security_HKLM_only']['exists']
        assert vector(p['machineZoneMap'])=='--00'
    v={k:vector(d) for k,d in r.items() if isinstance(d,dict) and 'values' in d}
    pid=r['process']['pid'];m=r['modal'];owner=m['actualOwner']
    assert m['pid']==pid and owner and not m['enabled'] and owner!=m['hwnd']
    assert v['original']=='1110' and v['beforeLaunch']==seed[tag]
    assert v['visible']==(seed[tag] if route in ['import','open'] else '1110')
    before=['beforeLaunch','launched','beforeSettings','beforeAction']
    for k in before:
        if k in v: assert r[k]==r['beforeLaunch']
    assert all(t=='1110' for k,t in v.items() if k not in before+['visible'])
    summary=dict(archive=a.name,sha256=sha(a.read_bytes()),pid=pid,owner=owner,states=v)
    if 'failure' in r:summary['failure']=r['failure']['error']
    if route in ['export','import']:
        assert env['archive']=='e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e'
        assert env['executable']=='bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
        assert env['source']=='20db44feb1e19282c353d400d381d921fbf3989d'
        assert all(k in v for k in before) and m['parent']==owner
        action=r['assigned']['decision']
        assert a.stem==f'{run}-reference-{tag}-{route}-{action}'
        assert r['exit']['sha256'].lower()==sha(b'controlledx') and r['exit']['source']=='controlledx'
        initial=load(files['portable/initial.json'])
        verify=r['verified']
        assert verify['palette']==len(initial['custom'])==61
        exp=route=='export' and action=='confirm'
        imp=route=='import' and action=='confirm'
        assert verify['destination']==exp==('portable/export.json' in files)
        assert verify['input'].lower()==sha(files['portable/import.json'])
        assert verify['settings'].lower()==sha(files['portable/imported.json' if imp else 'portable/initial.json'])
        if exp: assert initial['custom']==load(files['portable/export.json'])['colors']
        if imp: assert load(files['portable/imported.json'])['custom']==load(files['portable/import.json'])['colors']
        if exp and tag=='different':assert summary['failure']=='Initial directory or filename did not match'
        else:assert 'failure' not in r
    else:
        assert a.stem==f'{run}-alternative-{route}' and tag=='different'
        assert env['source'].lower()=='5f9bcd417d41e7919004e9806485f364959932204990203233547303f9525783'
        native=unique(line.split('\t',1) for line in files['native.tsv'].decode().splitlines())
        assert int(native['owner'])==owner
        points={}
        for k,text in native.items():
            if k in ('owner','exactPath'):continue
            vals=text.split('\t')[1:]
            assert len(vals)==4 and all(s in ['0:4:4:0x00000000','0:4:4:0x00000001'] for s in vals)
            points[k]=''.join(s[-1] for s in vals)
        summary['native']=points
        assert points['beforeCOM']==points['afterCOM']=='0001'
        if route=='pidl':assert points['beforeParse']=='0001' and points['afterParse']=='1110'
        assert points['beforeShow']==('1110' if route=='pidl' else '0001')
        if run=='49159601393':
            assert summary['failure']=='Wrong dialog owner or input enabled' and not m['parent'] and 'exit' not in r
            return summary
        assert points['afterShow']==points['afterResult']==points['released']=='1110'
        assert native['exactPath']=='1' and r['screen']['exactReturnedPath'] and 'failure' not in r
    assert r['exit']['pid']==r['decision']['pid']==pid and r['exit']['code']==0
    assert r['decision']['choice']==r.get('assigned',dict(decision='confirm'))['decision']
    assert all(v[k]=='1110' for k in 'beforeFields beforeNavigate afterNavigate beforeFilename beforeDecision returned afterExit'.split())
    addr=r['initialFields']['address']; sug=r['initialFields']['suggestion']
    if route in ['pidl','export']:
        assert addr==r['initialFields']['desiredFolder'] and sug=='NXMD-theme' and not r['decision']['initialOK']
    if route=='absolute':
        assert addr=='Documents' and sug==r['initialFields']['desiredFolder']+'\\NXMD-theme' and not r['decision']['baselineField']
    if route in ['open','import']:assert addr=='Documents'
    assert r['navigation']['address']==r['navigation']['requested']
    assert r['filename']['requested']==r['filename']['actual']==('incoming.json' if route in ['open','import'] else 'explicit.json')
    assert r['decision']['path']==r['navigation']['requested']+'\\'+r['filename']['requested']
    return summary
files=sorted(Path(sys.argv[1]).glob('*.zip'))
rows=[check(a) for a in files]
assert len(rows)==18
assert set('-'.join(a.stem.split('-')[1:]) for a in files if 'reference' in a.name)=={'reference-'+'-'.join(q) for q in itertools.product(seed,['export','import'],['confirm','cancel'])}
assert {a.stem for a in files if 'alternative' in a.name}=={f'{r}-alternative-{m}' for r in list(runs)[-2:] for m in ['absolute','open','pidl']}
print(json.dumps(rows,indent=2))

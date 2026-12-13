"""Cross-check sanitized synthetic Windows receipts. Supply raw CI root to regenerate."""
from pathlib import Path, PureWindowsPath
import json,sys,hashlib,statistics
from model import pairs

def sha(b): return hashlib.sha256(b).hexdigest().upper()
def decode(s): return json.loads(s,object_pairs_hook=pairs)
def wanted(v,t=(),recent=()):
    return dict(vault=v,tabs=list(t),active=max(len(t)-1,0),recent=list(recent),sidebar_width=256,sidebar_visible=True)
def exact(s,w):
    actual=decode(s)
    assert w==actual and type(actual['active'])==int and type(actual['sidebar_visible'])==bool
    assert type(actual['sidebar_width']) in (float,int)
    assert all(type(actual[k])==list for k in ('recent','tabs'))
def collect(root):
    data={}
    for folder in sorted(root.glob('ws-shipping-*/*/events.jsonl')):
        p=folder.parent
        obj=data[p.name]={}
        for e in map(decode,folder.read_bytes().decode('utf-8-sig').splitlines()):
            k,d=e['kind'],e['data']
            if k in ('access','tools-and-host','system'): continue
            if k=='environment': d={k:v for k,v in d.items() if k!='machine'}
            obj.setdefault(k,[]).append([e['tick'],d])
        obj['snapshots']={f.stem:f.read_bytes().decode() for f in p.glob('*.json')}
        for d in p.glob('final-data/profile/recovery-v1/*/draft.json'):
            obj['draft']=d.read_bytes().decode()
            assert d.with_name('lease').read_bytes()==b''
    return data

if not __debug__: raise RuntimeError('assertions required')
path=Path('results/shipping.json')
if len(sys.argv)>1: path.write_bytes(json.dumps(collect(Path(sys.argv[1])),indent=1).encode())
data=decode(path.read_bytes())
assert len(data)==9
for name,events in data.items():
    def event(k): return events[k][0][1]
    env=event('environment')
    assert env['hash'].lower()=='4428d0445e823557635f4bdb2aaddc2f9093f6759733ce8c75be4efbe49cdc08'
    assert str(env['run'])=='49144975792'
    if name=='predicate':
        rows=[r for _,r in events['independent-predicate']]
        assert {r['case'] for r in rows}==set('correct different-vault stale-tabs stale-active stale-recent wrong-width wrong-visibility incomplete unrelated'.split())
        for r in rows:
            assert r['accepted']==(r['case']=='correct')
            assert (r['ms']<15000)==r['accepted']
            assert (r['expected']==r['actual'])==(r['case'] in ('correct','unrelated'))
        print('predicate',[(r['case'],r['ms']) for r in rows])
        continue
    if name=='startup':
        block=b'## Heading\n\nOrdinary words with **emphasis** and a [link](#heading).\n\n| a | b |\n| --- | --- |\n| x | y |\n\n'
        for size in (10,100,1024,4096):
            expected=sha(f'OPEN-{size}\n\n'.encode()+block*(size*1024//len(block)))
            rows=[r for _,r in events['startup-copy'] if r['size']==size]
            assert len({r['pid'] for r in rows})==3 and len(rows)==3
            assert all(r['hash']==expected for r in rows)
            for _,r in events['startup-'+str(size)]:
                w=decode(r['expected'])
                assert w==wanted(w['vault'],['Probe.md'])
                exact(r['actual'],w)
            print('startup',size,rows[0]['bytes'],[(k,round(statistics.median(r[k]*f for r in rows),1)) for k,f in [('hwnd_ms',1),('ready_ms',1),('private',2**-20)]])
        continue
    start=event('start')
    v=start['vault']
    d=events['draft'].encode()
    record=decode(d)
    draft=record['draft']
    assert draft['generation']==17 and draft['vault']==v
    assert sha(draft['text'].encode()).lower()==record['text_sha256']
    if name.isdigit():
        sources=[b'neutral',b'second note.',b'requested vault note']
        assert draft['note']=='00.md' and draft['text']=='untouched recovery Ω'
        stale=name in ('1','2','4')
        initial=wanted(v,['00.md','01.md'])
        new=wanted(v,['00.md'])
        assert event('restart-bytes-verified')['restoredOld']==stale
        assert event('restart-bytes-verified')['pid']!=start['id']
        snapshots=events['snapshots']
        assert set(snapshots)==set('before after quiet before_restart restart'.split())|({'writable_again'} if stale else set())
        for k,b in snapshots.items():
            exact(b,initial if k=='before' or stale and k!='writable_again' else new)
            assert sha(b.encode())==event(k)['hash']
            assert [sha(a) for a in sources+[d]]==event(k)['manifest'].split('/')
            if stale and k!='writable_again': assert b==snapshots['before']
        assert event('complete')['manifest']==event('before')['manifest']
        print('tab',name,'stale',stale,'quiet ms',events['quiet'][0][0]-events['after'][0][0])
    else:
        sources=[b'old vault source',b'new vault source']
        assert draft['note']=='Probe.md' and draft['text']=='protected Ω'
        stale=name=='denied-switch'
        p=event('requested-and-selected')
        n=str(PureWindowsPath(v).parent/'requested 東京')
        assert p['selected']==p['requested']==n
        assert event('publication')=={'ack':not stale,'denied':stale}
        assert event('live-source')['text']=='new vault source'
        assert event('initial')==event('complete')
        assert [sha(a) for a in sources+[d,b'']]==event('complete').split('/')
        for k in ['old','after-picker','after-open','restart']:
            w=wanted(v,['Probe.md']) if k=='old' or stale else wanted(n,[] if k=='after-picker' else ['Probe.md'],[n])
            exact(event(k)['actual'],w)
            assert (event(k)['pid']!=start['id'])==(k=='restart')
        print(name,'stale',stale,'confirm to verdict ms',events['publication'][0][0]-events['requested-and-selected'][0][0])
    assert sha(sources[0]).lower()==draft['baseline']
print('checked all nine receipt groups')

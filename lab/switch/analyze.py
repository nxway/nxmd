"""Recompute switch-phase receipts. Windows FILETIME and QPC in separate domains."""
from pathlib import Path
import sys, hashlib, csv, re, json, statistics, math
root=Path(sys.argv[1])
output=Path(sys.argv[2])
output.mkdir(parents=True,exist_ok=True)
def records(p):
    return [json.loads(x) for x in p.read_text(encoding="utf-8-sig").splitlines()]
pins=json.loads((root/'pins.json').read_text())
tables=[]
cycles=pins.get('repeat',0)
tags=['after-ready','to-large','pending']+[t+'-'+str(i+1) for i in range(cycles) for t in ('to-large','pending')]
assert [p.name for p in sorted(root.glob('[1-6]-*')) if p.is_dir()]==pins['order']
resources=[]
bad=[]
for path in sorted(root.glob('[1-6]-*')):
    if not path.is_dir(): continue
    role=path.name
    events=records(path/'events.jsonl')
    def ed(k):return [e['data'] for e in events if e['kind']==k]
    if ed('pass')!=[role]:
        print('INCOMPLETE',role,ed('failure'))
        bad.append(role);continue
    launch,=ed('started')
    v=role.split('-')[1]
    diagnostic=role.endswith('diag')
    pin=pins[v]
    assert launch['instrumented']==diagnostic
    if diagnostic:
        p=json.loads((root/(v+'.json')).read_text())
        assert p['source']==pin['source'] and p['driver']==pins['twins']['source']
        assert hashlib.sha256((root/(v+'.diff')).read_bytes()).hexdigest()==p['patch'].lower()
        assert launch['exe'].lower()==p['sha256'].lower()!=pin['exe']
    else:
        p=json.loads((root/(v+'-shipping.json')).read_text())
        assert launch['exe'].lower()==pin['exe']==p['executable_sha256'] and p['commit']==pin['source']
    expected=['initial','before-switch']
    for label in tags:
        expected += [label] if label.startswith("to-large") else [label+"-hidden", label+"-shown"]
    assert [r["stage"] for r in ed("session")]==expected+["exit"]
    if 'repeat' in pins:
        samples=ed("settled")
        assert [x['cycle'] for x in samples]==list(range(cycles+2))
        for x in samples:
            assert min(x[k] for k in ('handles','threads','user','gdi','private'))>0
            assert x['jobs']==(None if v=='M' else 1)
            resources.append(dict(role=role,**x))
    for obs in ed('session'):
        target=json.loads(obs['actual'])
        assert target==json.loads(obs['expected']) and target['active']==0 and target['tabs']==[] and target['sidebar_width']==256
        assert target['sidebar_visible']==(not obs['stage'].endswith('-hidden'))
    assert len(ed('folder'))==len(tags) and ed('folder')==ed('requested-and-selected')
    assert len(ed('requested-and-selected'))==len(tags)
    assert all(x['requested']==x['selected'] for x in ed('requested-and-selected'))
    assert len(ed('exact'))==4 and ed('intact')[0]['recoveryFiles']==0 and ed('bulk')==[86000]
    for e in ed('exact'):
        name=e['file']
        if name.endswith('/Parent/Child/hidden.md'):
            val='Ω '+name.split('/')[0]
        else:
            assert name.endswith('/Probe.md')
            val='top '+name.split('/')[0]
        assert hashlib.sha256(val.encode()).hexdigest()==e['sha256'].lower()
    log,=path.glob('*.log')
    lines=[]
    for line in log.read_text(encoding="utf-8-sig").splitlines():
        m=re.match(r'SystemTime \{ intervals: (\d+) \} INFO (?:[^ ]+) (.*)',line)
        if m:lines.append((int(m[1]),m[2]))
    callbacks=[t for t,x in lines if x=='dialog open-vault completed']
    assert len(callbacks)==len(tags)
    epochs=[int(m[1]) for _,x in lines if (m:=re.search(r'Explorer catalog epoch=VaultId\((\d+)\)',x))]
    assert epochs==sorted(epochs) and set(epochs)==set(range(1,2+len(tags)))
    if v!='M':
        for marker in ('initial','cancel','stopping','retired'):
            assert sorted(int(m[1]) for _,x in lines if (m:=re.match(r'catalog (\d+) '+marker+'$',x)))==list(range(1,2+len(tags)))
        assert any(x=='catalog shutdown joined' for _,x in lines)
        assert not re.search(r'watcher release unconfirmed|worker panicked|CancelIo failed|[Pp]anic at',log.read_text(encoding="utf-8-sig"))
    for idx,tag in enumerate(tags):
        low=callbacks[idx]
        high=callbacks[idx+1] if idx+1<len(tags) else 1<<62
        section=[(t,x) for t,x in lines if low<=t<high]
        def mt(pattern):
            return [t for t,x in section if re.search(pattern,x)]
        def first(pattern):
            ts=mt(pattern)
            assert ts, (role,tag,pattern)
            return ts[0]
        def delta(a,b):
            return round((b-a)/1e4,4)
        pulse=[]
        for r in csv.reader((path/(tag+'.csv')).read_text(encoding='utf-8-sig').splitlines()):
            pulse.append((int(r[0]),int(r[1]),r[2],list(map(int,r[3:]))))
        def times(key):return sorted(t for t,_,k,_ in pulse if k==key)
        freq=pulse[0][3][1]
        assert times("accept")[0]<=low<=times("callback-seen")[0]
        pub=times('published')
        out=dict(role=role,label=tag,pid=launch['pid'],instrumented=diagnostic,callback_ft=low,session_ms=delta(low,pub[0]))
        if v in pins['targets']:
            epoch=idx+2
            pattern=rf'Explorer catalog epoch=VaultId\({epoch}\).*?ready='
            out['visible_model_ms']=delta(low,first(pattern))
            out['complete_model_ms']=delta(low,first(pattern+'true')) if mt(pattern+'true') else None
        if not tag.startswith('to-large'):
            assert len(pub)==3 and len(times('send'))==2 and all(r[3]==[6] for r in pulse if r[2]=='queued')
            a,b=times('send')
            assert a<pub[1]<=times('hidden-verified')[0]<=times('hidden')[0]<b<=pub[2]<=times('visible')[0]
            markers=[(t,vv[0],vv[2],(vv[1]-q)*1000.0/freq,vv[3]) for t,q,k,vv in pulse if k=='pulse' and low<=t<=pub[1]]
            failures=[z for z in markers if not z[2]]
            ok=[z for z in markers if z[2]]
            out.update(input_after_ms=delta(low,a),input_to_rename_ms=delta(a,pub[1]),
                input_to_hidden_ms=delta(a,times('hidden')[0]),idle_to_rename_ms=delta(b,pub[2]),
                idle_to_visible_ms=delta(b,times('visible')[0]),ping_ok=len(ok),ping_timeout=len(failures),
                ping_last_error=sorted(set(x[4] for x in failures)),
                max_ok_ms=round(max((x[3] for x in ok),default=0),4) if ok else None,
                timedout_run_ms=delta(failures[0][0],failures[-1][1]) if failures else None)
            assert out['complete_model_ms'] is not None
            if v!='M':
                assert all(0<=out[k]<=500 for k in ('input_to_rename_ms','idle_to_rename_ms')),out
        else:
            assert len(pub)==1 and out['complete_model_ms'] is None
            out['large_tree_ms']=delta(low,times('large-first-tree')[0])
        if v!='M':
            old=idx+1
            prev=[x for t,x in lines if t<=low and x.startswith(f'catalog {old} ')]
            if not tag.startswith('to-large'):
                phase='refresh' if idx==0 else 'initial'
                assert prev[-1]==f'catalog {old} {phase}',(tag,prev)
                out['depart_phase']=phase
                out['interrupted']=next(x.split()[-1] for t,x in section if x.startswith(f'catalog {old} interrupted '))
                assert out['interrupted'] in ('enumerate','resolve','sort','run','merge','sorted')
            cancel=first(f'^catalog {old} cancel$')
            out['cancel_ms']=delta(low,cancel)
            out['stop_ms']=delta(cancel,first(f'^catalog {old} stopping$'))
            out['retire_ms']=delta(cancel,first(f'^catalog {old} retired$'))
            if not tag.startswith('to-large'):
                out['cancel_seen_ms']=delta(cancel,first(f'^catalog {old} interrupted '))
                out['destination_worker_ms']=delta(low,first(f'^catalog {epoch} ready$'))
        tables.append(out)
        print(role,tag,'session',out['session_ms'],'input',out.get('input_to_rename_ms'),'timeouts',out.get('ping_timeout'),'retire',out.get('retire_ms'),'worker',out.get('destination_worker_ms'))
(output/'resources.json').write_text(json.dumps(resources,indent=2))
(output/'measurements.json').write_text(json.dumps(tables,indent=2))
with (output/'measurements.csv').open('w',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for row in tables for k in row)))
    w.writeheader();w.writerows(tables)
assert not bad and len(tables)==len(tags)*len(pins['order'])

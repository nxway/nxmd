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
    assert [r['stage'] for r in ed('session')]==['initial','before-switch','after-ready-hidden','after-ready-shown','to-large','pending-hidden','pending-shown','exit']
    for obs in ed('session'):
        target=json.loads(obs['actual'])
        assert target==json.loads(obs['expected']) and target['active']==0 and target['tabs']==[] and target['sidebar_width']==256
        assert target['sidebar_visible']==(not obs['stage'].endswith('-hidden'))
    assert len(ed('requested-and-selected'))==3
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
    assert len(callbacks)==3
    for idx,tag in enumerate(['after-ready','to-large','pending']):
        low=callbacks[idx]
        high=callbacks[idx+1] if idx<2 else 1<<62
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
        if v=='E':
            epoch=idx+2
            pattern=rf'Explorer catalog epoch=VaultId\({epoch}\).*?ready='
            out['visible_model_ms']=delta(low,first(pattern))
            out['complete_model_ms']=delta(low,first(pattern+'true')) if mt(pattern+'true') else None
        if tag!='to-large':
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
        if diagnostic:
            def at(x):return first(f'^SW {v} {x}$')
            def dur(a,b):return delta(at(a),at(b))
            to='A' if tag=='to-large' else 'B'
            out.update(resolve_ms=dur('resolve','resolved'),assign_ms=dur('assign','assigned'),
                cancel_to_join_ms=dur('cancel','join'),join_ms=dur('join','joined'),
                encode_ms=dur('encode','encoded'),sync_ms=dur('sync','synced'),persist_ms=dur('persist','persisted'),
                callback_to_done_ms=delta(low,at('switch-done')),
                destination_worker_ms=delta(low,first(rf'^SW ready root=.*\\{to}$')) if mt(rf'^SW ready root=.*\\{to}$') else None,
                ui_observation_ms=delta(low,first(rf'^SW UI epoch=VaultId\({idx+2}\).*?ready=')))
            if v=='E':
                out.update(identity_ms=dur('identity','mounted'),restore_ms=dur('restore','restored'))
            if tag!='to-large':
                out['send_to_handler_ms']=delta(a,at('shortcut'))
                join=at('join')
                joined=at('joined')
                tail=[(t,x) for t,x in lines if t<=joined and x.startswith('SW ') and '\\A dir=Z' in x]
                x=[(t,s) for t,s in tail if s.startswith('SW entries ')]
                if x:
                    start=x[-1][0]
                    sort=next(t for t,s in tail if t>=start and s.startswith('SW sorting '))
                    end=next(t for t,s in tail if t>=sort and s.startswith('SW listed '))
                    out.update(entries_to_sort_ms=delta(start,sort),sort_ms=delta(sort,end),
                        join_during_listing_ms=delta(max(start,join),sort) if sort>join else 0,
                        join_during_sort_ms=delta(max(sort,join),end) if end>join else 0,
                        join_tail_ms=delta(max(end,join),joined))
        tables.append(out)
        print(role,tag,'session',out['session_ms'],'input',out.get('input_to_rename_ms'),'timeouts',out.get('ping_timeout'),'join',out.get('join_ms'),'worker',out.get('destination_worker_ms'))
(output/'measurements.json').write_text(json.dumps(tables,indent=2))
with (output/'measurements.csv').open('w',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for row in tables for k in row)))
    w.writeheader();w.writerows(tables)
assert not bad and len(tables)==18

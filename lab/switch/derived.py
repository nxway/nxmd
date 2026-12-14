from pathlib import Path
import csv,json,sys,re,statistics
root=Path(sys.argv[1])
data=json.load(open('measurements.json'))
for x in data:
    cell=root/x['role']; tag=x['label']
    path=next(cell.glob('*.log'))
    assert path.name.endswith(f"-{x['pid']}.log")
    records=list(map(json.loads,(cell/'events.jsonl').read_text(encoding='utf-8-sig').splitlines()))
    assert [r['data'] for r in records if r['kind']=='exit']==[x['pid']]
    lines=[(int(t),m) for t,m in re.findall(r'SystemTime \{ intervals: (\d+) \} INFO (?:[^ ]+) (.*)',path.read_text())]
    pulse=list(csv.reader((cell/(tag+'.csv')).open(encoding='utf-8-sig')))
    def times(k):return sorted(int(r[0]) for r in pulse if r[2]==k)
    lo=x['callback_ft']
    if tag=='to-large':
        x['first_large_frame']=round((times('large-first-tree')[0]-lo)/1e4,3)
        continue
    a,b=times('send');pub=times('published')
    child=[t for t,m in lines if m.startswith('explorer toggle: ')][-1]
    k=child if tag=='after-ready' else [t for t,m in lines if m=='dialog open-vault completed'][1]
    x['lead_ms']=round((lo-k)/1e4,3)
    x['inclusive_ms']=round((pub[0]-k)/1e4,3)
    assert a<pub[0]<pub[1]<b<pub[2]
    assert x['ping_last_error']==[1460] and x['ping_timeout']>0
    x['packet_ms']=round((times('queued')[0]-a)/1e4,4)
    x['packet_before_switch_pub']=a<=pub[0]
    x['poll_ms']=round((times('hidden-verified')[0]-pub[1])/1e4,4)
    freq=int(pulse[0][4])
    dt=[abs((int(r[3])-int(r[0]))/1e4-(int(r[4])-int(r[1]))*1e3/freq) for r in pulse if r[2]=='pulse']
    x['clock_error_worst_ms']=round(max(dt),4)
    if x['instrumented']:
        def entries(q):return [t for t,m in lines if re.search(q,m)]
        def inside(q):return [t for t in entries(q) if lo<=t<=b]
        join,=inside(r'^SW . join$')
        joinend,=inside(r'^SW . joined$')
        x['join_at_ms']=round((join-lo)/1e4,3)
        x['join_to_switch_ms']=round((pub[0]-joinend)/1e4,3)
        left,=inside(r'^SW leaving .*\\A$')
        x['leave_to_joined_ms']=round((joinend-left)/1e4,3)
        last=max(t for t in entries(r'^SW entries .*\\A dir=Z') if t<joinend)
        x['old_listing_before_callback_ms']=round((lo-last)/1e4,3)
        x['phase']='refresh' if any(t<last for t in entries(r'^SW ready .*\\A$') if t>max(t for t in entries(r'^SW creating .*\\A$') if t<joinend)) else 'initial'
        x['old_ready_after_cancel_ms']=[round((t-join)/1e4,3) for t in inside(r'^SW ready .*\\A$')]
        x['input_before_join_end']=join<a<joinend
        x['handler_after_join_ms']=round((inside(r'^SW . shortcut$')[0]-joinend)/1e4,3)
Path('derived.json').write_text(json.dumps(data,indent=2))

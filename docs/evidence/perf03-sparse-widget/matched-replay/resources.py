import csv,json,sys,statistics as st
from collections import Counter
from datetime import datetime
from pathlib import Path
src=Path(sys.argv[1]);dst=Path(sys.argv[2])
def ts(s):return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
def fields(x):return {k:x[k] for k in ('handles','threads','user','gdi','private','drafts','windows')}
r={}
for p in sorted(src.glob('raw-retire-*-1/retire-*/*/events.jsonl')):
 lane=p.parents[2].name.split('-')[2];kind=p.parents[1].name;side=p.parent.name
 ev=[json.loads(line) for line in p.read_text(encoding='utf-8-sig').splitlines()]
 data={(e['data']['phase'],e['data']['cycle']):e for e in ev if e['kind']=='checkpoint'}
 with (p.parent/'resources.csv').open(encoding='utf-8-sig') as f:sample=[(ts(x['utc']),{k:int(x[k]) for k in ('handles','threads','user','gdi','private_bytes')}) for x in csv.DictReader(f)]
 with (p.parent/'fast.csv').open(encoding='utf-8-sig') as f:fast=[(int(x['tick']),int(x['private'])) for x in csv.DictReader(f)]
 cycles=[]
 for c in (1,2,3):
  checkpoints={k:fields(data[k,c]['data']) for k in ('closed-5','closed-30','closed-120')}
  assert all(q['windows']==1 and q['drafts']==0 and q['gdi']==46 for q in checkpoints.values())
  end=data['closed-120',c]
  window=[x for t,x in sample if 0<=ts(end['utc'])-t<=60]
  assert 54<=len(window)<=64,len(window)
  median={k:st.median(x[k] for x in window) for k in window[0]}
  median['private_fast']=st.median(x for t,x in fast if 0<=end['tick']-t<=60000)
  cycles.append(dict(points=checkpoints,median60=median,n=len(window),range60={k:[min(x[k] for x in window),max(x[k] for x in window)] for k in window[0]}))
 assert any(e['kind']=='verified-source' for e in ev)
 anchor=next(v for (k,c),v in data.items() if k=='neutral')
 r[f'{kind}/{lane}/{side}']=dict(neutral=fields(anchor['data']),cycles=cycles,replaced5=fields(data['replaced-5',3]['data']))
orig=json.loads(Path(sys.argv[3]).read_text())
flags=[]
for f in orig['retirement_investigations']:
 case,_,lane,side=f['launch'].split();k=f['counter'];other='baseline' if side=='candidate' else 'candidate'
 rec=r[f'{case}/{lane}/{side}'];comp=r[f'{case}/{lane}/{other}']
 def series(run,k):return [c['median60'][k] for c in run['cycles']]
 if k=='last_minute_median_private':
  mk='private_fast';assert series(rec,mk)==f['closes']
 else:
  mk=k;assert [c['points']['closed-120'][k] for c in rec['cycles']]==f['closes']
 flags.append(dict(**f,median60=series(rec,mk),paired_median60=series(comp,mk),post_vault_5s=rec['replaced5'].get('private' if mk=='private_fast' else k)))
assert len(r)==12 and len(flags)==13
dst.write_text(json.dumps(dict(checkpoints=r,flags=flags),indent=2))
for f in flags: print(f['launch'],f['counter'],f['closes'],f['median60'],f['paired_median60'])

from pathlib import Path
from zipfile import ZipFile
from collections import Counter
import hashlib, json
from statistics import median
import math
d=Path(__file__).parent
meta=json.loads((d/'artifacts.json').read_text())
ledger={}
for a in meta['artifacts']:
 n=a['name'];p=d/(n+'.zip')
 assert hashlib.sha256(p.read_bytes()).hexdigest()==a['digest'].split(':')[1]
 with ZipFile(p) as z:
  assert z.testzip() is None
  if not n.startswith('widget-lane'):continue
  root=d/'data'/n;z.extractall(root)
  def obj(k):return json.loads(z.read(k).decode('utf-8-sig'))
  host=obj('host.json')
  lane=host['lane'];sides=ledger[lane]={}
  for side in ('baseline','candidate'):
   pre='widget-decoded/'+side+'/'
   get=lambda k:obj(pre+k)
   pin=obj(side+'-pin.json')
   status=get('status.json')
   assert all(status[k]==pin[k] for k in ('artifact','exe','commit','zip'))
   assert status['order']==int((side=='candidate')!=(lane==2))
   r=sides[side]={'pin':pin,'status':status,'host':host['machine'],'result':z.read(pre+'result.txt').decode('utf-8-sig').strip() if pre+'result.txt' in z.namelist() else '', 'screens':[x[len(pre):] for x in z.namelist() if x.startswith(pre) and x.endswith('.png')]}
   r['geometry']=get('matched-geometry.json') if pre+'matched-geometry.json' in z.namelist() else []
   for key in ('actions','supplement-actions'):
    rows=[json.loads(line) for line in z.read(pre+key+'.jsonl').decode('utf-8-sig').splitlines()] if pre+key+'.jsonl' in z.namelist() else []
    durations=[v['ms'] for v in rows if v['index']>=0 and v['op']=='widget-source-copy']
    r[key]={'n':len(durations),'p50':median(durations) if durations else None,'p95':sorted(durations)[math.ceil(len(durations)*.95)-1] if durations else None}
   r['qpc_samples']=len(z.read(pre+'supplement-qpc.jsonl').splitlines()) if pre+'supplement-qpc.jsonl' in z.namelist() else 0
(d/'receipts.json').write_text(json.dumps(ledger,indent=2))
for l,sides in sorted(ledger.items()):
 for s,r in sides.items():print(l,s,r['status']['status'],r['actions'],r['qpc_samples'],r['result'][:220])

import json,sys,math,statistics
from pathlib import Path
src=Path(sys.argv[1]);sys.path.insert(0,str(src))
import assess
root=Path(sys.argv[2])
p=root/'data/widget-lane-3-1/widget-decoded/candidate'
rows=[json.loads(i) for i in (p/'supplement-qpc.jsonl').read_text(encoding='utf-8-sig').splitlines() if i.strip()]
all_values=[];bound=[];unresolved=[]
for row in rows:
 if row['index']<0:continue
 marks=row['marks'];hz=row['frequency']
 m=lambda key:next(x for x in marks if x['kind']==key)
 dt=lambda a,b:(m(b)['end']-m(a)['begin'])*1000/hz
 final=m('read-exact');last=next(x for x in reversed(marks[:marks.index(final)]) if x['kind']=='read-start')
 all_values.append(dict(index=row['index'],sentinel=dt('sentinel-start','sentinel-done'),select_dispatch=dt('select-start','select-return'),copy_dispatch=dt('copy-start','copy-return'),read_ms=(final['end']-last['begin'])*1000/hz,missed=sum(r['kind']=='read-miss' for r in marks),before_exact_seq=last['seq'],after_exact_seq=final['seq'],sentinel_seq=m('sentinel-done')['seq']))
 try:bound.append(dict(index=row['index'],**assess.phases(row)))
 except ValueError as e:unresolved.append(dict(index=row['index'],reason=str(e),reading=all_values[-1]))
obj=dict(measured_actions=all_values,tagged_actions=bound,unresolved=unresolved,summary_all={k:assess.quant([r[k] for r in all_values]) for k in ('sentinel','select_dispatch','copy_dispatch','read_ms','missed')},summary_stable={k:assess.quant([r[k] for r in bound]) for k in ('publication_lower','publication_upper','publication_bracket','observation_delay_lower','observation_delay_upper','sampler_max_gap_ms')},owner_matches=sum(r['owner_matches'] for r in bound))
(root/'candidate-lane3-qpc.json').write_text(json.dumps(obj,indent=2)); print(obj['summary_all']);print(unresolved)

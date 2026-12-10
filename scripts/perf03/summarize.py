"""Summarize physical backing, lifecycle totals, fixed permutations and 20-action p95s."""
import argparse
import hashlib
import json
import math
import re
import statistics
from pathlib import Path

p=argparse.ArgumentParser(description=__doc__);p.add_argument('work',type=Path);p.add_argument('out',type=Path);a=p.parse_args();d=a.work
result={'variants':{},'cases':{},'reads_ns':{},'matched_1024row_p95_ms':{},'interaction_threshold_flags':[],'regressions':{}}
variant_paths={'dense':('base','trials','dense'),'pages':('build','trials','pages'),'lazy':('lazy','lazytrials','pages')}

def load(p): return json.loads(p.read_text())
def lines(p): return list(map(json.loads,p.read_text().splitlines()))
for v,(key,group,tag) in variant_paths.items():
    g=d/group
    result['variants'][v]={name:hashlib.sha256((d/key/name).read_bytes()).hexdigest() for name in ['probe','optprobe']}
    for rp in sorted(g.glob('*-peak-'+tag)):
        case=rp.name.removesuffix('-peak-'+tag); r=load(rp/'receipt.json'); cp=g/(case+'-census-'+tag);c=load(cp/'receipt.json');events=lines(cp/'heap.jsonl'); phys=[x for x in events if 'physical_rows' in x];row=phys[c['first']]; rec=result['cases'].setdefault(case,{})
        data={'bytes':r['bytes'],'sha256':r['sha256'],'rows':r['rows'],'publications':len(c['sequence']),'publication_pass':c['passed'],'through_close_peak_bytes':r['through_close_peak'],'phase_live_peak':r['phase_live_peak'],'first_page_layout':row,'max_widget_types':[max(x['positives'][i] for x in phys) for i in range(5)],'maximum_reused_rows':max(x['pushes'][2] for x in c['sequence'])}
        rec[v]=data
    for folder in (d/'reads').glob('*-'+key):
        case=folder.name.removesuffix('-'+key);obs=[x for x in lines(folder/'heap.jsonl') if 'read_ns' in x]; result['reads_ns'].setdefault(case,{})[v]={'samples':len(obs),'operations_per_sample':obs[0]['operations'],'median_sequential_random_ns':[round(statistics.median(x['read_ns'][j]/x['operations'] for x in obs),3) for j in (0,1)]}
    for case in ['zero','one','half','full']:
        runs=[]
        for i in range(3):
            acts=lines(d/'actions'/f'{case}-{i}-{key}'/'actions.jsonl')[2:];assert len(acts)==20
            runs.append({k:round(sorted(a[k] for a in acts)[18]/1e6,3) for k in ('reveal','select','edit','undo')})
        result['matched_1024row_p95_ms'].setdefault(case,{})[v]=runs
    path=d/'regressions'/(key+'.log');r=re.search(r'test result: (\w+)\. (\d+) passed; (\d+) failed;',path.read_text());result['regressions'][v]=list(r.groups())
for case,variants in result['matched_1024row_p95_ms'].items():
    for v in ['pages','lazy']:
        for action in ['reveal','select','edit','undo']:
            pairs=[]
            for i,(base,test) in enumerate(zip(variants['dense'],variants[v])):
                x,y=base[action],test[action];
                if y-x>max(15,x/10): pairs.append([i,x,y])
            if pairs:result['interaction_threshold_flags'].append({'variant':v,'case':case,'action':action,'pairs':pairs})
a.out.write_text(json.dumps(result,indent=2)+'\n')

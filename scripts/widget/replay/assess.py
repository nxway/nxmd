"""Score matched states and bracket observed clipboard transitions using one QPC clock."""
import json, math, sys
from pathlib import Path
from statistics import median

def read(p):
    return json.loads(p.read_bytes().decode('utf-8-sig'))
def quant(values):
    return dict(n=len(values),p50=median(values),p95=sorted(values)[math.ceil(.95*len(values))-1],maximum=max(values))
def need(condition, message):
    if not condition: raise ValueError(message)
def phases(sample):
    marks=sample['marks']
    hz=sample['frequency']
    def mark(name):return next(r for r in marks if r['kind']==name)
    def span(a,b):return (mark(b)['end']-mark(a)['begin'])*1000/hz
    start=mark('copy-start'); exact=mark('read-exact')
    hit=next(r for r in reversed(marks[:marks.index(exact)]) if r['kind']=='read-start')
    seq=exact['seq']
    need(mark('sentinel-done')['seq']!=seq and hit['seq']==seq and hz>0,'unresolved exact clipboard sequence')
    # Sequence values bracket the actual transition; SendWait can return on either side.
    # A sequence read is itself bracketed by begin/end. Owner sampling is ancillary.
    upper=min((r for r in marks if r['seq']==seq),key=lambda r:r['end'])
    lower=max((r for r in marks if r['seq']!=seq and r['end']<=upper['begin']),key=lambda r:r['begin'])
    need(upper['end']>=start['begin'] and upper['end']<=exact['end'],'unmatched copy/publication sequence')
    t=lambda ticks:ticks*1000/hz
    sampler=sorted(r['begin'] for r in marks if r['kind']=='sample')
    need(len(sampler)>1,'sequence sampler missing')
    return dict(sentinel=span('sentinel-start','sentinel-done'),
                select_dispatch=span('select-start','select-return'),
                copy_dispatch=span('copy-start','copy-return'),
                # Lower/upper endpoints apply to these individual actions.
                publication_lower=t(max(start['begin'],lower['begin'])-start['begin']),
                publication_upper=t(upper['end']-start['begin']),
                publication_bracket=t(upper['end']-max(start['begin'],lower['begin'])),
                observation_delay_lower=t(max(0,exact['end']-upper['end'])),
                observation_delay_upper=t(exact['end']-max(start['begin'],lower['begin'])),
                exact_read_ms=t(exact['end']-hit['begin']),
                sentinel_to_exact=span('sentinel-start','read-exact'),
                missed_polls=sum(r['kind']=='read-miss' for r in marks),
                sampler_max_gap_ms=t(max(y-x for x,y in zip(sampler,sampler[1:]))),
                owner_matches=exact['owner']==sample['process_id'])
def main(root):
    out=dict(lanes={},errors=[])
    for lane in (1,2,3):
        data=out['lanes'][lane]={}
        try:
            base,=root.glob(f'widget-lane-{lane}-*')
            for side in ('baseline','candidate'):
                sub=base/'widget-decoded'/side
                geom=read(sub/'matched-geometry.json')
                need([g['state'] for g in geom]==['ordinary','hovered','ordinary-final'],'missing pointer cycle')
                need(geom[0]['geometry']==geom[2]['geometry']==read(sub/'widget.json')['geometry'],'ordinary capture or round trip differs')
                for g in geom:
                    need(g['window'][0]==96 and g['window'][3]==1 and g['window'][5]!=0 and g['window'][6]==g['window'][7] and bool(g['focus_class']) and g['decoded'][0]>200 and g['decoded'][1]==0,'unmatched DPI/focus/decode')
                    need(g['pointer']==([504,353] if g['state']=='hovered' else [100,70]),'pointer identity')
                    need((g['button_green']>90 and g['rail_green']>160) if g['state']=='hovered' else (g['button_green']<70 and g['rail_green']<140),'painted state missing')
                timed=[json.loads(line) for line in (sub/'supplement-qpc.jsonl').read_text(encoding='utf-8-sig').splitlines()]
                need([x['index'] for x in timed]==list(range(-2,20)),'supplementary trial count')
                samples=[phases(x) for x in timed if x['index']>=0]
                data[side]=dict(geometry=geom,summary={k:quant([s[k] for s in samples]) for k in samples[0] if k!='owner_matches'},owner_matches=sum(s['owner_matches'] for s in samples),actions=samples)
            for a,b in zip(data['baseline']['geometry'],data['candidate']['geometry']):
                for key in ('pointer','screen_pointer','origin','focus_class','geometry'):
                    need(a[key]==b[key],f"unequal {a['state']} {key}")
                need(a['window'][:5]==b['window'][:5],'client size, DPI or focus differs')
        except Exception as e:
            out['errors'].append(f'lane {lane}: {type(e).__name__} {e}')
    return out
if __name__=='__main__':
    out=main(Path(sys.argv[1]))
    Path(sys.argv[2]).write_text(json.dumps(out,indent=2))
    print(out['errors'])
    sys.exit(bool(out['errors']))

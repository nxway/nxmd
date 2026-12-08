"""Reduce extracted memory receipts. All byte counts remain bytes unless unit is in the key."""
import argparse
import csv
import json
import statistics
from datetime import datetime
from pathlib import Path

MIB=2**20
OWNERS=['other','file_open','editor_source','structural_scan','line_index','shape_other','row_arrays','projection_runs','shape_text','glyph_wrappers','table_cells','metrics','grid_blocks','prepaint','publication','undo_snapshot','edit','persistence','clipboard','find']
CHANNELS=['wrapped','heights','widgets','backgrounds','tables','maps','marks','inline_maths','wrap_rows','rtl']

def objects(p):
    return [json.loads(l) for l in p.read_text(encoding='utf-8-sig').splitlines() if l.strip()]

def elapsed(t):
    return datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()

def process_csv(p):
    with p.open(encoding='utf-8-sig',newline='') as f:
        return [dict(utc=r['utc'],ms=round(elapsed(r['utc'])*1000),**{k:int(v) for k,v in r.items() if k!='utc'}) for r in csv.DictReader(f)]

def group(p):
    rs=objects(p)
    complete=[r for r in rs if 'stage' in r]
    last=complete[-1]
    result={'max_live':max(x['peak'] for x in complete),'peak_snapshot_live':dict(zip(OWNERS,last['peak_live'])),
            'gross_growth_by_site':dict(zip(OWNERS,last['gross'])),'checkpoints':{}}
    for st in ['neutral','open-return','draw-1','draw-2','settled','edited','draft','saved','undo','closed','diagnostic-trim']:
        r=next((x for x in complete if x['stage']==st),None)
        if r:
            result['checkpoints'][st]={'live':r['total'],'peak':r['peak'],'header_bytes':r['header'],'owners':dict(zip(OWNERS,r['live'])),'objects':dict(zip(OWNERS,r['objects']))}
    if (r:=next((x for x in rs if 'rows' in x),None)):
        result.update(rows=r['rows'],channels=dict(zip(CHANNELS,r['channel_bytes'])),grid_input=r['grid_input'])
    if (r:=next((x for x in rs if 'unique_rows' in x),None)):
        result['first_pass_runs']=r
    return result

def reduce(root):
    shipping={};heap={}
    for p in sorted(root.rglob('events.jsonl')):
        ev=objects(p)
        for f in p.parent.glob('*.csv'):
            if not(f.name.endswith('-fast.csv') or f.name=='process.csv'):continue
            rows=process_csv(f)
            if not rows:continue
            case=f.stem.removesuffix('-fast')
            pts=[(x['utc'],x['data']) for x in ev if x['kind']=='checkpoint' and (case=='process' or x['data'].get('case')==case)]
            timeline=[]
            for idx,(t,d) in enumerate(pts):
                end=pts[idx+1][0] if idx+1<len(pts) else rows[-1]['utc']+'9'
                interval=[r for r in rows if t<=r['utc']<end]
                timeline.append(dict(utc=t,**d,interval_private_peak=max((r['private'] for r in interval),default=None),samples=len(interval)))
            peak=max(rows,key=lambda x:x['private'])
            gaps=sorted(b['ms']-a['ms'] for a,b in zip(rows,rows[1:]))
            label=f.relative_to(root).as_posix()
            shipping[label]=dict(peak=peak, first=rows[0],last=rows[-1],samples=len(rows),median_gap_ms=statistics.median(gaps) if gaps else None,max_gap_ms=max(gaps,default=None),peak_after=next((d['phase'] for t,d in reversed(pts) if t<=peak['utc']),None),timeline=timeline,
                failures=[x['data'] for x in ev if x['kind'] in ('timeout','case-failure')])
    for p in sorted(root.rglob('heap.jsonl')):
        result=group(p)
        # Point-in-time counters can cross a rapid allocation/free boundary. Keep both
        # brackets instead of treating a nearest-sample subtraction as a heap census.
        ev=p.with_name("events.jsonl")
        if ev.exists():
            periodic=[r for r in objects(p) if r.get("stage")=="periodic"]
            if periodic:
                import bisect
                stamps=[v["ms"] for v in periodic]
                points=[]
                for e in objects(ev):
                    if e["kind"] != "checkpoint":continue
                    ms=elapsed(e["utc"])*1000
                    idx=bisect.bisect_left(stamps,ms)
                    if 0 < idx < len(stamps):
                        points.append(dict(phase=e["data"]["phase"],os_private=e["data"]["private"],
                          before_ms=round(ms-stamps[idx-1],2),after_ms=round(stamps[idx]-ms,2),
                          live_before=periodic[idx-1]["total"],live_after=periodic[idx]["total"],
                          owners_before=dict(zip(OWNERS,periodic[idx-1]["live"])),
                          owners_after=dict(zip(OWNERS,periodic[idx]["live"]))))
                result["periodic_brackets"]=points
        process=p.with_name("process.csv")
        if process.exists():
            import bisect
            rs=process_csv(process)
            stamps=[v["ms"] for v in rs]
            mark=max((r for r in objects(p) if "stage" in r and r["stage"]!="periodic"),key=lambda v:v["total"])
            idx=bisect.bisect_left(stamps,mark["ms"])
            result["max_stage_sample"]={k:mark[k] for k in ("ms","stage","total","header")}
            result["max_stage_sample"]["process_bracket"]=rs[max(0,idx-1):idx+1]
        sm=p.with_name('smaps.txt')
        if sm.exists():
            cur=None;vm={}
            for line in sm.read_text().splitlines():
                if ':' not in line and ' ' not in line and line:
                    cur=line;vm[cur]={}
                if cur and line.startswith(('Rss:','Anonymous:','Private_Clean:','Private_Dirty:','Pss:')):
                    vm[cur][line.split(':')[0]]=int(line.split()[1])*1024
            result['smaps']=vm
        heap[p.parent.relative_to(root).as_posix()]=result
    return dict(native=shipping,tagged=heap,site_order=OWNERS)

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('root',type=Path);p.add_argument('out',type=Path)
    a=p.parse_args();a.out.write_text(json.dumps(reduce(a.root),indent=2)+'\n')

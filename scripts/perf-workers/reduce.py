"""Summarize within-process observations and counterbalanced process medians."""
import argparse
import json
from pathlib import Path
import math
import re
import statistics

p=argparse.ArgumentParser(description=__doc__)
p.add_argument("raw",type=Path)
p.add_argument("out",type=Path)
a=p.parse_args()
out={}
def series(values, scale=1_000_000):
    v=sorted(n/scale for n in values)
    return dict(n=len(v),p50=statistics.median(v),p95=v[math.ceil(.95*len(v))-1],min=min(v),max=max(v))
def matches(log, pattern):
    return [list(map(int,m.groups())) for m in re.finditer(pattern,log)]
for campaign in ["edits","edits-followup","phases","poll","poll-followup","workers","oracles","controls"]:
    out[campaign]={}
    for path in sorted((a.raw/campaign).glob("*.log")):
        s=path.read_text()
        if "test result: ok." not in s: continue
        if campaign in ("edits","edits-followup","phases"):
            rows=[r for r in matches(s,r'action (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)') if campaign=="phases" or r[0]>=2]
            values={k:series([r[c] for r in rows]) for c,k in [(2,"edit_wall_ms"),(3,"edit_cpu_ms"),(4,"frame_wall_ms"),(5,"frame_cpu_ms")]}
            if campaign=="phases":
                for phase in ["index","scan","shape","memo","patched"]:
                    series_raw=matches(s,r'phase '+phase+r' (\d+) (\d+)')
                    values[phase]=[n if phase in ("memo","patched") else n/1e6 for _,n in series_raw]
            out[campaign][path.stem]=values
        if campaign in ("poll","poll-followup"):
            rows=[r for r in matches(s,r'poll (\d+) (\d+) (\d+)') if r[0]>=6]
            out[campaign][path.stem]={k:series([r[c] for r in rows]) for c,k in [(1,"wall_ms"),(2,"cpu_ms")]}
        if campaign=="workers":
            search=matches(s,r'search (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)')
            if search:
                out[campaign][path.stem]={k:series([r[c] for r in search[2:]]) for c,k in [(1,"total_ms"),(2,"identity_read_ms"),(3,"sha256_ms"),(4,"match_ms"),(5,"directory_clone_ms")]}
                out[campaign][path.stem]["publication"]=re.findall(r'publication (\d+ \d+ \w+ \d+ \d+)',s)
                out[campaign][path.stem]["ownership"]=re.findall(r'ownership (\d+ \d+ \d+ \w+)',s)
            else:
                out[campaign][path.stem]={"find":re.findall(r'find (\S+ \d+ \d+ \d+)',s)}
        if campaign=="oracles":
            out[campaign][path.stem]=re.search(r'oracle (\d+ [a-f0-9]{64})',s)[1]
        if campaign=="controls":
            out[campaign][path.stem]=re.search(r'test result: (ok\..+)',s)[1]
out["attempts"] = {}
for path in sorted(a.raw.glob("*/*.log")):
    status = re.search(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',path.read_text())
    if status:
        out["attempts"][str(path.relative_to(a.raw))] = {
            "result":status[1],"passed":int(status[2]),"failed":int(status[3]),"ignored":int(status[4])
        }
a.out.write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")

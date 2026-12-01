"""Reduce PID-pinned F4 evidence ZIPs without dropping slow samples or merging launches."""
import argparse
import csv
from datetime import datetime
import hashlib
import io
import json
import math
from pathlib import Path
import statistics as st
from zipfile import ZipFile

MIB = 1024**2
RESOURCES = ("private_bytes", "working_set_bytes", "handles", "threads", "gdi", "user")

def pctl(values, pct):
    return sorted(values)[math.ceil(len(values)*pct)-1]

def timing(values):
    return dict(n=len(values), median=st.median(values), p95=pctl(values, .95), peak=max(values))

def utc(v):
    return datetime.fromisoformat(v.replace("Z", "+00:00")).timestamp()

def reduce_rows(rows):
    if len({(r["pid"],r["start_utc"]) for r in rows}) != 1:
        raise ValueError("Mixed PID or start time")
    gaps = [b["elapsed_ms"]-a["elapsed_ms"] for a,b in zip(rows,rows[1:])]
    if not gaps or min(gaps)<=0:
        raise ValueError("Insufficient independent timestamps")
    cpu = [100*(b["cpu_ms"]-a["cpu_ms"])/g for a,b,g in zip(rows,rows[1:],gaps)]
    if min(cpu)<0: raise ValueError("Nonmonotonic CPU")
    first,last=rows[0],rows[-1]
    duration=last["elapsed_ms"]-first["elapsed_ms"]
    return dict(pid=first["pid"],start=first["start_utc"],n=len(rows),
        seconds=duration/1000, median_gap_ms=st.median(gaps),max_gap_ms=max(gaps),
        cpu_weighted=100*(last["cpu_ms"]-first["cpu_ms"])/duration,
        cpu_median=st.median(cpu),cpu_peak=max(cpu),
        read_Bps=1000*(last["read_bytes"]-first["read_bytes"])/duration,
        write_bytes=last["write_bytes"]-first["write_bytes"],
        plateau={k:st.median([r[k] for r in rows if last["elapsed_ms"]-r["elapsed_ms"]<60000]) for k in RESOURCES},
        peak={k:max(r[k] for r in rows) for k in RESOURCES})

def analyze(path):
    out={"artifact":path.name,"sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"series":{},"matched":{},"history":{},"operations":{}}
    with ZipFile(path) as z:
        if "events.jsonl" not in z.namelist():return out
        events=[json.loads(line) for line in z.read("events.jsonl").splitlines() if line.strip()]
        out["env"]=next((e["data"] for e in events if e["kind"]=="environment"),{})
        out["errors"]=[e for e in events if e["kind"] in ("timeout","safety-abort")]
        out["exits"]=[e["data"] for e in events if e["kind"]=="exit"]
        for name in z.namelist():
            if "/" in name or not name.endswith(".csv"):continue
            reader=csv.DictReader(io.StringIO(z.read(name).decode("utf-8-sig")))
            if "elapsed_ms" not in (reader.fieldnames or []):continue
            rows=[{k:v if k in ("utc","start_utc") else int(v) for k,v in r.items()} for r in reader]
            if len(rows)<2:continue
            series=reduce_rows(rows)
            out["series"][name]=series
            for event in events:
                if not event["kind"].startswith("state-") or event["data"]["id"]!=series["pid"]:continue
                end=utc(event["utc"])
                window=[r for r in rows if end-60 < utc(r["utc"]) <= end]
                if len(window)>=2:
                    out["matched"][event["kind"]]=dict(span=utc(window[-1]["utc"])-utc(window[0]["utc"]),values={k:st.median([r[k] for r in window]) for k in RESOURCES},n=len(window))
        for e in events:
            d=e["data"]
            if e["kind"] in ("history-open","history-sample","history-depth"):
                h=out["history"].setdefault(d["case"],{}).setdefault(str(d["owner"]),{})
                if e["kind"]=="history-sample":
                    h.setdefault("edits",{})[str(d["edits"])]=d["private"]
                    h.setdefault("ms",[]).extend(d["latencies"])
                elif e["kind"]=="history-depth":h["depth"]=d["depth"]
                else:h["before"]=d["private"]
            if e["kind"] in ("layout-latencies","banner-delta","open-row","vault-dialog"):
                key=e["kind"]+("-"+str(d["tables"]) if "tables" in d else "")
                values=d["ms"] if isinstance(d["ms"],list) else [d["ms"]]
                out["operations"].setdefault(key,[]).extend(values)
        out["operations"]={k:dict(**timing(v),raw=v) for k,v in out["operations"].items()}
        out["blocks"]=[e for e in events if e["kind"] in ("layout-cycle","state-warm","soak-end","checkpoint-files","present-receipt","present-control","poll-trace","gpu-unavailable")]
        for case in out["history"].values():
            for owner in case.values():
                if "ms" in owner:owner["timing"]=timing(owner.pop("ms"))
        blocks=out["matched"]
        if "state-warm" in blocks and "state-block-5" in blocks:
            warm=blocks["state-warm"]["values"]
            final=blocks["state-block-5"]["values"]
            out["delta_after_fifty"]={k:final[k]-warm[k] for k in RESOURCES}
        if "state-block-8" in blocks:
            values=[blocks[f"state-block-{n}"]["values"]["private_bytes"]/MIB for n in range(2,9)]
            slopes=[(values[j]-values[i])/((j-i)*.5) for i in range(7) for j in range(i+1,7)]
            out["soak_private"]={"MiB":values,"slope_MiB_h":st.median(slopes),"last_minus_second_MiB":values[-1]-values[0]}
    return out

if __name__=="__main__":
    opts=argparse.ArgumentParser(description=__doc__)
    opts.add_argument("archives",type=Path,nargs="+")
    opts.add_argument("--out",type=Path,required=True)
    args=opts.parse_args()
    args.out.write_text(json.dumps([analyze(p) for p in args.archives],indent=2),encoding="utf-8")

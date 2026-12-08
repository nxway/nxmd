"""Reduce extracted Windows lane directories and Linux journals into machine-readable ledgers."""
import argparse
import collections
import csv
import json
import math
import re
import statistics
from pathlib import Path


def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def lines(path):
    return [json.loads(v) for v in path.read_text(encoding="utf-8-sig").splitlines() if v.strip()]


def dist(values):
    data = sorted(x for x in values if x is not None)
    if not data:
        return {"n": 0}
    def q(frac):
        return round(data[math.ceil(frac * len(data)) - 1], 3)
    return dict(n=len(data), p50=round(statistics.median(data), 3),
                p95=q(.95) if len(data) >= 20 else None, p99=q(.99) if len(data) >= 100 else None, maximum=round(data[-1], 3))


def summarize(root):
    times, resources, counts, catalogs, native = {}, {}, {}, {}, {}
    samples = collections.defaultdict(list)
    for path in sorted((root / "local").glob("run-*.jsonl")):
        trace = lines(path)
        tally = collections.Counter(v["state"] for v in trace)
        tally["unverified"] = tally["attempt"] - tally["verified"] - tally["rejected_expected"]
        counts[path.stem] = dict(tally)
        for v in trace:
            if "us" in v:
                samples[v["operation"]].append(v["us"] / 1000)
    for op, vals in samples.items():
        times["gpui/"+op] = dist(vals)
    for path in root.glob("local/catalog-*.jsonl"):
        catalogs[path.stem] = lines(path)
    for p in root.rglob("attempts.jsonl"):
        native[str(p.parent.relative_to(root))] = lines(p)
    for p in root.rglob("quick-open.json"):
        j=load(p)
        for k in ("openFilterDismissMs","queryToPresentedMs"):
            times[f"quick/{j['files']}/{k}"] = dist(j[k])
    for p in root.rglob("find.json"):
        j=load(p)
        for k in ("queryMs","rapidMs","revealMs","editToHighlightMs","frequentToHighlightMs"):
            times[str(p.parent.relative_to(root))+"/"+k] = dist(j[k] if isinstance(j[k],list) else [j[k]])
    for p in root.rglob("vault-search.json"):
        j=load(p)
        for b in j.get("samples", []):
            label=re.sub(r"-\d+$", "",b["name"])
            for k in ("completedPublicationMs","firstPublicationMs","endToObservedMs","firstObservedRowMs"):
                if b.get(k) is not None:
                    samples[f"scan/{j['files']}/{label}/{k}"].append(b[k])
    for k,v in samples.items():
        if k.startswith("scan/"):
            times[k]=dist(v)
    for p in root.rglob("path-ack.jsonl"):
        grouped=collections.defaultdict(list)
        for event in lines(p):
            if event["key"] in ("^%{LEFT}", "^%{RIGHT}", "^{ENTER}"):
                grouped[event["key"]].append(event["ms"])
        for key,vals in grouped.items():
            times[str(p.parent.relative_to(root))+"/"+key]=dist(vals)
    for p in root.rglob("vault-search.json"):
        j=load(p)
        times[f"scan/{j['files']}/warm_completions"]=dist([r["completedPublicationMs"] for r in j["samples"][1:]])
        times[f"scan/{j['files']}/heartbeat"]=dist([v for r in j["samples"] for v in r["heartbeatMs"]])
    for p in root.rglob("events.jsonl"):
        rows=lines(p)
        events=[r["data"] for r in rows if r.get("kind")=="timed"]
        if events:
            for k in events[0]:
                if k!="i": times["native/"+k]=dist([j.get(k) for j in events])
    for p in list(root.rglob("resources.csv"))+list(root.glob("faults/dense/evidence/4096-*.csv")):
        with p.open(encoding="utf-8-sig", newline="") as f:
            rows=list(csv.DictReader(f))
        if not rows or "private_bytes" not in rows[0]:
            continue
        label=str(p.relative_to(root))
        metrics={k:dict(first=int(rows[0][k]), last=int(rows[-1][k]),peak=max(int(v[k]) for v in rows))
                 for k in ("private_bytes","working_set_bytes","handles","threads","user","gdi","read_bytes","write_bytes")}
        intervals=[(int(y["elapsed_ms"])-int(x["elapsed_ms"]),int(y["cpu_ms"])-int(x["cpu_ms"])) for x,y in zip(rows,rows[1:])]
        intervals=[(d,c) for d,c in intervals if d>0]
        if intervals:
            rates=[c/d*100 for d,c in intervals]
            metrics.update(seconds=sum(d for d,c in intervals)/1000, cpu_median=statistics.median(rates),
                           cpu_mean=100*sum(c for d,c in intervals)/sum(d for d,c in intervals),
                           cpu_peak=max(rates),max_sample_gap_ms=max(d for d,c in intervals))
        resources[label]=dict(samples=len(rows),**metrics)
    def count_operations(path):
        tally = collections.Counter(entry["state"] for entry in lines(path))
        return {"attempted": tally["attempt"], "completed": tally["verified"],
                "rejected": tally["rejected_expected"],
                "unverified": tally["attempt"] - tally["verified"] - tally["rejected_expected"]}

    return dict(latency_ms=times, mixed_counts=counts, catalog=catalogs, native_attempts=native,
                storage_churn=count_operations(root / "local/churn.jsonl"),
                packaged_mixed=count_operations(root / "windows/mix/SystemMix/journal.jsonl"),
                crash_boundaries=lines(root / "local/fault.jsonl"),
                live_imports=lines(root / "faults/imports/imports/imports.jsonl"),
                vault_window_plateaus=lines(root / "focused/lifetime/receipts/observed/plateaus.jsonl"),
                process_counters=resources)



if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("evidence",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    args.output.write_text(json.dumps(summarize(args.evidence),indent=2,ensure_ascii=False)+"\n")

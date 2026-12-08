"""Reduce raw experiment output. Stage counters and wall spans overlap; never add them."""

import argparse, csv, json, statistics, collections
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("raw", type=Path)
p.add_argument("out", type=Path)
a = p.parse_args()
a.out.mkdir(parents=True, exist_ok=True)


def write(name, obj):
    (a.out / (name + ".json")).write_text(json.dumps(obj, indent=2))


def events(d):
    return list(map(json.loads, (d / "heap.jsonl").read_text().splitlines()))


def median(x):
    return statistics.median(x) if x else None


M = 1048576
rows = []
for d in sorted((a.raw / "paired").iterdir()):
    r = json.loads((d / "receipt.json").read_text())
    es = events(d)
    assert r["passed"]
    start = next(e for e in es if e.get("boundary") == "shape-begin")
    end = next(e for e in es if e.get("boundary") == "shape-end")
    cap = next((e for e in es if "channel_bytes" in e), None)
    rec = dict(r)
    for key in ("row_alloc", "row_realloc", "old_extent", "realloc_ns"):
        rec[key] = end[key] - start[key]
    rec.update(
        rust_peak=max(e.get("peak", 0) for e in es),
        span_ms={
            k: [e["ns"] / 1e6 for e in es if e.get("span") == k]
            for k in ("shape", "prepaint", "structural-scan", "line-index")
        },
        first_channel_bytes=sum(cap["channel_bytes"]) if cap else None,
        capacity=cap["row_capacity"] if cap else None,
        phase_bytes={
            e["stage"]: e["total"]
            for e in es
            if e.get("stage")
            in ("neutral", "draw-1", "settled", "draft", "saved", "undo", "closed")
        },
    )
    rows.append(rec)
write("linux", rows)
geos = {}
for d in sorted((a.raw / "geometry").glob("*-base")):
    pair = [events(q) for q in [d, d.parent / (d.name[:-4] + "exact")]]
    arrays = [[e for e in es if "geometry_rows" in e] for es in pair]
    geos[d.name[:-5]] = {
        "passes": len(arrays[0]),
        "same": arrays[0] == arrays[1],
        "fully_hashed": all(r["geometry_rows"] <= 5000 for r in arrays[0]),
    }
    assert arrays[0] == arrays[1]
write("geometry", geos)
sparse = []
for path in sorted((a.raw / "sparse").glob("*.csv")):
    groups = collections.defaultdict(list)
    with path.open() as f:
        for r in csv.DictReader(f):
            groups[r["bit"], r["repr"], r["access"]].append(r)
    for (bit, rep, access), vs in groups.items():
        first = vs[0]
        sparse.append(
            dict(
                case=path.stem,
                bit=int(bit),
                repr=rep,
                access=access,
                occupied=int(first["occupied"]),
                rows=int(first["rows"]),
                capacity=int(first["capacity_bytes"]),
                width=int(first["width"]),
                median_ns=median(
                    [int(r["ns"]) / int(r["lookups"]) for r in vs if r["rep"] != "0"]
                ),
            )
        )
write("sparse", sparse)
models = json.loads((a.raw / "models.json").read_text())
m = dict(
    differential=models["differential"],
    snap_bytes=models["saturation"]["snapshot_payload"],
    delta_bytes=models["saturation"]["delta_payload"],
    index={},
    io={},
    io_controls=models["io"]["controls"],
)
for k in (10, 100, 1024, 4096):
    vs = [r for r in models["index"] if r["kib"] == k]
    m["index"][k] = [
        median([r[q] / 1e6 for r in vs]) for q in ("full_ns", "incremental_ns")
    ]
for n in (100, 4):
    m["io"][n] = [
        median(
            [
                r["ns"] / 1e6
                for r in models["io"]["samples"]
                if r["files"] == n and r["stream"] == stream and r["rep"]
            ]
        )
        for stream in (False, True)
    ]
write("models", m)
if (a.raw / "cold").exists():
    cold = []
    for d in sorted((a.raw / "cold").glob("*/*-exact")):
        es = events(d)
        rec = json.loads((d / "receipt.json").read_text())
        cold.append(
            dict(
                case=rec["case"],
                mode=d.parent.name,
                passed=rec["passed"],
                peak=max(e.get("peak", 0) for e in es),
                first_draw=next(
                    (e["total"] for e in es if e.get("stage") == "draw-1"), None
                ),
                closed=next(
                    (e["total"] for e in es if e.get("stage") == "closed"), None
                ),
                jumps_ms=[e["jump_ns"] / 1e6 for e in es if "jump_ns" in e],
                census=next((e for e in es if "geometry_rows" in e), None),
            )
        )
    write("cold", cold)

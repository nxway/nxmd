"""Summarize measured warm full-copy, matched retirement and painted Find controls."""

import sys, json, statistics, math
from pathlib import Path

w, o = map(Path, sys.argv[1:])


def med(arr):
    return statistics.median(arr)


def dist(arr):
    arr = sorted(arr)
    return {
        "n": len(arr),
        "median": med(arr),
        "max": arr[-1],
        "p95": arr[math.ceil(0.95 * len(arr)) - 1] if len(arr) >= 20 else None,
    }


copy = []
paint = []
for p in sorted(w.glob("copy-*/*/events.jsonl")):
    es = list(map(json.loads, p.read_text().splitlines()))
    assert es[-1]["kind"] == "exit"
    # First iteration of each reopen is retained but excluded from the warm statistic.
    actions = [r["data"] for r in es if r["kind"] == "copy"]
    assert len(actions) == 18
    phases = [r["data"] for r in es if r["kind"] == "matched"]
    assert all(x["drafts"] == 0 for x in phases)
    copy.append(
        dict(lane=p.parents[1].name, mode=p.parent.name, phases=phases, samples=actions)
    )
for p in sorted(w.glob("painted-*/*/find.json")):
    r = json.loads(p.read_text(encoding="utf-8-sig"))
    assert (
        r["sha256"].lower()
        == "8906d7e8e10c97cb379889dc3f46f66d5356290e5fa5d7759173a7c0e6170430"
    )
    paint.append(dict(kib=p.parents[1].name, mode=p.parent.name, data=r))
o.write_text(json.dumps(dict(copy=copy, paint=paint), indent=2))
for m in ("base", "exact"):
    rs = [r for r in copy if r["mode"] == m]
    print(m)
    for k in ("clipboard_ms", "through_end_ms"):
        print(
            k,
            dist([a[k] for r in rs for a in r["samples"] if a["rep"] > 0]),
            [round(med([a[k] for a in r["samples"] if a["rep"] > 0]), 1) for r in rs],
        )
    for r in rs:
        print(
            r["lane"],
            [
                (v["handles"], round(v["private"] / 1048576, 1), v["threads"])
                for v in r["phases"]
            ],
        )

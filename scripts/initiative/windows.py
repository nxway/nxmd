"""Reconcile binary and fixture identities, phase counters, allocation boundaries and action receipts."""

import argparse, csv, json, statistics, collections
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("windows", type=Path)
p.add_argument("output", type=Path)
a = p.parse_args()
out = []
for d in sorted(a.windows.glob("paired-*/*")):
    if not d.is_dir():
        continue
    fx = json.loads((d / "fixture.json").read_text(encoding="utf-8-sig"))
    ev = [
        json.loads(l)
        for l in (d / "events.jsonl").read_text(encoding="utf-8-sig").splitlines()
    ]
    heap = list(map(json.loads, (d / "heap.jsonl").read_text().splitlines()))
    ph = {e["data"]["phase"]: e["data"] for e in ev if e["kind"] == "point"}
    times = collections.defaultdict(list)
    for e in ev:
        if e["kind"] == "timed":
            times[e["data"]["op"]].append(e["data"]["ms"])
    env = next(e["data"] for e in ev if e["kind"] == "environment")
    assert (
        env["hash"].lower()
        == "8906d7e8e10c97cb379889dc3f46f66d5356290e5fa5d7759173a7c0e6170430"
    )
    assert (
        ev[-1]["kind"] == "exit"
        and len(times["edit-select-copy"]) == len(times["undo-save"]) == 5
    )
    with (d / "process.csv").open() as f:
        samples = list(csv.DictReader(f))
    idx = next(i for i, e in enumerate(heap) if e.get("rows") == fx["lines"])
    before = next(e for e in reversed(heap[:idx]) if e.get("boundary") == "shape-begin")
    after = next(e for e in heap[idx:] if e.get("boundary") == "shape-end")
    mode, case = d.name.split("-", 1)
    r = dict(
        case=case,
        mode=mode,
        lane=d.parent.name,
        fixture=fx,
        environment=env,
        phases=ph,
        times_ms=times,
        open_session_ms=next(e["data"]["ms"] for e in ev if e["kind"] == "open-row"),
        shape_ms=next(e["ns"] / 1e6 for e in heap[idx:] if e.get("span") == "shape"),
        cold_realloc=after["row_realloc"] - before["row_realloc"],
        realloc_ms=(after["realloc_ns"] - before["realloc_ns"]) / 1e6,
        sampled_private_peak=max(int(e["private"]) for e in samples),
        rust_peak=max(e.get("peak", 0) for e in heap),
        sampler_median_step=statistics.median(
            int(y["tick"]) - int(x["tick"]) for x, y in zip(samples, samples[1:])
        ),
        samples=len(samples),
        cpu_ms=ph["closed-5"]["cpu"] - ph["neutral"]["cpu"],
        handle_delta=ph["closed-5"]["handles"] - ph["neutral"]["handles"],
        peak_ws=max(int(e["working"]) for e in samples),
        first_row_buffers=sum(heap[idx]["channel_bytes"]),
        sparse_slots=heap[idx]["row_capacity"],
    )
    out.append(r)
assert len(out) == 24
for r in out:
    a2 = [v for v in out if v["case"] == r["case"] and v["lane"] == r["lane"]]
    assert len(a2) == 2 and a2[0]["fixture"] == a2[1]["fixture"]
a.output.write_text(json.dumps(out, indent=2))

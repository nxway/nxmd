"""Inventory receipts, verify archived artifact digests and preserve all terminal jump outcomes."""
import hashlib
import json
import sys
from pathlib import Path

raw, destination, manifest = map(Path, sys.argv[1:])
def read_events(p):
    return [json.loads(line) for line in p.read_text().splitlines()]

for a in json.loads(manifest.read_text()):
    archive = raw / "windows-zips" / (a["name"] + ".zip")
    assert hashlib.sha256(archive.read_bytes()).hexdigest() == a["digest"].removeprefix("sha256:")
suites = {}
for p in sorted((raw / "suites").glob("*.log")):
    suites[p.stem] = [line for line in p.read_text().splitlines() if line.startswith("test result:")]
ledger = {"suites": suites, "trials": {}, "anchor_samples": {}, "cpu": {}, "ready_media": {}}
for p in sorted(raw.glob("**/receipt.json")):
    receipt = json.loads(p.read_text())
    ledger["trials"][str(p.parent.relative_to(raw))] = receipt
for p in sorted((raw / "anchor-sample").glob("*/*/heap.jsonl")):
    es = read_events(p)
    ledger["anchor_samples"][str(p.parent.relative_to(raw))] = {
        "whole_workload_peak": max(e.get("peak", 0) for e in es),
        "closed": next(e["total"] for e in es if e.get("stage") == "closed"),
        "observations": [e for e in es if "status" in e],
    }
for p in sorted((raw / "thread-cpu").glob("*/heap.jsonl")):
    ledger["cpu"][p.parent.name] = [e for e in read_events(p) if "thread_cpu_ns" in e]
for p in sorted((raw / "ready-media").glob("*/heap.jsonl")):
    ledger["ready_media"][p.parent.name] = [e for e in read_events(p) if "images" in e]
assert sum(not v["passed"] for v in ledger["trials"].values()) == 4
destination.write_text(json.dumps(ledger, indent=2))

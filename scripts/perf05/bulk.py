"""Counterbalanced whole-source replacements using optimized editor-crate code and thread CPU."""

import argparse
import json
import os
from pathlib import Path

from run import digest, fixture, run

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("binaries", type=Path)
p.add_argument("output", type=Path)
args = p.parse_args()
out = args.output.resolve()
out.mkdir(parents=True, exist_ok=False)
path = out / "replacement.md"
path.write_bytes(fixture(4 * 1024**2))
data = {"fixture_sha256": digest(path), "binary_sha256": {}, "trials": []}
for pair in range(4):
    order = ("snapshot", "hybrid") if pair % 2 == 0 else ("hybrid", "snapshot")
    for mode in order:
        binary = (args.binaries / f"{mode}-opt-editor").resolve()
        data["binary_sha256"][mode] = digest(binary)
        log = out / f"bulk-{pair + 1}-{mode}.log"
        run(
            binary,
            "perf05_optimized_bulk",
            dict(os.environ, PERF05_FIXTURE=str(path)),
            log,
        )
        rows = [
            list(map(int, line.split("P5 bulk ")[1].split()))
            for line in log.read_text().splitlines()
            if "P5 bulk " in line
        ]
        assert [row[0] for row in rows] == list(range(24))
        data["trials"].append({"pair": pair + 1, "mode": mode, "ns": rows})
data["columns"] = [
    "sample",
    "replace_thread_cpu",
    "replace_wall",
    "undo_thread_cpu",
    "undo_wall",
    "redo_thread_cpu",
    "redo_wall",
]
(out / "bulk.json").write_text(json.dumps(data, separators=(",", ":")) + "\n")
path.unlink()

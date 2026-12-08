"""Small-source crossover and an unprivileged workspace checkpoint fault."""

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
path = out / "tiny.md"
path.write_bytes(fixture(64))
meta = {"fixture_bytes": 64, "sha256": digest(path), "fault_binaries": {}}
for mode in ("snapshot", "hybrid"):
    binary = (args.binaries / f"{mode}-fault-host").resolve()
    meta["fault_binaries"][mode] = digest(binary)
    run(
        binary,
        "perf05_checkpoint_permission_fault",
        dict(os.environ),
        out / f"{mode}-fault.log",
    )
for pair in range(4):
    order = ("snapshot", "hybrid") if pair % 2 == 0 else ("hybrid", "snapshot")
    for mode in order:
        binary = (args.binaries / f"{mode}-editor").resolve()
        run(
            binary,
            "perf05_saturation",
            dict(os.environ, PERF05_FIXTURE=str(path)),
            out / f"tiny-{pair + 1}-{mode}.log",
        )
(out / "supplement.json").write_text(json.dumps(meta, indent=2) + "\n")

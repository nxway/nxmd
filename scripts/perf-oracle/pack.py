"""Preserve reduced receipts and original measurement, process, build and test logs."""

import argparse
import gzip
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

p = argparse.ArgumentParser(description=__doc__)
for arg in ("build", "results", "suites", "destination"):
    p.add_argument(arg, type=Path)
p.add_argument("--tail", type=Path, help="directory from check_tail.py")
a = p.parse_args()
r = json.loads((a.results / "results.json").read_text())
suites = json.loads((a.suites / "suites.json").read_text())
assert suites["subject"] == r["build"]["subject"]
a.destination.mkdir(parents=True, exist_ok=False)
(a.destination / "results.json.gz").write_bytes(
    gzip.compress((a.results / "results.json").read_bytes(), compresslevel=9, mtime=0)
)
with ZipFile(
    a.destination / "raw.zip", "w", compression=ZIP_DEFLATED, compresslevel=9
) as z:
    for name in ["build.json", "build.log", "cargo.jsonl"]:
        z.write(a.build / name, "build/" + name)
    for path in sorted(a.suites.iterdir()):
        z.write(path, "suites/" + path.name)
    if a.tail is not None:
        assert (a.tail / "tail-control.json").is_file()
        for path in sorted(a.tail.rglob("*")):
            if path.is_file():
                z.write(path, "tail/" + str(path.relative_to(a.tail)))
    for d in sorted(a.results.iterdir()):
        if d.is_dir():
            for path in sorted(d.iterdir()):
                z.write(path, "raw/" + d.name + "/" + path.name)
with ZipFile(a.destination / "raw.zip") as z:
    assert z.testzip() is None

"""Check value stability and a real one-byte glyph change below the former 5,000-row cap."""

import argparse
import hashlib
import json
from pathlib import Path

from run import child

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("build", type=Path)
p.add_argument("output", type=Path)
a = p.parse_args()
build = a.build.resolve()
out = a.output.resolve()
out.mkdir()
rows = []
for i, last in enumerate((b"A", b"A", b"B")):
    data = b"plain line\n" * 8192 + last
    sha = hashlib.sha256(data).hexdigest()
    r = child(build, out / f"trial-{i}", "tail-control", "census", data, sha)
    rows.append(r["sequence"][r["first"]])
for k in ("fields", "source", "publication", "caps", "growth"):
    assert rows[0][k] == rows[1][k], k
assert rows[0]["publication"] == rows[2]["publication"] == 8193
assert (
    rows[0]["source"] != rows[2]["source"]
    and rows[0]["fields"][0] != rows[2]["fields"][0]
)
(out / "tail-control.json").write_text(json.dumps(rows, indent=2) + "\n")

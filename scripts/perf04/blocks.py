"""Upper bounds for whole-block discard from first-frame rows in the published real-app census."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("census", type=Path)
parser.add_argument("memory_branch", type=Path)
args = parser.parse_args()
fixture = runpy.run_path(str(args.memory_branch / "scripts/memory/fixture.py"))["generate"]
out = {}
for size, style in [(4096, "plain"), (4096, "formatted"), (256, "rtl"), (256, "distinct")]:
    case = f"{size}-{style}"
    folder = args.census / (case + "-exact")
    receipt = json.loads((folder / "receipt.json").read_text())
    source = fixture(size, style)
    mask = (folder / "rows.bin").read_bytes()
    lines = source.split(b"\n")
    assert receipt["passed"] and len(mask) == len(lines) == receipt["rows"]
    assert hashlib.sha256(source).hexdigest() == receipt["sha256"]
    # Bits 0..5 denote widget, mark, background, RTL, table and inline math.
    # Bit 6 is the display/source map. Keep that map even in a metric-only candidate.
    # Width, transformed text, viewport/selection, or incompatible caches can further reduce eligibility.
    nonempty = [bool(line.rstrip(b"\r")) for line in lines]
    guard = [bool(value & 63) for value in mask]
    rowwise = sum(used and not protected for used, protected in zip(nonempty, guard))
    options = {}
    for size_rows in (8, 16, 64, 256):
        slots = range(0, len(mask), size_rows)
        owned = [i for i in slots if not any(guard[i:i+size_rows])]
        options[size_rows] = dict(blocks=len(slots), noProtectedRow=len(owned),
                                  upperNonemptyRows=sum(sum(nonempty[i:i+size_rows]) for i in owned))
    out[case] = dict(rows=len(mask), source=receipt["sha256"], mask=hashlib.sha256(mask).hexdigest(),
                     rowwiseUpperNonempty=rowwise, blockOptions=options)
print(json.dumps(out, indent=2))

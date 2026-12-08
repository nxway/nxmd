"""Use measured row occupancy masks. Timed outputs include verification and keep all repetitions."""

from pathlib import Path
import json, sys, subprocess

root, out, binary = map(Path, sys.argv[1:])
out.mkdir()
for d in sorted(root.iterdir()):
    rec = json.loads((d / "receipt.json").read_text())
    assert rec["passed"]
    raw = d / "rows.bin"
    mask = raw.read_bytes()
    events = [json.loads(l) for l in (d / "heap.jsonl").read_text().splitlines()]
    cold = next(r for r in events if "channel_bytes" in r)
    assert cold["rows"] == len(mask) == rec["rows"]
    widths = [
        cold["channel_bytes"][i] // cold["row_capacity"] for i in (2, 6, 3, 9, 4, 7, 5)
    ]

    def execute(tag, path):
        with (out / (tag + ".csv")).open("w") as f:
            f.write(
                "bit,width,rows,occupied,repr,capacity_bytes,access,rep,lookups,ns,checksum\n"
            )
            f.flush()
            subprocess.run(
                [binary.resolve(), path, ",".join(map(str, widths))],
                stdout=f,
                check=True,
            )

    execute(d.name, raw)
    if d.name == "4096-plain-exact":
        for name, pred in [
            ("1pct", lambda i: i % 100 == 0),
            ("half", lambda i: i % 2 == 0),
            ("full", lambda i: True),
            ("cluster", lambda i: (i // 256) % 100 == 0),
        ]:
            path = out / (name + ".bin")
            path.write_bytes(bytes(127 if pred(i) else 0 for i in range(len(mask))))
            execute(name, path)

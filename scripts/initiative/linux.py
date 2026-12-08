"""One real workspace per fixture/mode. No access to user notes. Keep every attempt."""

import argparse, hashlib, json, os, resource, runpy, subprocess, time
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("binary", type=Path)
p.add_argument("lab", type=Path)
p.add_argument("output", type=Path)
p.add_argument(
    "--cases",
    nargs="+",
    default="0-empty 0-one 0-crlf 10-plain 100-plain 256-distinct 128-paragraph 16-unbroken 64-unicode 256-rtl 256-heading 512-mixed 0-edge 0-edgeplus 0-rich 4096-plain 4096-formatted".split(),
)
p.add_argument("--census", action="store_true")
p.add_argument("--geometry", action="store_true")
p.add_argument("--exact-only", action="store_true")
a = p.parse_args()
generate = runpy.run_path(str(a.lab / "scripts/memory/fixture.py"))["generate"]
a.output.mkdir(parents=True, exist_ok=True)
rich = (
    "## Header\r\n\r\n**bold** and [link](Note.md) e\u0301 שלום\r\n- [x] checklist\r\n"
    "| first | next |\r\n| --- | --- |\r\n| long | 東京 |\r\n\r\n"
    "> quote\r\n\r\n```rs\r\nlet a = 1;\r\n```\r\n\r\n$x$\r\n---\r\n![](missing.png)\r\n"
) * 16
special = {
    "ready": ("Header\n\n" + ("![asset](asset.png)\n\nText 東京\n\n" * 18)).encode(),
    "empty": b"",
    "one": b"x",
    "crlf": b"\xef\xbb\xbf\r\n\r\n",
    "edge": b"a\n" * 4095,
    "edgeplus": b"a\n" * 4096,
    "rich": rich.encode(),
}
for k, case in enumerate(a.cases):
    size, style = case.split("-")
    data = special[style] if style in special else generate(int(size), style)
    for mode in (
        ("exact",)
        if a.census or a.exact_only
        else (("base", "exact") if k % 2 == 0 else ("exact", "base"))
    ):
        d = (a.output / (case + "-" + mode)).resolve()
        d.mkdir()
        note = d / "fixture.md"
        note.write_bytes(data)
        env = {
            **os.environ,
            "NXMD_PROFILE_NOTE": str(note),
            "NXMD_PROC_TRACE": str(d / "smaps.txt"),
            "NXMD_HEAP_TRACE": str(d / "heap.jsonl"),
            "NXMD_HEAP_EDIT": "1",
        }
        env.pop("NXMD_EXACT_ROW_EXPERIMENT", None)
        if mode == "exact":
            env["NXMD_EXACT_ROW_EXPERIMENT"] = "1"
        if a.census:
            env["NXMD_CHANNEL_CENSUS"] = str(d / "rows.bin")
        if a.geometry:
            env["NXMD_GEOMETRY_PROBE"] = "1"
        cpu = lambda: sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
        t = time.monotonic()
        c = cpu()
        with (d / "run.log").open("w") as f:
            try:
                r = subprocess.run(
                    [str(a.binary.resolve()), "memory_owner_probe", "--nocapture"],
                    stdout=f,
                    stderr=subprocess.STDOUT,
                    env=env,
                    timeout=140,
                ).returncode
            except subprocess.TimeoutExpired:
                r = -1
        rec = dict(
            case=case,
            mode=mode,
            bytes=len(data),
            rows=data.count(b"\n") + 1,
            sha256=hashlib.sha256(data).hexdigest(),
            seconds=time.monotonic() - t,
            cpu_s=cpu() - c,
            code=r,
            passed=r == 0 and "1 passed;" in (d / "run.log").read_text(),
        )
        (d / "receipt.json").write_text(json.dumps(rec))
        print(case, mode, rec["passed"], round(rec["seconds"], 2), flush=True)
        note.unlink()

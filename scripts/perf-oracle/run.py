"""Execute a GPUI lifecycle in a new child for each case and measurement mode."""

import argparse
import ast
import fcntl
import hashlib
import json
import os
import runpy
import subprocess
import time
from pathlib import Path

CASES = [
    "0-empty",
    "0-one",
    "0-crlf",
    "10-plain",
    "100-plain",
    "256-distinct",
    "128-paragraph",
    "16-unbroken",
    "64-unicode",
    "256-rtl",
    "256-heading",
    "512-mixed",
    "0-edge",
    "0-edgeplus",
    "0-rich",
    "4096-plain",
    "4096-formatted",
    "0-newline",
    "0-ready",
]
STAGES = [
    "neutral",
    "open-return",
    "draw-1",
    "draw-2",
    "settled",
    "edited",
    "draft",
    "saved",
    "undo",
    "closed",
]


def fixtures(build):
    initiative = build / "initiative"
    # Read the exact fixture definitions, without running the pinned two-mode experiment.
    source = initiative / "scripts/initiative/linux.py"
    assignments = [
        stmt
        for stmt in ast.parse(source.read_text()).body
        if isinstance(stmt, ast.Assign)
        and isinstance(stmt.targets[0], ast.Name)
        and stmt.targets[0].id in ("rich", "special")
    ]
    assert len(assignments) == 2
    ns = {}
    exec(compile(ast.Module(assignments, type_ignores=[]), str(source), "exec"), ns)  # noqa: S102 - the builder exports the pinned research fixture definitions.
    special = {**ns["special"], "newline": b"\n"}
    generate = runpy.run_path(str(build / "memory/scripts/memory/fixture.py"))[
        "generate"
    ]
    research = {
        x["case"]: x
        for x in json.loads(
            (initiative / "docs/evidence/performance-initiative/linux.json").read_text()
        )
        if x["mode"] == "base"
    }

    def fixture(case):
        size, name = case.split("-")
        data = special[name] if name in special else generate(int(size), name)
        sha = hashlib.sha256(data).hexdigest()
        if case in research:
            assert (len(data), data.count(b"\n") + 1, sha) == tuple(
                research[case][k] for k in ("bytes", "rows", "sha256")
            )
        return data, sha

    return fixture


def child(build, path, case, mode, data, sha):
    path.mkdir()
    note = path / "fixture.md"
    note.write_bytes(data)
    env = {k: v for k, v in os.environ.items() if not k.startswith("NXMD_")}
    env.update(
        NXMD_PROFILE_NOTE=str(note),
        NXMD_HEAP_TRACE=str(path / "heap.jsonl"),
        NXMD_PROC_TRACE=str(path / "smaps.txt"),
        NXMD_HEAP_EDIT="1",
    )
    if case == "0-ready":
        env["NXMD_READY_MEDIA"] = "1"
    if mode == "census":
        env["NXMD_PUBLICATION_CENSUS"] = "1"
    start = time.monotonic()
    with (path / "process.log").open("w") as log:
        result = subprocess.run(
            [build / "probe", "memory_owner_probe", "--nocapture", "--test-threads=1"],
            env=env,
            stdout=log,
            stderr=subprocess.STDOUT,
            timeout=420,
            check=False,
        )
    rec = {
        "case": case,
        "mode": mode,
        "bytes": len(data),
        "rows": data.count(b"\n") + 1,
        "sha256": sha,
        "code": result.returncode,
        "seconds": time.monotonic() - start,
    }
    rec["passed"] = (
        rec["code"] == 0
        and "test result: ok. 1 passed;" in (path / "process.log").read_text()
    )
    (path / "receipt.json").write_text(json.dumps(rec) + "\n")
    assert rec["passed"], (case, mode, path / "process.log")
    events = [
        json.loads(line) for line in (path / "heap.jsonl").read_text().splitlines()
    ]
    phases = {
        x["stage"]: x
        for x in events
        if "stage" in x and x["stage"] in (*STAGES, "asset-ready", "diagnostic-trim")
    }
    expected = [
        *STAGES[:2],
        *(["asset-ready"] if case == "0-ready" else []),
        *STAGES[2:],
        "diagnostic-trim",
    ]
    assert list(phases) == expected, (case, list(phases))
    if mode == "peak":
        assert all("publication" not in e for e in events)
        rec["through_close_peak"] = phases["closed"]["peak"]
        rec["through_trim_peak"] = phases["diagnostic-trim"]["peak"]
        rec["phase_live_peak"] = {p: [r["total"], r["peak"]] for p, r in phases.items()}
    else:
        rec["sequence"] = []
        phase = "initial"
        for e in events:
            if e.get("stage") in expected:
                phase = e["stage"]
            if "publication" in e:
                rec["sequence"].append(dict(after=phase, **e))
        assert rec["sequence"], case
        original = [
            x
            for x in rec["sequence"]
            if x["after"]
            in ["neutral", "open-return", "asset-ready", "draw-1", "draw-2"]
            and x["publication"] == rec["rows"]
        ]
        assert original, (case, "missing first open publication")
        rec["first"] = rec["sequence"].index(original[0])
        rec["max_images"] = max(x["images"] for x in rec["sequence"])
        if case == "0-ready":
            assert rec["max_images"] > 0
    note.unlink()
    (path / "receipt.json").write_text(json.dumps(rec) + "\n")
    return rec


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("build", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--cases", nargs="+", choices=CASES, default=CASES)
    p.add_argument(
        "--modes", nargs="+", choices=["census", "peak"], default=["census", "peak"]
    )
    p.add_argument(
        "--large-lock", type=Path, default=Path("/tmp/nxmd-large-child.lock")
    )
    a = p.parse_args()
    build = a.build.resolve()
    out = a.output.resolve()
    out.mkdir()
    make = fixtures(build)
    meta = json.loads((build / "build.json").read_text())
    assert (
        hashlib.sha256((build / "probe").read_bytes()).hexdigest()
        == meta["diagnostic_binary"]
    )
    receipts = []
    for case in a.cases:
        data, sha = make(case)
        for mode in a.modes:
            with a.large_lock.open("a") as lock:
                if len(data) >= 4194304:
                    fcntl.flock(lock, fcntl.LOCK_EX)
                r = child(build, out / (case + "-" + mode), case, mode, data, sha)
                receipts.append(r)
            print(case, mode, round(r["seconds"], 2), flush=True)
    (out / "results.json").write_text(
        json.dumps({"build": meta, "trials": receipts}, separators=(",", ":")) + "\n"
    )


if __name__ == "__main__":
    main()

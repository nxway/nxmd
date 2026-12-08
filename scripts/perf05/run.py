"""Fresh process pairs against two isolated editor test executables and host test executables."""

import argparse
import collections
import hashlib
import json
import math
import os
import platform
import statistics
import subprocess
import sys
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(binary, name, env, log, *, suite=False):
    args = [str(binary)]
    if suite:
        args += ["--skip", "perf05_", "--test-threads=1"]
    else:
        args += [name, "--nocapture", "--test-threads=1"]
    with log.open("w") as stream:
        result = subprocess.run(
            args, env=env, stdout=stream, stderr=subprocess.STDOUT, check=False
        )
    receipt = log.read_text()
    if result.returncode or (
        "; 0 failed;" not in receipt
        or (not suite and "test result: ok. 1 passed;" not in receipt)
    ):
        print(receipt[-2400:], file=sys.stderr)
        raise RuntimeError(f"failed test or empty filter: {log}")


def fixture(size):
    line = b"abc def ghi jkl mno pqr stu vwx\n"
    return (line * (size // len(line) + 1))[:size]


def measure(args):
    out = args.output.resolve()
    out.mkdir(exist_ok=False, parents=True)
    env = dict(os.environ, PERF05_SEQUENCE=str(args.sequence.resolve()))
    binaries = {
        mode: {k: (args.binaries / f"{mode}-{k}").resolve() for k in ("editor", "host")}
        for mode in ("snapshot", "hybrid")
    }
    meta = {
        "platform": platform.platform(),
        "cpu": next(
            x.split(": ", 1)[1]
            for x in Path("/proc/cpuinfo").read_text().splitlines()
            if x.startswith("model name")
        ),
        "memory_limit": Path("/sys/fs/cgroup/memory.max").read_text().strip(),
        "cpu_quota": Path("/sys/fs/cgroup/cpu.max").read_text().strip(),
        "affinity": sorted(os.sched_getaffinity(0)),
        "artifacts": {
            mode: {k: digest(v) for k, v in items.items()}
            for mode, items in binaries.items()
        },
        "sequence_sha256": digest(args.sequence),
        "sequence_counts": collections.Counter(
            row.split("\t", 1)[0] for row in args.sequence.read_text().splitlines()
        ),
        "fixtures": {},
    }
    for kind in ("editor", "host"):
        for mode, files in binaries.items():
            run(
                files[kind],
                "perf05_sequence" if kind == "editor" else "perf05_durable_history",
                env,
                out / f"{mode}-{kind}-behavior.log",
            )
            if kind == "editor":
                run(
                    files[kind],
                    "perf05_multi_splice_command",
                    env,
                    out / f"{mode}-command.log",
                )
                for name in (
                    "perf05_format_while_composing",
                    "perf05_builder_after_undo",
                ):
                    run(files[kind], name, env, out / f"{mode}-{name}.log")
            run(files[kind], "", env, out / f"{mode}-{kind}-suite.log", suite=True)
    measurements = []
    for kib in (100, 256, 1024, 4096):
        path = out / "fixture.md"
        path.write_bytes(fixture(kib * 1024))
        meta["fixtures"][kib] = digest(path)
        case = "large_replacement" if kib == 4096 else "saturation"
        for pair in range(4):
            order = ("snapshot", "hybrid") if pair % 2 == 0 else ("hybrid", "snapshot")
            for mode in order:
                log = out / f"{case}-{kib}-{pair + 1}-{mode}.log"
                run(
                    binaries[mode]["editor"],
                    "perf05_" + case,
                    dict(env, PERF05_FIXTURE=str(path)),
                    log,
                )
                sample = {
                    "kib": kib,
                    "pair": pair + 1,
                    "mode": mode,
                    "order": list(order),
                    "memory": {},
                    "timings_ns": {},
                }
                for line in log.read_text().splitlines():
                    if "P5 memory " in line:
                        stage, *values = line.split("P5 memory ")[1].split()
                        fields = (
                            "undo",
                            "redo",
                            "source_capacity",
                            "history_heap",
                            "process_live_rust",
                            "rss_anon_kib",
                        )
                        sample["memory"][stage] = dict(
                            zip(fields, map(int, values), strict=True)
                        )
                    elif "P5 timings " in line:
                        op, timings = line.split("P5 timings ")[1].split(" ", 1)
                        values = json.loads(timings)
                        assert len(values) == (24 if kib == 4096 else 256)
                        sample["timings_ns"][op] = values
                assert len(sample["timings_ns"]) == 3 and sample["memory"]
                measurements.append(sample)
        path.unlink()
    (out / "measurements.json").write_text(
        json.dumps(measurements, separators=(",", ":")) + "\n"
    )
    (out / "environment.json").write_text(json.dumps(meta, indent=2) + "\n")
    summarize(measurements, out / "summary.json")


def summarize(rows, path):
    summary = {}
    for kib in sorted({r["kib"] for r in rows}):
        summary[kib] = {}
        for mode in ("snapshot", "hybrid"):
            cells = [r for r in rows if r["kib"] == kib and r["mode"] == mode]
            times = {}
            for action in cells[0]["timings_ns"]:
                launches = []
                for r in cells:
                    distribution = sorted(r["timings_ns"][action])
                    launches.append(
                        {
                            "p50_us": statistics.median(distribution) / 1000,
                            "p95_us": distribution[
                                math.ceil(0.95 * len(distribution)) - 1
                            ]
                            / 1000,
                        }
                    )
                times[action] = launches
            stage = "saturated" if kib != 4096 else "large"
            footprint = [c["memory"][stage] for c in cells]
            entry = {"stage": stage, "memory": footprint, "timings": times}
            if kib != 4096:
                entry["live_rust_growth"] = [
                    c["memory"][stage]["process_live_rust"]
                    - c["memory"]["empty"]["process_live_rust"]
                    for c in cells
                ]
            summary[kib][mode] = entry
    path.write_text(json.dumps(summary, indent=2) + "\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binaries", type=Path)
    p.add_argument("sequence", type=Path)
    p.add_argument("output", type=Path)
    measure(p.parse_args())

"""Reduce matched editor lifecycles, physical occupancy, reads and action distributions."""

import argparse
import json
from itertools import groupby
from pathlib import Path
from statistics import median
from zipfile import ZIP_DEFLATED, ZipFile


def load(p):
    return json.loads(p.read_text())


def events(p):
    return [json.loads(l) for l in p.read_text().splitlines()]


def metric(values):
    ordered = sorted(values)
    assert len(ordered) == 20
    return {"p50": median(ordered) / 1e6, "p95": ordered[18] / 1e6}


def summarize(build, raw, locked, dest):
    dest.mkdir(parents=True, exist_ok=False)
    results = {
        "provenance": load(build / "manifest.json"),
        "cases": {},
        "reads_ns": {},
        "actions_ms": {},
        "action_flags": [],
        "locked_tests": {},
    }
    assert (locked / "sha.txt").read_text().strip() == results["provenance"][
        "subjects"
    ]["pages"]["subject"]
    for fname in ["editor", "workspace", "storage"]:
        log = (locked / (fname + ".log")).read_text()
        results["locked_tests"][fname] = [
            l for l in log.splitlines() if l.startswith("test result:")
        ]
        assert all(
            "ok." in l and "0 failed;" in l for l in results["locked_tests"][fname]
        )
    for d in sorted((raw / "trials").glob("*-peak-dense")):
        case = d.name.removesuffix("-peak-dense")
        pair = {}
        observations = []
        for variant in ("dense", "pages"):
            peak = load(raw / "trials" / f"{case}-peak-{variant}" / "receipt.json")
            cpath = raw / "trials" / f"{case}-census-{variant}"
            census = load(cpath / "receipt.json")
            assert peak["passed"] and census["passed"]
            seq = census["sequence"]
            stats = [r for r in events(cpath / "heap.jsonl") if "physical_rows" in r]
            assert len(stats) == len(seq)
            obs = [
                (
                    s["after"],
                    s["publication"],
                    s["placeholder"],
                    s["source"],
                    tuple(s["fields"]),
                    tuple(st["positives"]),
                )
                for s, st in zip(seq, stats)
            ]
            observations.append(obs)
            pair[variant] = {
                "sha256": peak["sha256"],
                "source_bytes": peak["bytes"],
                "rows": peak["rows"],
                "snapshots": len(seq),
                "row_visits": sum(s["publication"] for s in seq),
                "first_backing": stats[census["first"]],
                "maximum_widget_types": [
                    max(st["positives"][i] for st in stats) for i in range(5)
                ],
                "minimum_images": min(st["positives"][1] for st in stats),
                "through_close_peak": peak["through_close_peak"],
                "through_trim_peak": peak["through_trim_peak"],
                "closed_live": peak["phase_live_peak"]["closed"][0],
                "peak_phases": peak["phase_live_peak"],
            }
        dense, pages = observations
        pair["ordered_identical"] = dense == pages
        transitions = lambda observations: [
            state for state, _ in groupby(r[1:] for r in observations)
        ]
        pair["ordered_value_transitions_identical"] = transitions(dense) == transitions(
            pages
        )
        assert (dense == pages or case in ("0-ready", "imagefull")) and {
            r[1:] for r in dense
        } == {r[1:] for r in pages}, (case, "value mismatch")
        assert pair["dense"]["sha256"] == pair["pages"]["sha256"]
        results["cases"][case] = pair
    assert len(results["cases"]) == 28
    for case in ("zero", "one", "cluster", "half", "full"):
        pair = {}
        for variant in ("dense", "pages"):
            ev = [
                r
                for r in events(raw / "reads" / f"{case}-{variant}" / "heap.jsonl")
                if "read_ns" in r
            ]
            assert len(ev) > 0
            pair[variant] = {
                "samples": len(ev),
                "operations_per_sample": ev[0]["operations"],
                "median_sequential": median(
                    r["read_ns"][0] / r["operations"] for r in ev
                ),
                "median_permuted": median(
                    r["read_ns"][1] / r["operations"] for r in ev
                ),
                "checksums": [r["checksum"] for r in ev],
            }
        assert pair["dense"]["checksums"] == pair["pages"]["checksums"]
        results["reads_ns"][case] = pair
    for case in ("zero", "one", "half", "full"):
        pair = {}
        for variant in ("dense", "pages"):
            runs = []
            for i in range(3):
                values = events(
                    raw / "actions" / f"{case}-{i}-{variant}" / "actions.jsonl"
                )
                assert len(values) == 22
                runs.append(
                    {
                        k: metric([r[k] for r in values[2:]])
                        for k in ("reveal", "select", "edit", "undo")
                    }
                )
            pair[variant] = runs
        results["actions_ms"][case] = pair
        for k in ("reveal", "select", "edit", "undo"):
            for m in ("p50", "p95"):
                exceeded = []
                for i, (l, r) in enumerate(zip(pair["dense"], pair["pages"])):
                    if r[k][m] - l[k][m] > max(15, l[k][m] * 0.1):
                        exceeded.append(i + 1)
                if exceeded:
                    results["action_flags"].append(
                        {"case": case, "action": k, "metric": m, "pairs": exceeded}
                    )
    (dest / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    with ZipFile(dest / "raw.zip", "w", compression=ZIP_DEFLATED, compresslevel=9) as z:
        for variant in ("dense", "pages"):
            for n in ("build.json", "build.log", "cargo.jsonl"):
                z.write(build / variant / n, "build/" + variant + "/" + n)
        z.write(build / "manifest.json", "build/manifest.json")
        for path in sorted(locked.iterdir()):
            z.write(path, "locked/" + path.name)
        for path in sorted(raw.rglob("*")):
            if path.is_file():
                z.write(path, "raw/" + str(path.relative_to(raw)))
    with ZipFile(dest / "raw.zip") as archive:
        assert archive.testzip() is None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("build", "raw", "locked", "dest"):
        p.add_argument(name, type=Path)
    a = p.parse_args()
    summarize(a.build, a.raw, a.locked, a.dest)

"""Compare all ordered snapshots from two actual executable subjects. Exit nonzero on any mismatch."""

import argparse
import gzip
import json
from pathlib import Path

from run import CASES

FIELD_NAMES = (
    "wrapped text/glyphs/styles",
    "vertical geometry/wraps",
    "source maps",
    "decorations/media/marks",
    "tables",
    "RTL layout/maps",
)


def load(path):
    op = gzip.open if path.suffix == ".gz" else open
    with op(path, "rt") as f:
        return json.load(f)


def compare(base, cand, require_exact):
    def index(r):
        ret = {(t["case"], t["mode"]): t for t in r["trials"]}
        assert len(ret) == len(r["trials"]) and set(ret) == {
            (s, m) for s in CASES for m in ["peak", "census"]
        }
        return ret

    a = index(base)
    b = index(cand)
    mismatches = []
    report = []
    for case in CASES:
        x, y = a[case, "census"], b[case, "census"]
        for r in (x, y, a[case, "peak"], b[case, "peak"]):
            assert r["passed"] and (r["sha256"], r["bytes"], r["rows"]) == (
                x["sha256"],
                x["bytes"],
                x["rows"],
            )
        for k in ("first", "max_images"):
            if x[k] != y[k]:
                mismatches.append([case, k, x[k], y[k]])
        xs = x["sequence"]
        ys = y["sequence"]
        if len(xs) != len(ys):
            mismatches.append([case, "pass count", len(xs), len(ys)])
        for i, (l, r) in enumerate(zip(xs, ys)):
            for k in ("after", "publication", "placeholder", "source", "images"):
                if l[k] != r[k]:
                    mismatches.append([case, i, k, l[k], r[k]])
            for f, name in enumerate(FIELD_NAMES):
                if l["fields"][f] != r["fields"][f]:
                    mismatches.append([case, i, name, l["fields"][f], r["fields"][f]])
        lp, rp = xs[x["first"]], ys[y["first"]]
        grow = lambda p: sum(sum(row) for row in p["growth"])
        if require_exact and (
            grow(rp) != 0 or (not rp["placeholder"] and rp["caps"] != [y["rows"]] * 10)
        ):
            mismatches.append([case, "exact capacity gate", rp["growth"], rp["caps"]])
        report.append(
            {
                "case": case,
                "rows": x["rows"],
                "passes": [len(xs), len(ys)],
                "first_growth": [grow(lp), grow(rp)],
                "first_caps": [lp["caps"], rp["caps"]],
                "peak_bytes": [
                    a[case, "peak"]["through_close_peak"],
                    b[case, "peak"]["through_close_peak"],
                ],
            }
        )
    return {
        "baseline": base["build"]["subject"],
        "candidate": cand["build"]["subject"],
        "rows": report,
        "mismatches": mismatches,
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("baseline", type=Path)
    p.add_argument("candidate", type=Path)
    p.add_argument("report", type=Path)
    p.add_argument("--require-exact", action="store_true")
    a = p.parse_args()
    r = compare(load(a.baseline), load(a.candidate), a.require_exact)
    a.report.write_text(json.dumps(r, indent=2) + "\n")
    print(f"{len(r['rows'])} cases, {len(r['mismatches'])} differences")
    raise SystemExit(bool(r["mismatches"]))

"""Add read, directory enumeration, lease and transaction checks after default verification."""
import csv
from collections import Counter
import hashlib
import json
from pathlib import Path, PureWindowsPath as Win
import re
import sys


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def audit(rows, actor, note, draft, report):
    parent = note.parent
    journal = parent / (".nxmd-save-" + hashlib.sha256(note.name.lower().encode()).hexdigest())
    transaction = {journal, journal/"target.json", journal/"editor", journal/"displaced"}
    temporary = set()
    counts = report["counts"] = Counter()
    unexpected = report["unexpected"] = Counter()
    for row in rows:
        if int(row['PID']) != actor:
            continue
        op, detail = row["Operation"], row["Detail"]
        paths = [Win(row["Path"])]
        success = row["Result"] == "SUCCESS"
        if success and op.startswith(("SetRename", "SetLink")):
            paths.append(Win(detail.partition("FileName: ")[2]))
        if op == "ReadFile" and success and paths[0] == draft:
            counts["published draft read"] += 1
        if op == "WriteFile" and success and paths[0].parent.parent == draft.parent.parent:
            if paths[0].parent != draft.parent and paths[0].parent.name.startswith("doc-"):
                counts["new recovery slot payload"] += 1
        for path in paths:
            if not path.is_relative_to(parent):
                continue
            if path == parent:
                # Opening an ancestor handle for identity verification is
                # expected. Neither listing the directory nor watching it is.
                if op in ("QueryDirectory", "NotifyChangeDirectory") or "Notify" in op:
                    unexpected["parent enumeration or subscription"] += 1
                elif success and (op.startswith(("Set", "Write")) or
                                  (op == "CreateFile" and "Disposition: Open," not in detail)):
                    unexpected["mutation of parent"] += 1
                else:
                    counts["ancestor metadata/handle"] += 1
            elif path == note:
                counts["target events"] += 1
                if success and op == "ReadFile":
                    counts["note read"] += 1
            elif path in transaction:
                counts["journal events"] += 1
                if success and op == "WriteFile" and path == journal/"target.json":
                    counts["commit manifest payload"] += 1
            elif path.parent == parent and re.fullmatch(r"\.tmp[A-Za-z0-9]{6}", path.name):
                temporary.add(path)
                if success and op == "WriteFile":
                    counts["staged Markdown payload"] += 1
            else:
                unexpected["sibling access or unknown adjacent operation"] += 1
    counts["temporary names"] = len(temporary)
    check(not unexpected, "standalone scope violation")
    check(len(temporary) == 1, "unexpected adjacent stage count")
    for label in ("note read", "published draft read", "new recovery slot payload",
                  "commit manifest payload", "staged Markdown payload"):
        check(counts[label], "missing " + label)


def run(result, raw):
    report = {"complete": False}
    try:
        record = json.loads((raw/"coverage.json").read_bytes())
        crash = record["crash"]
        check(crash["complete"] is True and crash["reviewed"] == "controlledd"
              and crash["unpublished"] == "controlleddz" and crash["duplicateExit"] == 0
              and [x["held"] for x in crash["leases"]] == [True, False, True, False],
              "incomplete crash or recovery sequence")
        report.update(pid=record["targetPid"], siblings=record["siblings"])
        with (raw/"fixture.csv").open(newline="", encoding="utf-8-sig") as src:
            audit(csv.DictReader(src), record["targetPid"], Win(record["note"]), Win(crash["path"]), report)
        # Revisit the synthetic directory only after capture has been closed.
        note = Path(record["note"])
        count = record["siblings"]
        check(count == 10000 and len(list(note.parent.iterdir())) == count + 1 and
              note.read_bytes() == b"controlledx", "final directory or file mismatch")
        for i in range(count):
            check((note.parent / f"sibling-{i}.md").read_bytes() == f"private-{i}".encode(),
                  "sibling bytes differ")
        report["complete"] = True
    except Exception as exc:
        report["error"] = str(exc) if isinstance(exc, ValueError) else type(exc).__name__
        raise
    finally:
        (result/"standalone.json").write_text(json.dumps(report, indent=2))


def test():
    note = Win(r"C:\fixtures\Trace note.MD")
    draft = Win(r"C:\profile\recovery-v1\doc-123456\draft.json")
    journal = note.parent / (".nxmd-save-" + hashlib.sha256(b"trace note.md").hexdigest())

    def row(path, op="WriteFile", detail=""):
        return dict(PID=8, Operation=op, Result="SUCCESS", Path=str(path), Detail=detail)

    good = [row(note, "ReadFile"), row(draft, "ReadFile"), row(journal/"target.json"),
            row(note.parent/".tmp123aBC"), row(draft.parent.parent/"doc-654321"/".tmp123aBc")]
    audit(good, 8, note, draft, {})
    bad = [good[:i]+good[i+1:] for i in range(len(good))]
    bad.extend(good+[r] for r in (
        row(note.parent, "QueryDirectory"), row(note.parent, "NotifyChangeDirectory"),
        row(note.parent/"sibling-2.md", "ReadFile"), row(note.parent/"sibling-2.md"),
        row(note, "SetRenameInformationFile", f"FileName: {note.parent/'sibling-2.md'}"),
        row(note.parent/".tmpZXCVBN"), row(journal/"other")))
    for rows in bad:
        try:
            audit(rows, 8, note, draft, {})
        except ValueError:
            continue
        raise AssertionError("incomplete or overbroad footprint admitted")
    print(f"standalone scope accepted positive fixture and rejected {len(bad)} negatives")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        test()
    else:
        run(Path(sys.argv[1]), Path(sys.argv[2]))

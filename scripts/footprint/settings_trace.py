"""Supplement the unmodified destination policy for the disposable Settings trace.

This is a publication-chain witness only. Always run destinations.py too.
"""
import csv
import hashlib
import json
import sys
from pathlib import Path, PureWindowsPath as Win

from destinations import endpoints


def observe(rows, data, vault, pid):
    note = vault / "Trace.md"
    journal = vault / (".nxmd-save-" + hashlib.sha256(b"trace.md").hexdigest())
    editor = journal / "editor"
    displaced = journal / "displaced"
    prefs = data / "settings.json"
    export = vault / "explicit.json"
    incoming = vault / "incoming.json"
    written, flushed = set(), set()
    seen, bad, records = [], [], []
    reads = 0
    count = 0
    for count, row in enumerate(rows, 1):
        if row["PID"] != str(pid) or row["Result"] != "SUCCESS":
            continue
        op = row["Operation"]
        path = Win(row["Path"])
        if op == "ReadFile" and path == incoming:
            reads += 1
            records.append(row)
        elif op == "WriteFile":
            written.add(path)
            if path in (incoming, note, editor, displaced, export, prefs):
                bad.append(row)
        elif op == "FlushBuffersFile" and path in written:
            flushed.add(path)
        elif op.startswith(("SetRename", "SetLink", "SetHardLink")):
            _, target = endpoints(row)
            dest = Win(target)
            ready = path in flushed
            if op.startswith("SetRename"):
                flushed.discard(path)
                written.discard(path)
            if not target or not dest.is_absolute() or ".." in dest.parts:
                bad.append(row)
            if {path, dest}.isdisjoint((editor, displaced, note, incoming, prefs, export)):
                continue
            records.append(row)
            if not op.startswith("SetRename"):
                bad.append(row)
            elif (path, dest) == (note, displaced):
                seen.append("backup")
            elif (path, dest) == (editor, note):
                seen.append("publish note")
            elif dest in (editor, prefs, export) and ready and path.name.startswith(".tmp") and (
                path.parent == (data if dest == prefs else vault)
            ):
                seen.append({editor: "stage note", prefs: "settings", export: "export"}[dest])
            else:
                bad.append(row)
    expected = ["stage note", "backup", "publish note", "settings", "export", "settings"]
    return dict(events=count, pid=str(pid), publications=seen, input_reads=reads,
                events_of_interest=records, unexpected=bad,
                complete=not bad and reads > 0 and seen == expected)


if __name__ == "__main__":
    raw, out, data, vault, pid = sys.argv[1:]
    with (Path(raw) / "fixture.csv").open(encoding="utf-8-sig", newline="") as stream:
        report = observe(csv.DictReader(stream), Win(data), Win(vault), pid)
    with (Path(raw) / "fixture.pml").open("rb") as stream:
        stream.seek(0x234)
        report["raw"] = int.from_bytes(stream.read(4), "little")
    report["complete"] &= report["raw"] == report["events"]
    (Path(out) / "settings-destinations.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    if not report["complete"]:
        sys.exit("Incomplete note journal, settings, export or import evidence")

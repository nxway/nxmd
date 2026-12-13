"""Audit successful write-related operations for the disposable shipping fixture only."""
import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path, PureWindowsPath


def classify(row, path, data, vault):
    if row["Result"] != "SUCCESS":
        return "unsuccessful"
    op = row["Operation"]
    if op.startswith("Reg"):
        if op == "RegSetInfoKey" and "KeySetHandleTagsInformation" in row["Detail"]:
            return "registry handle tag"
        if op == "RegSetValue" and (
            re.match(r"^HKLM\\SYSTEM\\CurrentControlSet\\Services\\bam\\State\\UserSettings\\", path, re.I)
            or re.match(r"^HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications\\Data\\", path, re.I)
        ):
            return "Windows registry activity"
        return "unclassified"
    dest = PureWindowsPath(path)
    if ".." in dest.parts:
        return "unclassified"
    if dest.is_relative_to(data):
        return "portable data"
    if dest.is_relative_to(vault):
        return "fixture vault"
    if op == "WriteFile" and re.fullmatch(r"[a-z]:\\\$(LogFile|Mft)", path, re.I):
        return "NTFS metadata"
    return "unclassified"


def endpoints(row):
    yield row["Path"]
    if row["Result"] == "SUCCESS" and row["Operation"].startswith(("SetRename", "SetLink", "SetHardLink")):
        # A missing or ambiguous target must become an unclassified endpoint.
        parts = row["Detail"].split("FileName: ")
        yield parts[1] if len(parts) == 2 else ""


def assess(source, data, vault):
    classes = Counter()
    payloads = Counter()
    unexplained = []
    with source.open(encoding="utf-8-sig", newline="") as stream:
        for row in csv.DictReader(stream):
            for path in endpoints(row):
                category = classify(row, path, data, vault)
                classes[category] += 1
                if row["Operation"] == "WriteFile" and row["Result"] == "SUCCESS":
                    payloads[category] += 1
                if category == "unclassified":
                    unexplained.append(dict(operation=row["Operation"], path=path))
    return dict(boundaries=classes, payload_writes=payloads, unclassified=unexplained)


if __name__ == "__main__":
    result = Path(sys.argv[1])
    summary = assess(result / "monitor-writes.csv", *(PureWindowsPath(p) for p in sys.argv[2:4]))
    (result / "destinations.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    if summary["unclassified"] or not all(summary["payload_writes"][k] for k in ("portable data", "fixture vault")):
        sys.exit("Portable trace has unattributed writes or lacks positive portable/vault payload writes")

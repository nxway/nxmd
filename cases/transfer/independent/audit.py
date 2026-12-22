"""Recount the indexed S5 fixture using the original policy and both namespace endpoints."""
import csv
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path, PureWindowsPath as Win

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "scripts" / "footprint"))
from destinations import classify

NAMES = {"ProxyBypass", "IntranetName", "UNCAsIntranet", "AutoDetect"}
PHASES = """launched custom saved-first open-export pending-export cancel-export open-import
pending-import cancel-import invalid protected occupied requested-export exported
requested-import imported-preview saved-final settled""".split()
TRANSFER = ("SetRename", "SetLink", "SetHardLink")
BASE = re.compile(r"^(WriteFile|Set.*File|Set.*Volume|Reg(Set|Create|Delete|Rename|Load|UnLoad|Restore|Replace|Save)|FlushBuffersFile)", re.I)
CREATE = re.compile(r"Disposition: (Create|OpenIf|Overwrite|Supersede)", re.I)
ZONE_PATH = re.compile(r'\\Internet Settings\\ZoneMap(?:\\|$)', re.I)
KEYS = ["PID", "Operation", "Path", "Result", "Detail"]


def require(good, label):
    if not good:
        raise ValueError(label)


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def unique(pairs):
    require(len(pairs) == len(dict(pairs)), "duplicate JSON member")
    return dict(pairs)


def load(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def lines(path):
    return [json.loads(row, object_pairs_hook=unique) for row in path.read_bytes().splitlines()]


def read_csv(path):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        yield from csv.DictReader(stream)


def command(row):
    op, detail = row["Operation"], row["Detail"]
    return bool(BASE.match(op) or (op == "CreateFile" and CREATE.search(detail)))


def projected(row):
    return {key: row[key] for key in KEYS}


def extended(rows, actor, report):
    # All-process data stays in the sealed directory. Retain only successful
    # mutation counts (no actor or paths) for ZoneMap outside the tested PID.
    total = targets = 0
    unrelated = Counter()
    for total, row in enumerate(rows, 1):
        op = row["Operation"]
        if row["PID"] != str(actor):
            if (op.startswith(("RegSetValue", "RegDelete", "RegRename", "RegCreate"))
                    and row["Result"] == "SUCCESS" and ZONE_PATH.search(row["Path"])
                    and "REG_OPENED_EXISTING_KEY" not in row["Detail"]):
                unrelated[op] += 1
            continue
        targets += 1
        if (command(row) or op.startswith(("Set", "TCP ", "UDP ", "RegSetSecurity"))
                or (op == "ReadFile" and Win(row["Path"]).name.lower() in (
                    "invalid.json", "incoming.json", "cancelled.json", "injected.json"))):
            yield dict(index=total, **projected(row))
    report.update(csvRows=total, actorRows=targets, otherZoneMutations=dict(unrelated))


def check_zone(samples):
    stages = ["before-observer", "before-launch", *PHASES, "exited", "idle", "finished"]
    require(stages == [e["stage"] for e in samples], "zone checkpoint gap")
    times = [e["utc"] for e in samples]
    require(times == sorted(set(times)), "zone checkpoint clocks")
    ref = samples[1]["state"]
    require(isinstance(ref["present"], bool) and set(ref["values"]) == NAMES
            and ref["modified"].isdigit() and ref["present"] == (ref["modified"] != "0"), "ZoneMap key")
    for value in ref["values"].values():
        require(value is None or (ref["present"] and isinstance(value["kind"], int)
                and isinstance(value["length"], int) and re.fullmatch("[0-9A-F]{64}", value["sha256"])),
                "ZoneMap representation")
    require(all(row["state"] == ref for row in samples), "ZoneMap key, timestamp, type or value changed")
    return len(samples)


def span(detail):
    match = re.search(r'Offset: ([\d,]+), Length: ([\d,]+)', detail)
    require(match, "unknown import extent")
    off, size = (int(s.replace(",", "")) for s in match.groups())
    return off, off + size


def assess(rows, actor, data, vault, sizes):
    journal = vault / (".nxmd-save-" + hashlib.sha256(b"trace.md").hexdigest())
    editor, displaced = journal / "editor", journal / "displaced"
    note, settings = vault / "Trace.md", data / "settings.json"
    exported, incoming = vault / "explicit.json", vault / "incoming.json"
    invalid, occupied = vault / "invalid.json", vault / "occupied.json"
    forbidden = {data / "profile/injected.json", vault / "cancelled.json"}
    fixed = forbidden | {settings, exported, incoming, invalid, occupied}
    protected = fixed | {note, editor, displaced}
    ranges = {incoming: [], invalid: []}
    boundary, payloads, extra, problems = Counter(), Counter(), Counter(), []
    written, flushed, publication = set(), set(), []
    previous = 0
    for row in rows:
        index = int(row["index"])
        require(row["PID"] == str(actor) and index > previous, "PID or index mismatch")
        previous = index
        name, op, detail = row["Path"], row["Operation"], row["Detail"]
        path = Win(name)
        if row["Result"] != "SUCCESS":
            continue
        if op == "ReadFile":
            if path in ranges:
                ranges[path].append(span(detail))
                if (path == invalid and publication != ["stage", "backup", "note", "create"]) or (
                        path == incoming and publication != ["stage", "backup", "note", "create", "export"]):
                    problems.append([index, "unexpected import read order"])
            elif path in forbidden:
                problems.append([index, "read cancelled/protected path"])
            continue
        if not command(row):
            extra[op] += 1
        if op.startswith(("TCP ", "UDP ")) or (op.startswith("Reg") and ZONE_PATH.search(name)):
            problems.append([index, "network or ZoneMap activity"])
        paths = [name]
        if op.startswith(TRANSFER):
            parts = detail.split("FileName: ")
            paths.append(parts[1] if len(parts) == 2 else "")
        for endpoint in paths:
            label = classify(row, endpoint, data, vault)
            boundary[label] += 1
            if label == "unclassified" or Win(endpoint) in forbidden:
                problems.append([index, "destination"])
            if op == "WriteFile":
                payloads[label] += 1
        if op == "WriteFile":
            if path in protected:
                problems.append([index, "direct write"])
            # The NTFS cache manager issues a paging write as part of the
            # flush. Classify that endpoint but require a real application
            # write and a later flush for every staged publication.
            if "Paging I/O" not in detail:
                written.add(path)
                flushed.discard(path)
        elif op == "FlushBuffersFile" and path in written:
            flushed.add(path)
        elif op.startswith("SetDisposition") and path in fixed:
            problems.append([index, "disposition on protected file"])
        elif op.startswith(TRANSFER):
            dest = Win(paths[1])
            ready = path in flushed
            if op.startswith("SetRename"):
                flushed.discard(path)
                written.discard(path)
            if not {path, dest} & protected:
                continue
            if not op.startswith("SetRename"):
                problems.append([index, "link into transfer"])
            elif (path, dest) == (note, displaced):
                publication.append("backup")
            elif (path, dest) == (editor, note):
                publication.append("note")
            elif (dest in (editor, settings, exported) and ready and path.name.startswith(".tmp")
                  and path.parent == (data if dest == settings else vault)):
                operation = {editor: "stage", exported: "export",
                             settings: "replace" if "create" in publication else "create"}[dest]
                if not detail.startswith("ReplaceIfExists: " + ("True," if operation == "replace" else "False,")):
                    problems.append([index, "unexpected replacement flag"])
                publication.append(operation)
            else:
                problems.append([index, "unexpected transfer"])
    if publication != ["stage", "backup", "note", "create", "export", "replace"]:
        problems.append([0, "missing or reordered publications"])
    if not (payloads["portable data"] and payloads["fixture vault"]):
        problems.append([0, "absent positive payload"])
    imports = {}
    for path, spans in ranges.items():
        end = 0
        for start, stop in sorted(spans):
            if start > end:
                break
            end = max(end, stop)
        imports[path.name] = {"contiguous": end, "expected": sizes[path.name], "reads": len(spans)}
        if not spans or end < sizes[path.name]:
            problems.append([0, "incomplete input reads"])
    return dict(boundaries=dict(boundary), payloads=dict(payloads), supplemental=dict(extra),
                publications=publication, imports=imports, problems=problems)


def files(result):
    initial, imported = (load(result / name) for name in ("initial.json", "imported.json"))
    template = load(HERE / "graphite.json")
    expected = load(HERE / "graphite.json")
    expected["colors"].update(canvas="#243728", selection_rgba="#9370EC6A")
    require(len(template["colors"]) == 61 and load(result / "export.json") == template, "draft export")
    require(load(result / "incoming.json") == expected and load(result / "occupied.json") == {"occupied": "must survive"}
            and digest(result / "invalid.json") == "6b77cb9c210727552dbd291694762caf79b5051aba0052eb9604c91536c7527c",
            "transfer fixture")
    require(initial["version"] == 2 and initial["theme"] == "custom" and initial["base"] == "graphite"
            and initial["custom"] == template["colors"] and set(initial) == {
                "version", "theme", "base", "custom", "editor", "attachments"}, "initial preferences")
    require(imported == {**initial, "custom": expected["colors"]}, "only two colors may change")
    return {name: (result / name).stat().st_size for name in ["invalid.json", "incoming.json"]}


def verify(result, report):
    product = load(result / "product-coverage.json")
    control = load(result / "qualification-coverage.json")
    info, stamp = load(result / "identity.json"), load(result / "subject.json")
    actor = info["targetPid"]
    require(stamp["sha256"].lower() == info["sha256"].lower() and info["image"] == info["executable"]
            and bytes.fromhex(info["originalHex"]) == b"controlled" and bytes.fromhex(info["finalHex"]) == b"controlledx"
            and not info.get("error") and not info["monitorError"], "fixture identity or bytes")
    for record in [control, product]:
        require(record["complete"] is True and record["csvRows"] == record["pmlRows"] > 0
                and record["unindexedActorHeaders"] == 0
                and record["ready"] < record["starts"][0] < record["exits"][0] < record["terminal"],
                "closed recording failed")
    require(control["exits"][0] < control["drain"] < control["terminal"] and product["pid"] == actor
            and product["etwSets"] == product["indexedSets"], "drain or ETW")
    require(report["csvRows"] == product["csvRows"] and report["actorRows"] == product["actorRows"]
            and report["pmlSHA256"] == product["pmlSHA256"], "partial PID extraction")
    require(not load(result / "destinations.json")["unclassified"], "baseline destinations")
    data, vault = Win(info["data"]), Win(info["vault"])
    session = load(result / "session.json")
    require(session["tabs"] == ["Trace.md"] and session["active"] == 0 and Win(session["vault"]) == vault
            and not (set(session) & {"version", "settings", "theme", "editor", "attachments"}),
            "legacy session upgraded or contaminated")
    rows = list(read_csv(result / "actions.csv"))
    require([projected(row) for row in rows if command(row)] == list(read_csv(result / "monitor-writes.csv")),
            "original filter disagreement")
    report.update(assess(rows, actor, data, vault, files(result)))
    samples = lines(result / "zone.jsonl")
    report["zoneSamples"] = check_zone(samples)
    require(samples[1]["utc"] < info["processStart"] < samples[2]["utc"] < samples[-4]["utc"]
            < info["exitUtc"] <= samples[-3]["utc"], "samples do not bracket native process")
    frames = lines(result / "frames.jsonl")
    require([r["stage"] for r in frames] == PHASES and len({r["hwnd"] for r in frames}) == 1, "frame set")
    for row in frames:
        require(row["pid"] == actor and row["dpi"] == 96 and row["singleForegroundWorkspace"]
                and digest(result / (row["stage"] + ".png")) == row["sha256"].lower(), "frame binding")
    require(frames[0]["canvas"] == frames[2]["canvas"] == "171717" and
            frames[-1]["canvas"] == frames[-2]["canvas"] == "243728", "saved live canvas")
    require(not report["otherZoneMutations"] and not report["problems"], "extended destinations or publication")


def main(result, raw=None):
    if raw is not None:
        count = {}
        info = load(result / "identity.json")
        with (result / "actions.csv").open("w", newline="", encoding="utf-8") as file:
            writer = csv.DictWriter(file, ["index", *KEYS])
            writer.writeheader()
            writer.writerows(extended(read_csv(raw / "fixture.csv"), info.get("targetPid"), count))
        count["pmlSHA256"] = digest(raw / "fixture.pml")
        (result / "projection.json").write_text(json.dumps(count, indent=2), encoding="utf-8")
    report = load(result / "projection.json")
    report["complete"] = False
    try:
        verify(result, report)
        report["complete"] = True
    except Exception as exc:
        report["reason"] = str(exc) if isinstance(exc, ValueError) else type(exc).__name__
        raise
    finally:
        if raw is not None:
            (result / "audit.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
        print(json.dumps(report, indent=2))
    if raw is None:
        require(report == load(result / "audit.json"), "offline replay disagrees")


if __name__ == "__main__":
    main(*(Path(arg) for arg in sys.argv[1:]))

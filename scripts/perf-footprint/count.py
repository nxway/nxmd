"""Summarize the original CSV and contrast matching process names, PIDs and write destinations."""
import collections
import csv
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
identity = json.loads((root / "identity.json").read_text(encoding="utf-8-sig"))
target = str(identity["targetPid"])
counts = collections.Counter()
operations = collections.Counter()
subjects = collections.Counter()
target_ops = collections.Counter()
paths = collections.Counter()
with (root / "fixture.csv").open("r", encoding="utf-8-sig", newline="") as stream:
    reader = csv.DictReader(stream)
    columns = reader.fieldnames
    for row in reader:
        pid = row.get("PID","")
        name = row.get("Process Name","")
        op = row.get("Operation","")
        counts["all"] += 1
        operations[op] += 1
        if name.casefold()=="nxmd.exe":
            subjects[pid] += 1
        if pid==target:
            counts["target"] += 1
            target_ops[op] += 1
            path=row.get("Path","").casefold()
            if op=="WriteFile" and row.get("Result")=="SUCCESS":
                dest = next((k for k in ("data","vault") if path.startswith(identity[k].casefold()+"\\")), "other")
                paths[dest] += 1
out = dict(columns=columns,counts=counts,all_operations=operations,nxmd_pids=subjects,target_operations=target_ops,successful_writefile_destinations=paths)
(root / "counts.json").write_text(json.dumps(out,indent=2))
print(json.dumps(out))

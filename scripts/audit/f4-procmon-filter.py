"""Preserve original PID-attributed rows from one exclusive hosted native audit."""
import argparse
import csv
import gzip
from pathlib import Path
import io
import json

opts=argparse.ArgumentParser(description=__doc__)
opts.add_argument("source",type=Path)
opts.add_argument("out",type=Path)
args=opts.parse_args()
with args.source.open("rb") as stream:
    first=stream.read(3)
enc="utf-16" if first.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig"
with args.source.open(encoding=enc,newline="") as src,gzip.open(args.out,"wt",encoding="utf-8",newline="") as dst:
    rows=csv.DictReader(src)
    if not {"Process Name","PID","Operation","Path","Result","Detail"}.issubset(rows.fieldnames or []):
        raise SystemExit("Unrecognized Process Monitor CSV")
    writer=csv.DictWriter(dst,fieldnames=rows.fieldnames)
    writer.writeheader()
    pids={}
    for row in rows:
        if row["Process Name"].casefold()!="nxmd.exe":continue
        writer.writerow(row)
        counts=pids.setdefault(row["PID"],{"events":0,"start":[],"end":0})
        counts["events"]+=1
        if row["Operation"]=="Process Start":counts["start"].append([row["Time of Day"],row["Path"],row["Detail"]])
        if row["Operation"]=="Process Exit":counts["end"]+=1
    print(json.dumps(pids,indent=2))
    if not pids:raise SystemExit("No nxmd process rows")

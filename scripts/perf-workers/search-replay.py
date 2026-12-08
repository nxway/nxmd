"""Replay the original search assertion in isolated processes, retaining every exit."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

p=argparse.ArgumentParser(description=__doc__)
p.add_argument("baseline",type=Path)
p.add_argument("experiment",type=Path)
p.add_argument("out",type=Path)
a=p.parse_args()
a.out.mkdir(parents=True,exist_ok=False)
targets={"accepted":a.baseline,"experiment-base":a.experiment}
env={k:v for k,v in os.environ.items() if not k.startswith("NXMD_WORKER_")}
env["NXMD_WORKER_MODE"]="base"
records=[]
label="ui::vault_search::tests::vault_search_rejects_stale_disk_and_superseded_publications"
for pair in range(5):
    for name in (list(targets) if pair%2==0 else list(reversed(targets))):
        binary=targets[name].resolve()
        target=a.out/f"{pair}-{name}.log"
        cmd=[str(binary),label,"--exact","--test-threads=1","--nocapture"]
        t=time.monotonic()
        with target.open("x") as f:
            run=subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=60)
        log=target.read_text()
        assert "running 1 test" in log
        record=dict(name=name,pair=pair,exit=run.returncode,seconds=time.monotonic()-t,
                    sha256=hashlib.file_digest(binary.open("rb"),"sha256").hexdigest(),
                    filename=target.name,selector=label)
        print(record,flush=True)
        records.append(record)
        (a.out/"receipts.json").write_text(json.dumps(records,indent=2)+"\n")

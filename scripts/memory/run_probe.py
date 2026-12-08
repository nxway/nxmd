"""Run prebuilt isolated GPUI profile cases as separate processes, with external safety guards."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import time
from fixture import generate

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('binary',type=Path);p.add_argument('output',type=Path)
p.add_argument('cases',nargs='+',help='KiB-style, optionally followed by +edit')
a=p.parse_args()
a.output.mkdir(exist_ok=True,parents=True)
for case in a.cases:
    size,style=case.split('-',1)
    style,_,edit=style.partition('+')
    dest=a.output/case
    dest.mkdir()
    note=dest/'fixture.md';note.write_bytes(generate(int(size),style))
    env={**os.environ,'NXMD_PROFILE_NOTE':str(note.resolve()),'NXMD_HEAP_TRACE':str((dest/'heap.jsonl').resolve()),
         'NXMD_PROC_TRACE':str((dest/'smaps.txt').resolve())}
    if edit:env['NXMD_HEAP_EDIT']='1'
    start=time.monotonic();reason=None
    with (dest/'process.log').open('w') as log,(dest/'rss.csv').open('w') as csv:
        proc=subprocess.Popen([str(a.binary.resolve()),'memory_owner_probe','--nocapture'],stdout=log,stderr=subprocess.STDOUT,env=env)
        print('elapsed_s,rss_kib',file=csv)
        while proc.poll() is None:
            try: status=Path(f'/proc/{proc.pid}/status').read_text()
            except FileNotFoundError: break
            rss=next((int(x.split()[1]) for x in status.splitlines() if x.startswith('VmRSS:')),0)
            elapsed=time.monotonic()-start
            print(f'{elapsed:.3f},{rss}',file=csv)
            if rss>2300000 or elapsed>180:
                reason='RSS or time guard';proc.terminate();break
            time.sleep(.025)
        code=proc.wait()
    verified="test result: ok. 1 passed;" in (dest/'process.log').read_text(errors='replace')
    if not verified and code==0:
        code=2
        reason="test filter executed no successful probe"
    import hashlib
    (dest/'receipt.json').write_text(json.dumps(dict(case=case,exit=code,stop_reason=reason,
        elapsed=time.monotonic()-start,sha256=hashlib.sha256(note.read_bytes()).hexdigest(),
        source_bytes=note.stat().st_size),indent=2))
    note.unlink()
    print(case,code,reason,flush=True)

"""Measure optimized widget reads in the real published row channel with a fixed permutation."""
import argparse
import hashlib
import json
import os
import runpy
import subprocess
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__);p.add_argument('work',type=Path);p.add_argument('out',type=Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
for case in ('zero','one','cluster','half','full'):
    present={'zero':lambda _: False,'one':lambda i:i%100==50,'cluster':lambda i:2048<=i<2089,'half':lambda i:i%2==1,'full':lambda _:True}[case]
    data='\n'.join('![[note]]' if present(i) else 'plain row' for i in range(4096));note=a.out/(case+'.md');note.write_text(data)
    for i,variant in enumerate(('base','build','lazy')):
        dst=a.out/f'{case}-{variant}';dst.mkdir()
        env={**os.environ,'PERF03_READS':'1','NXMD_PROFILE_NOTE':str(note),'NXMD_PROC_TRACE':str(dst/'smaps.txt'),'NXMD_HEAP_TRACE':str(dst/'heap.jsonl'),'NXMD_PUBLICATION_CENSUS':'1','NXMD_HEAP_EDIT':'1'}
        with (dst/'process.log').open('w') as log:
            r=subprocess.run([a.work/variant/'optprobe','memory_owner_probe','--nocapture','--test-threads=1'], stdout=log,stderr=subprocess.STDOUT,env=env,timeout=420)
        assert r.returncode==0,(case,i,dst)
        reads=[x for x in map(json.loads,(dst/'heap.jsonl').read_text().splitlines()) if 'read_ns' in x];assert len(reads)>0
        print(case,variant,len(reads),flush=True)

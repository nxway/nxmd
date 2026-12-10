"""Three counterbalanced fresh GPUI test processes per subject and fixture."""
import argparse
import os
import subprocess
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__);p.add_argument('work',type=Path);p.add_argument('out',type=Path);p.add_argument('--pairs',type=int,default=3);p.add_argument('--cases',nargs='*',default=['zero','one','half','full']);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
for case in a.cases:
    count=1024
    occupied={'zero':lambda _: False,'one':lambda i:i%100==50,'half':lambda i:i%2==1,'full':lambda _:True}[case]
    rows=['Alpha heading',*['![[note]]' if occupied(i) else 'plain row' for i in range(count-2)],'Zulu heading'];file=a.out/(case+'.md');file.write_text('\n'.join(rows))
    for i in range(a.pairs):
        for variant in (('base','build','lazy'),('build','lazy','base'),('lazy','base','build'))[i%3]:
            dst=a.out/f'{case}-{i}-{variant}';dst.mkdir()
            env={**os.environ,'PERF03_ACTION_FIXTURE':str(file.resolve()),'PERF03_ACTION_LOG':str((dst/'actions.jsonl').resolve())}
            with (dst/'process.log').open('w') as log:
                c=subprocess.run([a.work/variant/'optprobe','perf03_widget_interactions','--nocapture','--test-threads=1'], stdout=log,stderr=subprocess.STDOUT,env=env,timeout=420)
            assert c.returncode==0 and len((dst/'actions.jsonl').read_text().splitlines())==22,(case,i,variant,dst)
            print(case,i,variant,flush=True)

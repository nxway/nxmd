"""Compare dense and optional widget pages in real editor publications and lifecycle peaks."""
import argparse
import hashlib
import json
import os
import runpy
import subprocess
from pathlib import Path

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('oracle',type=Path);p.add_argument('dense',type=Path);p.add_argument('pages',type=Path);p.add_argument('out',type=Path)
p.add_argument('--cases',nargs='*');a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
assert hashlib.sha256((a.dense/'probe').read_bytes()).digest()!=hashlib.sha256((a.pages/'probe').read_bytes()).digest(),'probes must differ'
impl=runpy.run_path(str(a.oracle/'run.py'));fixture=impl['fixtures'](a.dense)
rows=4096

def make(kind):
    if kind=='props':
        return 'first\n\nstatus:: #ready\nauthor:: [[東京]]\n\n```rs\nlet n=1;\n```\n\n| x | y |\n| --- | --- |\n| 2 | 4 |'.encode()
    if kind=='largeone':
        source,_=fixture('4096-plain')
        source_rows=source.splitlines(keepends=True)
        for start in range(20,len(source_rows)-4,100):
            for i in range(start,start+4):
                raw=source_rows[i].rstrip(b'\r\n')
                if len(raw)<9: continue
                source_rows[i]=b'![['+b'n'*(len(raw)-5)+b']]'+source_rows[i][len(raw):]
                break
        result=b''.join(source_rows); assert len(result)==len(source)
        return result
    if kind=='imagefull':
        return ('![asset](asset.png)\n'+'\n'.join(['![[note]]']*(rows-1))).encode()
    if kind=='math':
        return b'PERF03-MATH\n\n$$\n=\n$$\n\ninline $=$ expression\n\n| Heading | Other |\n| -- | -- |\n| cell | ref |\n\n![[host note]]'
    pred={'zero':lambda i:False,'one':lambda i:i%100==50,'cluster':lambda i:2048<=i<2089,'half':lambda i:i%2==1,'full':lambda i:True}
    return '\n'.join('![[note]]' if pred[kind](i) else 'plain row' for i in range(rows)).encode()

def get_events(path):
    return [json.loads(x) for x in (path/'heap.jsonl').read_text().splitlines()]

cases=a.cases or ['zero','one','cluster','half','full','imagefull','math','0-ready','0-rich','0-empty','0-crlf','4096-plain','4096-formatted']
for i,case in enumerate(cases):
    data,sha=fixture(case) if '-' in case else (make(case),hashlib.sha256(make(case)).hexdigest())
    for mode in ['peak','census']:
        saved=[]
        for variant,build in ([('dense',a.dense),('pages',a.pages)] if i%2==0 else [('pages',a.pages),('dense',a.dense)]):
            path=a.out/f'{case}-{mode}-{variant}'
            if not (path/'receipt.json').exists():
                impl['child'](build,path,'0-ready' if case=='imagefull' else case,mode,data,sha)
            rec=json.loads((path/'receipt.json').read_text());assert rec['passed']
            if mode=='census':
                events=get_events(path)
                stats=[x for x in events if 'physical_rows' in x];assert len(stats)==len(rec['sequence'])
                for st,obs in zip(stats,rec['sequence']):
                    assert st['physical_rows']==obs['publication']
                    if not obs['placeholder']:
                        for k in (0,1,3,4,5,6,7,8,9):
                            assert obs['caps'][k]==obs['publication']
                            assert not any(v[k] for v in obs['growth'])
                main=stats[rec['first']];saved.append((rec,stats))
                print(case,mode,variant,main,flush=True)
                if case=='largeone':assert 1690<=main['positives'][0]<=1720
                if case=='props':assert any(s['positives'][3]>0 for s in stats)
                if case=='math':assert any(s['positives'][2]>0 and s['positives'][4]>0 for s in stats)
                if case=='imagefull':assert any(s['positives'][0:2]==[4095,1] for s in stats)
                if case=='0-ready':assert any(s['positives'][1]>0 for s in stats)
                if variant=='pages' and case in ('zero','4096-plain','4096-formatted'):
                    assert main['positives']==[0]*5 and main['pages']==main['backing_bytes']==0
                if case in ('one','cluster','half','full'):
                    assert main['positives'][0] in ({'one':[41],'cluster':[41],'half':[2048],'full':[4095,4096]}[case]),main
            else:print(case,mode,variant,rec['through_close_peak'],flush=True)
        if mode=='census':
            (r0,s0),(r1,s1)=saved
            key=lambda r:[(s['after'],s['publication'],s['placeholder'],s['source'],s['fields'],s['pushes']) for s in r['sequence']]
            # Positive image decoding may complete on different frames. Every actual
            # transition must nevertheless have a counterpart with identical full geometry.
            if case in ('0-ready','imagefull'):
                key=lambda r:{(s['publication'],s['placeholder'],s['source'],tuple(s['fields'])) for s in r['sequence']}
            assert key(r0)==key(r1),(case,'publication mismatch')
            if case not in ('0-ready','imagefull'):assert [s['positives'] for s in s0]==[s['positives'] for s in s1]
    print('verified',case,flush=True)

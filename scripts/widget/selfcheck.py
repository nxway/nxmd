"""Synthetic scorer controls; no application or native memory claims."""
from pathlib import Path
import tempfile
import json
import importlib.util
import sys
import hashlib

# Keep the widget scorer separate from its pinned paired-scoring module.
path=Path(__file__).with_name('score.py')
spec=importlib.util.spec_from_file_location('widget_scoring',path)
w=importlib.util.module_from_spec(spec);spec.loader.exec_module(w)

def dump(p,v): p.write_text(json.dumps(v))
def jl(p,rows): p.write_text(''.join(json.dumps(r)+'\n' for r in rows))
def read(p): return json.loads(p.read_bytes())

def verify():
    if len(sys.argv)>1:
        import zipfile
        with zipfile.ZipFile(sys.argv[1]) as z:
            initial=[s.rsplit('SHA256=',1)[-1].lower() for s in z.read('gesture-results.txt').decode('utf-8-sig').splitlines() if s]
            assert initial==hashes[:7], 'historical gesture expectations changed'
    with tempfile.TemporaryDirectory() as td:
        d=Path(td)
        pin=dict(commit='a'*40,exe='b'*64,zip='c'*64,artifact='1234')
        host=dict(lab='d'*40,machine='synthetic')
        dump(d/'status.json',dict(case='widget-decoded',status='complete',side='candidate',order=1,lane=1,**host,**pin))
        info=dict(fixture_sha=w.digest(w.FIXTURE),neutral_sha=w.digest('neutral widget control'),pid=1234,
                  exit_code=0,geometry=list(range(1,10)),png_hashes=['1'*64,'2'*64],commit=pin['commit'],exe=pin['exe'],machine=host['machine'])
        dump(d/'widget.json',info)
        (d/'gesture-results.txt').write_text(''.join('check SHA256='+h+'\n' for h in hashes))
        for filename in ['gesture-fixture.png','warm-open--1.png','warm-open-19.png']:(d/filename).write_bytes(b'x'*1234)
        checks=[dict(index=i,idle_s=s,user=15,gdi=46,handles=350,threads=8,private=42000000,drafts=0,windows=1,pid=1234,tick=t) for i,s,t in [(-1,5,5000),(9,5,15000),(19,5,25000),(19,30,50000),(19,120,140000)]]
        jl(d/'checkpoints.jsonl',checks)
        actions=[dict(index=i,ms=100.,op=op) for i in range(-2,20) for op in ('click-to-session','click-to-both-images','widget-source-copy')]
        jl(d/'actions.jsonl',actions)
        def run():return w.widget(d,'candidate',1,host,pin)
        assert not run()['retirement_investigations']
        def rejection(path,modify):
            old=path.read_bytes()
            modify()
            try:run()
            except (ValueError,KeyError):pass
            else:raise AssertionError(f'negative control incorrectly accepted: {path.name}')
            path.write_bytes(old)
        rejection(d/'actions.jsonl',lambda: jl(d/'actions.jsonl',actions[:-1]))
        rejection(d/'actions.jsonl',lambda: jl(d/'actions.jsonl',[dict(actions[0],ms=15001),*actions[1:]]))
        rejection(d/'widget.json',lambda:dump(d/'widget.json',dict(info,fixture_sha='0'*64)))
        rejection(d/'gesture-results.txt',lambda:(d/'gesture-results.txt').write_text('wrong source'))
        rejection(d/'checkpoints.jsonl',lambda:jl(d/'checkpoints.jsonl',[*checks[:-1],dict(checks[-1],drafts=1)]))
        rejection(d/'checkpoints.jsonl',lambda:jl(d/'checkpoints.jsonl',[*checks[:-1],dict(checks[-1],tick=70000)]))
        jl(d/'checkpoints.jsonl',[checks[0],checks[1],dict(checks[2],handles=359),*checks[3:]])
        assert [f['counter'] for f in run()['retirement_investigations']]==['handles']
    print('Synthetic complete receipt, six rejection controls, +8 handle investigation, and optional historical native source hashes verified.')

if __name__=='__main__':
    hashes=[w.digest(x) for x in [w.FIXTURE.replace('width=100','width=160'),w.FIXTURE,w.FIXTURE.replace('cols=120,100','cols=180,100'),w.FIXTURE,w.FIXTURE.replace('one\r\ntwo\r\nthree','two\r\nthree\r\none'),w.FIXTURE,w.FIXTURE+'!',w.FIXTURE]]
    verify()

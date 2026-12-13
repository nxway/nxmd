"""Measure the isolated metadata lab, not a shipping configuration."""
import os, platform, statistics, sys, time, gc, tracemalloc, tempfile, weakref, threading, copy, json
from pathlib import Path
from model import Tree, fixture, encode, digest, load
from publisher import Publisher

def sample(fn,n=30,prep=lambda:None):
    times=[]
    for i in range(n+2):
        prep()
        t=time.perf_counter_ns()
        value=fn()
        elapsed=(time.perf_counter_ns()-t)/1e6
        if i>=2: times.append(elapsed)
        del value
    return dict(n=n,median=statistics.median(times),max=max(times),
                p95=sorted(times)[int(n*.95+.999)-1] if n>=20 else None,ms=times)

def memory(fn):
    gc.collect()
    tracemalloc.start()
    value=fn()
    live,peak=tracemalloc.get_traced_memory()
    del value
    gc.collect()
    current,_=tracemalloc.get_traced_memory()
    tracemalloc.stop()
    return dict(live=live,peak=peak,after=current)

def materialize(x,order):
    ready=[]
    for i in order:
        w=x['workspaces'][i]
        tree=Tree()
        epoch=tree.begin([w],w['root'],w['identity'])
        tree.ready(epoch,catalogs[i],True)
        ready.append((tree,{l['path']:l for l in w['locations']}))
    return ready

def capture(x):
    # Existing immutable digests and serialized primitive fields. No text scan.
    return {**x,'tabs':x['tabs'][:],'recent':x['recent'][:],'window':x['window'].copy(),
            'workspaces':[{**w,'expanded':sorted(set(w['expanded'])),
                           'locations':[l.copy() for l in w['locations']]} for w in x['workspaces']]}

def host():
    cpu=next((s.split(':')[1].strip() for s in open('/proc/cpuinfo') if 'model name' in s),'unknown')
    return dict(cpu=cpu,platform=platform.platform(),python=platform.python_version(),threads=threading.active_count())

if __name__=='__main__':
    data=dict(host=host(),samples=[],hashes=[])
    with tempfile.TemporaryDirectory() as d:
        path=Path(d)/'session.json'
        for n in (10,100,1000):
            x=fixture(n)
            raw=encode(x)
            assert load(raw)==x
            catalogs=[set(w['expanded']) for w in x['workspaces']]
            full=range(len(catalogs))
            assert capture(x)==x
            path.write_bytes(raw)
            row=dict(locations=n,expanded=n*10,bytes=len(raw),vaults=len(catalogs),sha=digest(raw))
            for stage,fn in {
                'capture':lambda:capture(x),'encode':lambda:encode(x),
                'modelLoad':lambda:load(path.read_bytes()),
                'allMaps':lambda:materialize(x,full),'activeMap':lambda:materialize(x,[0]),
                'direct':lambda:materialize(load(path.read_bytes()),full),
                'deferred':lambda:materialize(load(path.read_bytes()),[0]),
                'decodedOnly':lambda:json.loads(raw)}.items():
                row[stage]={**sample(fn),**memory(fn)}
            p=Publisher(Path(d),load)
            def prepare():
                x['generation']+=1
                p.offer(0,x)
            def publish(): assert p.tick(150)
            row['submit']=sample(prepare)
            row['publish']=sample(publish,20,prepare)
            assert load(path.read_bytes())==x and p.pubs==22 and p.latest is p.active is None
            row.update(publications=p.pubs,offers=p.seq,issued_read_bytes=3*len(raw)*p.pubs,
                       issued_write_bytes=p.pubs*len(raw))
            weak=weakref.ref(p)
            del p
            gc.collect()
            assert weak() is None
            row.update(threads_after=threading.active_count(),retired=True)
            data['samples'].append(row)
        for size in (10,100,1024,4096):
            buf=(b'abc **def**\n'*((size*1024)//12+1))[:size*1024]
            data['hashes'].append(dict(kib=size,**sample(lambda:digest(buf))))
    print(json.dumps(data,indent=2))

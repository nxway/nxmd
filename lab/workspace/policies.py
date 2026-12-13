"""Equivalent disposable traces. Real storage operations, virtual gesture schedule."""
from model import encode,fixture,load,digest
from publisher import Publisher
from pathlib import Path
import tempfile, time, sys, json, statistics, gc, weakref, os, copy, threading
from faults import state,validate,deny

def compare(flush_each):
    with tempfile.TemporaryDirectory() as d:
        path=Path(d)/'session.json'
        path.write_bytes(encode(state(0)))
        owner=Publisher(Path(d),validate)
        writes=volume=0
        events=[]
        tick0=time.perf_counter()
        for i in range(1,1001):
            t=(i-1)*10
            owner.offer(t,state(i))
            sent=owner.manual(t) if flush_each else owner.tick(t)
            if sent:
                writes+=1
                volume+=len(owner.old[1])
                events.append([t,i])
        if owner.latest:
            assert owner.close(10000)=='clean'
            events.append([10000,1000])
            writes+=1
            volume+=len(owner.old[1])
        elapsed=time.perf_counter()-tick0
        assert writes==owner.pubs==(1000 if flush_each else 10)
        assert json.loads(path.read_bytes())==state(1000)
        ref=weakref.ref(owner)
        del owner
        gc.collect()
        assert ref() is None
        return dict(policy='each' if flush_each else 'coalesce',count=writes,volume=volume,
                    seconds=elapsed,retired=True,events=events if not flush_each else '10 ms intervals')

def receipt(expected,record):
    # Next-version proposal, exercised offline. Never use successful parsing to
    # supply absent publication fields or excuse an unrelated event.
    if (record['interval']!=1 or record['path']!='session.json' or record['overflow']
        or record['time']>15000 or record['kind']!='rename' or record['identity']==record['prior']):
        return False
    try:
        candidate=load(record['snapshot'])
        return json.loads(record['snapshot'])==candidate==expected
    except (ValueError,TypeError,OverflowError,RecursionError): return False

def observe():
    x=fixture(10)
    r=dict(interval=1,path='session.json',overflow=False,time=250,kind='rename',identity=35,prior=34,snapshot=encode(x))
    passed=[]
    assert receipt(x,r)
    for k,v in [('time',15001),('overflow',True),('kind','write'),('path','other.json'),('interval',0),
                ('identity',34),('snapshot',b'{}'),('snapshot',b'{"version":2,'+encode(x)[1:])]:
        assert not receipt(x,{**r,k:v})
        passed.append(k)
    for k,v in [('active',1),('vault',x['recent'][1]),('generation',41),('tabs',[]),('recent',x['recent'][::-1]),
                ('workspaces',x['workspaces'][::-1]),('sidebar_width',201),('window',None),('sidebar_visible',False)]:
        assert not receipt(x,{**r,'snapshot':encode({**x,k:v})})
        passed.append(k)
    y=copy.deepcopy(x)
    y['workspaces'][0]['locations'][0]['caret']=0
    assert not receipt(x,{**r,'snapshot':encode(y)})
    passed.append('stale caret')
    return passed

if __name__=='__main__':
    if not __debug__: raise RuntimeError('assertions required')
    assert threading.active_count()==1
    print(json.dumps(dict(comparisons=[compare(i) for i in [True,False,False,True]],
                          negative=observe(),threads=threading.active_count()),indent=2))

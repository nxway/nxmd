"""Small deterministic complete transactions, virtual scheduling, disposable files."""
import json
import tempfile
from pathlib import Path
from publisher import Publisher
from retry_replay import reproduce

def deny(stage):
    if stage == 'replace':
        raise PermissionError(13, 'replacement denied')

def check(p):
    assert p.active is None
    assert (p.timer is not None) == (p.message in ('pending', 'retry'))
    assert p.ack <= p.seq and not list(p.path.parent.glob('.research-*'))
    if p.latest:
        assert p.latest[0] == p.seq > p.ack
        assert p.message in ('pending', 'retry', 'blocked', 'conflict')
    if p.message == 'saved':
        assert p.ack == p.seq and p.latest is p.error is None and not p.retry
    if p.message in ('blocked', 'retry'):
        assert p.error and p.retry <= len(p.backoff)

def offer(p, now):
    return p.offer(now, {'value':p.seq+1})

def burst(p, when, phase):
    old=p.active
    assert p.close(when)=='wait'
    for _ in range(50):
        offer(p,when)
        assert not p.manual(when) and not p.tick(when+5000)
        assert p.active == old
    if phase=='denied':
        deny('replace')

def run(kind, root):
    f=root/'session.json'
    f.write_text('{"value":0}')
    p=Publisher(root,json.loads)
    offer(p,0)
    assert not p.tick(150,deny)
    check(p)
    first=p.timer
    assert first and first[1]==250
    if kind=='same-deadline':
        # Re-arming a deadline must retire its previous callback.
        p.arm(250)
        assert first[:2]==p.timer[:2] and p.timer!=first
        assert not p.fire(250,first) and p.fire(250,p.timer)
    elif kind=='stale':
        offer(p,200)
        assert p.due==250 and p.retry==1 and not p.fire(250,first)
        assert p.tick(250)
        assert not p.finish((1,1)) and not p.fire(250,first)
    elif kind in ('synced','published','denied'):
        def hook(s):
            if s==('replace' if kind=='denied' else kind):
                burst(p,250,kind)
        assert p.fire(250,first,hook)==(kind=='published')
        check(p)
        assert p.seq==51 and p.ack==int(kind=='published')
        assert p.message==('pending' if kind=='published' else 'retry')
        assert p.due==(400 if kind=='published' else 600)
        assert not p.finish((1,2)) and not p.fire(9000,first)
        assert p.tick(p.due)
        assert p.pubs==(2 if kind=='published' else 1)
    elif kind in ('persistent','interrupted','manual-supersession','discard'):
        while p.timer:
            t=p.due
            assert p.attempts<5
            stage='synced' if kind=='interrupted' else 'replace'
            def interfere(s):
                if s==stage:
                    burst(p,t,'synced' if kind=='interrupted' else 'denied')
            assert not p.tick(t,interfere)
            check(p)
        assert p.message=='blocked' and p.attempts==5 and p.retry==4
        assert p.seq==201 and p.ack==0
        for now in range(5000,5100):
            offer(p,now)
            assert not p.tick(now)
            assert p.close(now)=='veto with choices'
            check(p)
        assert p.attempts==5 and json.loads(f.read_bytes())=={'value':0}
        if kind=='discard':
            assert p.close(6000,True)=='explicit workspace discard'
            assert p.message=='discarded' and p.latest is None and not p.tick(10000)
        elif kind=='manual-supersession':
            assert p.manual(6000)
            offer(p,6100)
            assert not p.tick(6250,deny)
            assert not p.tick(6350,lambda s:offer(p,6350) if s=='synced' else None)
            assert p.message=='retry' and p.due==6700
            assert p.manual(7000)
        else:
            assert p.manual(6000)
    elif kind=='conflict':
        def conflict(s):
            if s=='synced':
                offer(p,250)
                f.write_bytes(b'external')
        assert not p.tick(250,conflict)
        assert f.read_bytes()==b'external' and p.message=='conflict'
        assert p.close(999)=='veto with choices' and not p.manual(1000)
    check(p)
    if kind not in ('conflict','discard'):
        assert p.message=='saved' and json.loads(f.read_bytes())=={'value':p.seq}
    return dict(case=kind,status=p.message,attempts=p.attempts,publications=p.pubs,
                seq=p.seq,ack=p.ack,disk=f.read_text())

if __name__=='__main__':
    if not __debug__: raise RuntimeError('Assertions required')
    rows=[]
    for phase in ('synced','published'):
        r=reproduce(phase)
        assert r['automatic'] and r['close']=='clean'
        assert r['events'][-1]['error'] is None
    for kind in ('synced','published','denied','persistent','interrupted','stale',
                 'same-deadline','discard','conflict','manual-supersession'):
        with tempfile.TemporaryDirectory() as d:
            rows.append(run(kind,Path(d)))
    print(json.dumps(rows,indent=2))

"""Owner's two exact schedules. Run unchanged against both versions, without -O."""
import hashlib
import json
from pathlib import Path
import tempfile
import publisher

def reproduce(stage):
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/'session.json'
        path.write_text('{"value": 0}')
        p = publisher.Publisher(path.parent, json.loads)
        events = []
        def observed(t, label):
            row = dict(t=t, event=label, disk=json.loads(path.read_bytes())['value'],
                       seq=p.seq, ack=p.ack, active=p.active, due=p.due, message=p.message,
                       latest=p.latest[0] if p.latest else None, retry=p.retry,
                       attempts=p.attempts, publications=p.pubs, error=p.error)
            events.append(row)
            return row
        def deny(s):
            if s=='replace':
                raise PermissionError(13,'denied')
        def change(s):
            if s==stage:
                assert p.offer(250,{'value':2})==2
                observed(250,'superseded')
        p.offer(0,{'value':1})
        assert not p.tick(150,deny)
        assert p.message=='retry' and p.due==250
        observed(150,'denial')
        assert p.tick(250,change)==(stage=='published')
        row=observed(250,'after retry')
        assert row['disk']==row['ack']==int(stage=='published') and row['latest']==2
        for now in range(251,10001):
            before=p.attempts
            p.tick(now)
            if p.attempts!=before:
                observed(now,'tick')
        end=observed(10000,'end')
        close=p.close(10001)
        if p.latest:
            assert close=='veto with choices' and p.manual(10002)
            observed(10002,'manual recovery')
        assert p.ack==2 and json.loads(path.read_bytes())=={'value':2}
        return dict(hook=stage,automatic=end['disk']==end['ack']==2 and end['latest'] is None,
                    close=close,events=events)

if __name__=='__main__':
    if not __debug__: raise RuntimeError('Assertions required')
    results=[reproduce(s) for s in ('synced','published')]
    print(json.dumps(dict(publisher_sha256=hashlib.sha256(Path(publisher.__file__).read_bytes()).hexdigest(),
                          cases=results),indent=2))
    raise SystemExit(0 if all(row['automatic'] for row in results) else 1)

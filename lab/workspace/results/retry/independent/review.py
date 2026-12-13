"""Offline Part A replay. Invoke with the path to a clone containing all three commits."""
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

BASE = 'b1120392c04d173fc7412caf271b4aec1a032af3'
RED = '3f7ecc903707cf33af76f55d2b78e2ac6ba2fbcf'
FIX = 'd10724dd8bc630fdc5558bdafa831a248c1f89f6'
AT = [150, 250, 600, 1600, 4600]
LAB = 'lab/workspace/'


def git(*args):
    return subprocess.check_output(['git', '-C', sys.argv[1], *args])


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def export(rev, names, directory):
    data = git('archive', '--format=tar', rev, *(LAB + n for n in names))
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        archive.extractall(directory, filter='data')


def retained(root, script, receipt, code):
    output = subprocess.run([sys.executable, '-B', script], cwd=root,
                            stdout=subprocess.PIPE, check=False)
    assert output.returncode == code
    expected = git('show', FIX + ':' + LAB + 'results/retry/' + receipt + '.json')
    assert output.stdout == expected
    return {'receipt': receipt, 'exit': code, 'matches_bytes': True,
            'sha256': digest(output.stdout), 'driver_sha256': digest((root / script).read_bytes())}


def offer(p, t):
    intent = {'value': p.seq + 1}
    n = p.offer(t, intent)
    assert n == intent['value']
    intent.clear()  # The writer must snapshot a complete intent.
    assert json.loads(p.latest[1]) == {'value': n}


def denied(stage):
    if stage == 'replace':
        raise PermissionError(13, 'injected')


def state(p, *, original_manual=False):
    assert p.active is None and not list(p.path.parent.glob('.research-*'))
    disk = json.loads(p.path.read_bytes())
    assert disk == {'value': p.ack}
    if p.latest:
        assert p.latest[0] == p.seq > p.ack
        assert json.loads(p.latest[1]) == {'value': p.seq}
    if p.message == 'saved':
        assert p.seq == p.ack and p.due is p.latest is None and p.retry == 0
        if original_manual:
            assert p.error == [13, None, 'injected']
        else:
            assert p.error is None
    return dict(seq=p.seq, ack=p.ack, disk=disk['value'], attempts=p.attempts,
                status=p.message, due=p.due, retry=p.retry, publications=p.pubs,
                latest=p.latest[0] if p.latest else None, error=p.error)


def reject(p, t, timer, completion):
    before = vars(p).copy()
    assert not p.fire(t, timer)
    assert not p.finish(completion)
    assert vars(p) == before


def depth_case(p, fixed, stage, depth):
    offer(p, 0)
    for i, t in enumerate(AT[:depth]):
        assert not p.tick(t, denied)
        assert p.message == 'retry' and p.due == AT[i + 1] and p.retry == i + 1
        assert p.error[0] == 13 and state(p)['ack'] == 0
    t = AT[depth]
    current = p.timer if fixed else (p.seq, p.due)

    def inject(point):
        if point == stage:
            assert p.active == (1, depth + 1)
            assert not p.finish((1, depth))  # Earlier attempt, same generation
            offer(p, t)
            assert p.close(t, discard=True) == 'wait'
            assert not p.manual(t) and not p.tick(t)
            assert p.ack == 0 and p.active == (1, depth + 1)

    replaced = stage == 'published'
    assert p.tick(t, inject) == replaced
    after = state(p)
    assert p.seq == 2 and p.ack == p.pubs == int(replaced)
    reject(p, t, current, (1, depth + 1))
    if not fixed:
        assert p.message == 'retry' and p.due is None
    elif replaced:
        assert p.message == 'pending' and p.due is not None
        assert p.retry == 0 and p.error is None
        if depth == 1:
            assert p.due == 400
    elif depth < 4:
        assert p.message == 'retry' and p.due == AT[depth + 1]
        assert p.retry == depth + 1 and p.error[0] == 13
    else:
        assert p.message == 'blocked' and p.due is None and p.retry == 4 and p.error[0] == 13
    ticks = []
    for now in range(t + 1, 10001):
        count = p.attempts
        published = p.tick(now)
        assert p.attempts == count + int(published)
        if published:
            ticks.append(now)
    end = state(p)
    close = p.close(10001)
    if not fixed or (not replaced and depth == 4):
        assert not ticks and close == 'veto with choices' and state(p) == after
        assert p.manual(10002)
    else:
        assert ticks == [max(t + 1, after['due'])] and close == 'clean'
    final = state(p, original_manual=not fixed)
    assert final['status'] == 'saved' and p.ack == 2 and p.close(10003) == 'clean'
    return dict(hook=stage, retry_time=t, after=after, automatic_publications=ticks,
                at_10000=end, close=close, final=final)


def sustained(p, mode):
    offer(p, 0)
    history = []
    for attempt, t in enumerate(AT, 1):
        assert p.due == t and p.retry == attempt - 1
        old = p.timer
        if attempt > 1:
            for _ in range(7):
                offer(p, t - 1)
            assert p.timer != old and p.due == t and p.retry == attempt - 1
            reject(p, t, old, (1, 1))
        active_timer = p.timer

        def inject(stage):
            if stage == 'synced' and attempt > 1:
                for _ in range(9):
                    offer(p, t)
                assert p.close(t) == 'wait' and not p.tick(t)
            if mode != 'interrupted' or attempt == 1:
                denied(stage)

        assert not p.fire(t, active_timer, inject)
        reject(p, t, active_timer, (active_timer[0], attempt))
        assert p.message == ('blocked' if attempt == 5 else 'retry')
        assert p.attempts == attempt and p.pubs == 0 and p.error[0] == 13
        assert p.close(t) == 'veto with choices'
        history.append(state(p))
    for t in range(4601, 4801):
        offer(p, t)
        assert p.close(t) == 'veto with choices' and not p.tick(t)
    assert p.seq == 265 and p.retry == 4 and p.attempts == 5 and p.timer is None
    assert p.message == 'blocked' and not p.tick(10000)
    blocked = state(p)
    if mode == 'discard':
        assert p.close(10001, discard=True) == 'explicit workspace discard'
        assert p.message == 'discarded' and p.latest is p.timer is None and p.ack == 0
    else:
        assert p.manual(10001) and p.ack == 265 and p.attempts == 6 and p.pubs == 1
    assert p.close(10002) == 'clean' and not p.tick(20000)
    return dict(mode=mode, history=history, after_offers=blocked, final=state(p))


def restart_episode(p):
    offer(p, 0)
    assert not p.tick(150, denied)
    assert p.tick(250, lambda s: offer(p, 250) if s == 'published' else None)
    assert p.ack == 1 and p.seq == 2 and p.due == 400 and p.retry == 0 and p.error is None
    for i, t in enumerate([400, 500, 850, 1850, 4850]):
        assert p.due == t and p.retry == i and not p.tick(t, denied)
        assert p.close(t) == 'veto with choices'
    assert p.timer is None and p.attempts == 7 and p.message == 'blocked'
    blocked = state(p)
    assert p.manual(5000) and p.close(5001) == 'clean' and p.ack == 2
    return dict(blocked=blocked, final=state(p))


def fresh(module, operation, *args):
    with tempfile.TemporaryDirectory() as d:
        path = Path(d) / 'session.json'
        path.write_bytes(b'{"value": 0}')
        return operation(module.Publisher(path.parent, json.loads), *args)


def replay(rev):
    fixed = rev == FIX
    with tempfile.TemporaryDirectory() as d:
        export(rev, ['publisher.py'], d)
        export(RED, ['retry_replay.py'], d)
        root = Path(d) / LAB
        source = root / 'publisher.py'
        result = dict(commit=rev, publisher_sha256=digest(source.read_bytes()))
        result['unchanged'] = retained(root, 'retry_replay.py', 'corrected' if fixed else 'original',
                                       0 if fixed else 1)
        spec = importlib.util.spec_from_file_location('isolated', source)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        result['independent'] = [fresh(module, depth_case, fixed, stage, depth)
                                 for depth in range(1, 5 if fixed else 2)
                                 for stage in ('synced', 'published')]
        if fixed:
            export(rev, ['retry_controls.py'], d)
            result['controls'] = retained(root, 'retry_controls.py', 'controls', 0)
            result['persistent'] = [fresh(module, sustained, mode)
                                    for mode in ('denial', 'interrupted', 'discard')]
            result['new_episode'] = fresh(module, restart_episode)
        return result


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Assertions required')
    assert git('rev-parse', FIX + '^', RED + '^').decode().splitlines() == [RED, BASE]
    for name, a, b in [('publisher.py', BASE, RED), ('retry_replay.py', RED, FIX),
                       ('results/retry/original.json', RED, FIX)]:
        assert git('show', a + ':' + LAB + name) == git('show', b + ':' + LAB + name)
    print(json.dumps(dict(replay_commit=RED, driver_sha256=digest(Path(__file__).read_bytes()),
                          baseline=replay(BASE), correction=replay(FIX)), indent=2))

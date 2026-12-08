"""Score the explicitly requested collection. Partial runs cannot be mistaken for full qualification."""
import argparse
import csv
import json
import math
import os
import statistics as stats
from pathlib import Path

from plan import cases, matrix

MIB = 1024**2
HASHES = {
    '8-plain': '7ea7ef67b57275a7d3187f4f17e23b6aab779acaa63c4597c94594dca3772931',
    '100-plain': '34f99942fd1775c7e48ec6499730c33221b8386de1a90770da013aa08da53cae',
    '4096-plain': '4f6acdee298e24de088a12646bd976210d9bea637a63bad5f4e758a1604c2cee',
    '4096-formatted': '2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e',
    '4096-distinct': '5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5',
    '4096-thirty-two-tables': 'a55c252ac51e45fc006a9ae4925ca9bf7404034c1984110e9a28cbd30df1e288',
    'dense': '93cbcd9804f26705966857c3769b2243f2dc9101941a04d2475087b533fc00bc',
    'paint-100': 'a6377c3032ffbe8be1f32ed82dbe2c8c1f89c21682df0234584687cbbabacf41',
    'paint-4096': 'ee59fb93086ed6150f9b58a471c9a6baea90a963583340e3aab29b12c7934fb7',
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_json(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def lines(path):
    return [json.loads(line) for line in path.read_text(encoding='utf-8-sig').splitlines() if line.strip()]


def summary(values):
    values = sorted(values)
    require(values and all(math.isfinite(x) and x >= 0 for x in values), 'missing/invalid samples')
    return dict(n=len(values), p50=stats.median(values), p95=values[math.ceil(0.95 * len(values)) - 1], maximum=values[-1])


def samples(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        rows = [(int(r['tick']), int(r['private'])) for r in csv.DictReader(stream)]
    gaps = [b[0] - a[0] for a, b in zip(rows, rows[1:])]
    require(len(gaps) >= 2 and max(x[1] for x in rows) > 0, 'missing private memory samples')
    return rows, dict(n=len(rows), gap_ms=summary(gaps), peak_bytes=max(x[1] for x in rows))


def check_actions(rows, operations):
    output = {}
    for op in operations:
        subset = [r for r in rows if r['op'] == op]
        require([r['index'] for r in subset] == list(range(-2, 20)), f'incomplete ordered {op} series')
        require(all(0 <= r['ms'] <= 15000 for r in subset), f'15 s {op} watchdog exceeded')
        output[op] = summary([r['ms'] for r in subset if r['index'] >= 0])
    return output


def extract(path, case, side, lane, host, pin):
    status = read_json(path / 'status.json')
    require(status['case'] == case and status['lane'] == lane and status['side'] == side, 'status subject or lane mismatch')
    require(status['order'] == int((side == 'candidate') != (lane == 2)), 'order mismatch')
    require(status['lab'] == host['lab'] and status['machine'] == host['machine'], 'runner/lab mismatch')
    require(all(status[k] == pin[k] for k in ('exe', 'zip', 'commit', 'artifact')), 'subject pin mismatch')
    require(status['status'] == 'complete', f"driver did not complete: {status['status']}")
    kind, fixture = case.split('-', 1)
    expected = HASHES[case if kind == 'paint' else fixture]
    result = dict(status=status, hash=expected, latency_ms={})
    if kind == 'paint':
        info = read_json(path / 'find.json')
        require(info['fixture_sha256'].lower() == expected and info['sha256'].lower() == pin['exe'], 'Find final source or binary hash')
        require((path / 'resources.csv').stat().st_size > 300, 'missing Find resource series')
        result['latency_ms'] = check_actions(lines(path / 'actions.jsonl'), ('query-ink', 'reveal-ink', 'rapid-ink'))
        result['process'] = read_json(path / 'process.json')
        return result
    events = lines(path / 'events.jsonl')
    def data(kind):
        return [r['data'] for r in events if r['kind'] == kind]
    require(not any(data(k) for k in ('case-failure','timeout','safety-abort')), 'failed native event')
    env, = data('environment')
    require(env['hash'].lower() == pin['exe'] and env['commit'] == pin['commit'] and env['machine'] == host['machine'], 'driver provenance mismatch')
    start, = data('start')
    require(bool(data('exit')), 'no clean exit acknowledgement')
    result['process'] = start
    if kind == 'peak':
        points = {r['phase']: r for r in data('checkpoint')}
        small = fixture == '100-plain'
        receipt = lines(path / 'fixtures.jsonl')[0]['sha256'] if small else data('case')[0]['hash']
        require(receipt.lower() == expected, 'controlled fixture hash')
        required = ('warm','accepted-open','open-5','closed') if small else ('neutral','before-open','open-5','open-30','open-120','undo-durable-3','copied','closed-5','closed-30','closed-120','replaced-5')
        require(all(k in points for k in required), 'missing original acquisition/retirement phase')
        _, series = samples(path / f'{fixture}-fast.csv')
        result['counter'] = series
        result['checkpoints'] = points
        result['increment_bytes'] = series['peak_bytes'] - points[required[0]]['private']
        return result
    require(data('fixture')[0]['sha'].lower() == expected, 'fixture hash mismatch')
    if kind == 'frozen':
        raw = data('large-input')
        warmups = data('warmup-input')
        require([r['i'] for r in warmups] == list(range(1,11)) and [r['i'] for r in raw] == list(range(1,101)), 'frozen input count/order')
        require(all(0 <= r['ms'] <= 15000 for r in [*warmups, *raw]), 'frozen 15 s watchdog')
        dist = summary([r['ms'] for r in raw])
        require(dist['p95'] == data('launch-latency')[0]['p95_ms'] and data('restart-verified'), 'frozen summary or restart missing')
        result['latency_ms'] = {'frozen-input': dist}
        result['cold_open_exact_copy_ms'] = data('large-ready')[0]['ms']
        require(0 <= result['cold_open_exact_copy_ms'] <= 15000, '15 s cold-open acknowledgement watchdog')
        return result
    require(data('verified-source')[0]['sha'].lower() == expected, 'final source hash missing')
    if kind in ('edit', 'cold'):
        ops = ('edit-select-copy','save-edited','undo-save','full-copy','copy-through-end') if kind == 'edit' else ('open-to-session','open-to-full-copy-through-end')
        result['latency_ms'] = check_actions(data('action'), ops)
    if kind == 'retire':
        thresholds = dict(handles=8, threads=2, user=4, gdi=4)
        checkpoints = [r for r in events if r['kind'] == 'checkpoint']
        points = {(r['data']['cycle'],r['data']['phase']): r for r in checkpoints}
        fast, result['counter'] = samples(path / 'fast.csv')
        result['warm_closes'] = []
        for cycle in (1, 2, 3):
            end = points[cycle, 'closed-120']['tick']
            plateau = [n for tick, n in fast if end-60000 <= tick <= end]
            require(len(plateau) > 100, 'missing last-minute retirement samples')
            close = {phase: points[cycle, phase]['data'] for phase in ('closed-5', 'closed-30', 'closed-120')}
            require(all(p['windows'] == 1 and p['drafts'] == 0 for p in close.values()), 'native window or draft persists')
            close['last_minute_median_private'] = stats.median(plateau)
            result['warm_closes'].append(close)
        neutral = points[0, 'neutral']['data']
        first, middle, last = result['warm_closes']
        require((3,'replaced-5') in points, 'missing vault replacement')
        result['retirement_triggers'] = []
        for key, threshold in thresholds.items():
            numbers = [close['closed-120'][key] for close in (first,middle,last)]
            if max(numbers) - neutral[key] > threshold or numbers[-1] - numbers[0] > threshold or numbers[0] < numbers[1] < numbers[2]:
                result['retirement_triggers'].append(dict(counter=key, neutral=neutral[key], closes=numbers, threshold=threshold))
        private = [close['last_minute_median_private'] for close in (first,middle,last)]
        result['third_minus_first_private_bytes'] = private[-1] - private[0]
        if private[0] < private[1] < private[2]:
            result['retirement_triggers'].append(dict(counter='last_minute_median_private', closes=private))
    return result


def compare(report, case, lanes, gate):
    if len(lanes) != 3:
        return
    pairs = [lanes[str(lane)] for lane in (1,2,3)]
    if not all('baseline' in p and 'candidate' in p for p in pairs):
        return
    metrics = pairs[0]['baseline']['latency_ms']
    report['paired'][case] = {}
    for action in metrics:
        by_quantile = {}
        for q in ('p50','p95'):
            observations = []
            for i, pair in enumerate(pairs, 1):
                base = pair['baseline']['latency_ms'][action][q]
                subject = pair['candidate']['latency_ms'][action][q]
                limit = max(15, base * .1)
                observations.append(dict(lane=i,baseline=base,candidate=subject,delta=subject-base,limit=limit,over=subject-base > limit))
            by_quantile[q] = observations
            if sum(o['over'] for o in observations) >= 2:
                report['paired_investigations'].append(f'{case} {action} {q}')
        report['paired'][case][action] = by_quantile
    if case.startswith('frozen-'):
        ordinary = case == 'frozen-8-plain'
        for i, pair in enumerate(pairs, 1):
            b = pair['baseline']['latency_ms']['frozen-input']['p95']
            c = pair['candidate']['latency_ms']['frozen-input']['p95']
            if c > (400 if ordinary else 1000) or (ordinary and c-b > 100):
                report['failures'].append(f'{case} lane {i} frozen input gate')
    if case.startswith('peak-'):
        reductions = [p['baseline']['counter']['peak_bytes']-p['candidate']['counter']['peak_bytes'] for p in pairs]
        report['paired'][case]['peak_reduction_MiB'] = [d / MIB for d in reductions]
        if gate == 'perf02':
            if case == 'peak-100-plain':
                if any(p['candidate']['increment_bytes'] > 32*MIB for p in pairs):
                    report['failures'].append('ordinary incremental private peak >32 MiB')
            else:
                if max(p['candidate']['counter']['peak_bytes'] for p in pairs) > 220*MIB:
                    report['failures'].append(f'{case} individual peak >220 MiB')
                if stats.median(reductions) < 20*MIB:
                    report['failures'].append(f'{case} median paired reduction <20 MiB')



def partial_evidence(path):
    partial = {}
    if (path / 'status.json').is_file():
        partial['driver'] = read_json(path / 'status.json')
    for name in ('actions.jsonl','events.jsonl'):
        f = path / name
        if not f.exists():
            continue
        # A terminated process can leave its last line incomplete. Preserve all complete observations.
        observed = []
        for line in f.read_text(encoding='utf-8-sig',errors='replace').splitlines():
            try:
                observed.append(json.loads(line))
            except ValueError:
                partial['truncated_line'] = True
        partial[name] = len(observed)
        for record in observed:
            if record.get('kind') in ('case-failure','timeout','launch-latency','failure-evidence'):
                partial.setdefault('failure_or_gate_events',[]).append(record)
    return partial

def score(root, selection, gate):
    selected = cases(selection)
    report = dict(selection=selection, gates=gate, expected=selected, launches={}, paired={}, failures=[], partial={}, paired_investigations=[], retirement_investigations=[])
    known_pins = {}
    for cell in matrix(selected)['include']:
        lane, group = cell['lane'], cell['group']
        dirs = list(root.glob(f'raw-{group}-{lane}-*'))
        for case in cell['cases'].split(','):
            collected = report['launches'].setdefault(case, {}).setdefault(str(lane), {})
            for side in ('baseline', 'candidate'):
                label = f'{case} lane {lane} {side}'
                try:
                    require(len(dirs) == 1, 'missing or ambiguous Actions artifact')
                    folder = dirs[0]
                    host = read_json(folder / 'host.json')
                    require(host['screen'] == [1024,768], 'controlled resolution mismatch')
                    pin = read_json(folder / f'{side}-pin.json')
                    signature = ','.join(str(pin[k]) for k in ('commit','artifact','zip','exe'))
                    require(signature == os.environ.get(side.upper(), signature), 'dispatch pin mismatch')
                    require(signature == known_pins.setdefault(side, signature), 'subject changed between pairs')
                    value = extract(folder / case / side, case, side, lane, host, pin)
                    collected[side] = value
                    for trigger in value.get('retirement_triggers', []):
                        report['retirement_investigations'].append(dict(launch=label, **trigger))
                except (KeyError, OSError, TypeError, IndexError, ValueError) as exc:
                    report['failures'].append(f'{label}: {exc}')
                    if len(dirs) == 1:
                        report['partial'][label] = partial_evidence(dirs[0] / case / side)
    report['package_pins'] = known_pins
    for case, lanes in report['launches'].items():
        compare(report, case, lanes, gate)
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path)
    parser.add_argument('selection')
    parser.add_argument('gate', choices=('perf02','observational'))
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = score(args.root, args.selection, args.gate)
    args.output.write_text(json.dumps(result, indent=2), encoding='utf-8')
    for key in ('failures','paired_investigations','retirement_investigations'):
        print(key, json.dumps(result[key]))
    raise SystemExit(bool(result['failures'] or result['paired_investigations']))

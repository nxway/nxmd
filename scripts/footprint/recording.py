"""Verify closed Procmon 4.13 recordings. Adapted from dd1aaaa observation/score.py."""
import csv
import hashlib
import json
import mmap
import re
import struct
import sys
from datetime import datetime
from pathlib import Path, PureWindowsPath


class Incomplete(ValueError):
    """Only fixed diagnostic labels from this exception may enter public receipts."""


def require(condition, label):
    if not condition:
        raise Incomplete(label)


def clock(day):
    # The disposable Windows host exports UTC with seven fractional digits.
    h, m, s, frac, suffix = re.fullmatch(r'(\d+):(\d+):(\d+)\.(\d{7}) (AM|PM)', day).groups()
    return ((int(h) % 12 + 12 * (suffix == 'PM')) * 3600 + int(m) * 60 + int(s)) * 10_000_000 + int(frac)


def filetime(utc):
    main, frac = re.fullmatch(r'(.+)\.(\d{7})Z', utc).groups()
    return int((datetime.fromisoformat(main) - datetime(1601, 1, 1)).total_seconds()) * 10_000_000 + int(frac)


HEADER = struct.Struct('<IIIHHIQQIHHII')
KEY_EVENTS = {(1, 7): 'Process Start', (1, 2): 'Process Exit', (2, 4): 'RegSetValue', (3, 24): 'WriteFile', (6, 24): 'WriteFile'}


def tail_count(b, start, end, actor, last, since):
    # A plausible unindexed actor header is negative evidence only. Do not rely
    # on an unbroken tail, chronological timestamps or a fixed number of rows.
    key = struct.pack('<I', actor)
    pos, count = start, 0
    while (pos := b.find(key, pos, end)) != -1 and pos + HEADER.size <= end:
        _, _, family, _, _, seq, _, instant, _, depth, _, size, _ = HEADER.unpack_from(b, pos)
        if (1 <= family <= 6 and seq > last.get(family == 5, 0) and instant >= since
                and pos + HEADER.size + depth * 8 + size <= end):
            count += 1
        pos += 1
    return count


def indexed(b, rows, pid, report, witnesses):
    """Reconcile the full index before making a decision about any PID subset."""
    def u(pos):
        return struct.unpack_from('<I', b, pos)[0]

    first, index, procs, strings = struct.unpack_from('<QQQQ', b, 0x240)
    count = u(0x234)
    require(b[:8] == b'PML_\t\0\0\0' and u(8) == 1 and count > 0 and
            0x3a8 <= first < index and index + 5 * count == procs < strings < len(b), 'invalid PML')
    report['pmlRows'] = count
    ids = {}
    for j in range(u(procs)):
        p = procs + u(procs + 4 + 4 * (u(procs) + j))
        require(procs < p and p + 72 <= strings and u(p) not in ids, 'invalid process table')
        ids[u(p)] = u(p + 4)
        if u(p + 4) == pid:
            actor, parent = u(p), u(p + 8)
            require(u(p + 68) < u(strings), 'missing image')
            text = strings + u(strings + 4 + 4 * u(p + 68))
            image = b[text + 4:text + 4 + u(text)].decode('utf-16le').rstrip('\0')
    require(list(ids.values()).count(pid) == 1, 'absent or reused actor PID')

    last, selected, spans = {}, [], []
    main_end = None
    i = 0
    for i, row in enumerate(rows, 1):
        require(i <= count, 'extra CSV rows')
        pos = u(index + 5 * (i - 1))
        key, _, family, code, _, seq, _, instant, status, depth, _, size, _ = HEADER.unpack_from(b, pos)
        payload = pos + HEADER.size + depth * 8
        require(first <= pos and payload + size <= index, 'truncated record')
        spans.append((pos, payload + size))
        op = row['Operation']
        net = family == 5
        require(1 <= family <= 6 and seq >> 29 == int(net) and op.startswith(('TCP ', 'UDP ')) == net,
                'wrong sequence domain')
        require(seq == last.get(net, seq - 1) + 1 and not re.search(
            'events? (lost|dropped)|(dropped|lost) events?', op, re.I), 'index discontinuity or loss')
        last[net] = seq
        if not net:
            main_end = payload + size
        require(ids.get(key) == int(row['PID']) and clock(row['Time of Day']) == instant % 864000000000,
                'index and CSV attribution differ')
        if i == 1:
            since = instant
        if key == actor or row['Path'].casefold() in witnesses:
            actual = KEY_EVENTS.get((family, code))
            if actual or op in KEY_EVENTS.values():
                require(actual == op and (status == 0) == (row['Result'] == 'SUCCESS'), 'indexed operation mismatch')
            if op in ('Process Start', 'Process Exit'):
                require(size >= 4 and u(payload) == (parent if op == 'Process Start' else 0), 'wrong parent or exit')
            if op in ('WriteFile', 'RegSetValue') and status == 0:
                # v9 x64 counted path in the filesystem and registry details.
                length, offset = (64, 68) if op == 'WriteFile' else (0, 16)
                flags = struct.unpack_from('<H', b, payload + length)[0]
                codec = 'ascii' if flags & 0x8000 else 'utf-16le'
                width = (flags & 0x7fff) * (1 if codec == 'ascii' else 2)
                require(width and offset + width <= size and
                        b[payload + offset:payload + offset + width] == row['Path'].encode(codec),
                        'raw witness mismatch')
            row['ticks'] = instant
            selected.append((i, row))
    report.update(csvRows=i, streams={('network' if k else 'main'): v for k, v in last.items()})
    require(i == count, 'short CSV')
    # A network row can precede a physically earlier main-domain record.
    spans.sort()
    require(main_end and spans[0][0] == first and all(a[1] <= z[0] for a, z in zip(spans, spans[1:])),
            'overlapping or incomplete index')
    report['unindexedActorHeaders'] = tail_count(b, main_end, index, actor, last, since)
    return selected, parent, image, ids


def verify_registry(events, pid, sets, report):
    # Supplemental corroboration only. Empty ETW KeyName never authorizes a destination.
    providers = set()
    values = []
    for row in events:
        require(int(row['pid']) == pid, 'wrong ETW PID')
        providers.add(row['provider'])
        if row['provider'] == 'Microsoft-Windows-Kernel-Registry' and row['id'] == '5':
            fields = json.loads(row['fields'])
            if int(fields['Status']) == 0:
                values.append((fields['ValueName'].casefold(), int(fields['DataSize'])))
    report['etwSets'] = len(values)
    require({'Microsoft-Windows-Kernel-File', 'Microsoft-Windows-Kernel-Registry'} <= providers,
            'missing ETW provider')
    require(len(values) == len(sets), 'registry count discrepancy')
    for value, size in sorted(values, key=lambda x: -len(x[0])):
        match = next((s for s in sets if s[0].endswith('\\' + value) and s[1] == size), None)
        require(value and match, 'registry value or length discrepancy')
        sets.remove(match)


def verify(b, rows, record, report, events=None):
    product = events is not None
    pid = record['targetPid' if product else 'writer']
    report.update(pid=pid, pmlSHA256=hashlib.sha256(b).hexdigest())
    phases = ('ready', 'terminal') if product else ('ready', 'drain', 'terminal')
    witnesses = {record.get(k, {}).get('path', '').casefold() for k in phases} - {''}
    selected, parent, image, ids = indexed(b, rows, pid, report, witnesses)
    actor = [(i, r) for i, r in selected if int(r['PID']) == pid]
    starts = [(i, r) for i, r in actor if r['Operation'] == 'Process Start']
    exits = [(i, r) for i, r in actor if r['Operation'] == 'Process Exit']
    sets = []
    for _, row in actor:
        if row['Operation'] == 'RegSetValue' and row['Result'] == 'SUCCESS':
            match = re.search(r'\bLength: ([\d,]+)', row['Detail'])
            if product:
                require(match, 'unknown registry length')
            sets.append((row['Path'].casefold(), int(match[1].replace(',', '')) if match else None))
    report.update(actorRows=len(actor), starts=[i for i, _ in starts], exits=[i for i, _ in exits],
                  indexedSets=len(sets))
    require(not report['unindexedActorHeaders'], 'unindexed actor activity')
    require(len(starts) == len(exits) == 1, 'missing or repeated process boundary')
    (start, begin), (end, finish) = starts[0], exits[0]
    expected = record['executable' if product else 'writerPath'].casefold()
    require(begin['Result'] == finish['Result'] == 'SUCCESS' and image.casefold() == expected
            and expected in begin['Detail'].casefold() and re.match(r'^Exit Status: 0(,|$)', finish['Detail']),
            'wrong actor identity or termination')
    require(len(witnesses) == len(phases), 'missing or duplicated witness')
    require(parent == record['controller'] != pid and list(ids.values()).count(parent) == 1, 'wrong controller')
    ready, terminal = record['ready'], record['terminal']
    launched = record['processStart' if product else 'writerStart']
    exited = record['exitUtc' if product else 'writerExit']
    require(ready['requested'] <= ready['observed'] <= launched
            < exited <= terminal['requested'] <= terminal['observed']
            <= record['stopRequested'] <= record['stopped'] <= record['exported'], 'invalid observation interval')
    times = {}
    for name in phases:
        signal = record[name]
        path = signal['path'].casefold()
        require(re.fullmatch(r'[0-9a-f]{32}\.ok', PureWindowsPath(path).name)
                and signal['progress'][-1].get('seen') is True, 'missing live progress')
        seen = [(i, r) for i, r in selected if r['Path'].casefold() == path]
        writes = [(i, r) for i, r in seen if int(r['PID']) == parent
                  and r['Operation'] == 'WriteFile' and r['Result'] == 'SUCCESS']
        require(writes, 'missing indexed controller witness')
        report[name], marker = writes[0]
        times[name] = marker['ticks']
        if name != 'ready':
            require(seen[0][0] > end and marker['ticks'] > finish['ticks']
                    and filetime(exited) < marker['ticks'] <= filetime(record['stopped']), 'premature terminal')
        else:
            arm = record['started' if product else 'armUtc']
            require(marker['ticks'] < begin['ticks'] and filetime(arm) <= marker['ticks'] < filetime(launched),
                    'late readiness')
    require(report['ready'] < actor[0][0] <= start < end <= actor[-1][0] < report['terminal'],
            'actor outside indexed witnesses')
    require(begin['ticks'] < finish['ticks'] and
            all(times['ready'] < row['ticks'] < times['terminal'] for _, row in actor),
            'actor clock outside lifecycle')
    if not product:
        drain = record['drain']
        require(exited <= drain['requested'] <= drain['observed'] <= terminal['requested']
                and report['drain'] < report['terminal'] and times['drain'] < times['terminal'],
                'missing post-exit drain')
    report['observed'] = {name: record[name]['observed'] for name in phases}
    report['afterExitRows'] = len([i for i, _ in actor if i > end])
    if product:
        verify_registry(events, pid, sets, report)
    else:
        paths = {r['Path'].casefold() for i, r in actor
                 if start < i < end and r['Operation'] == 'WriteFile' and r['Result'] == 'SUCCESS'}
        require(len(record['destinations']) == 3 and all(d['path'].casefold() in paths for d in record['destinations']),
                'missing indexed file canary')
        require(any(start < i < end and r['Operation'] == 'RegSetValue' and r['Result'] == 'SUCCESS'
                    and r['Path'].casefold() == 'hkcu\\' + record['reg'].casefold() + '\\denied'
                    for i, r in actor), 'missing indexed registry canary')


def main(stage, raw, result):
    report = {'stage': stage, 'complete': False}
    try:
        with (raw/'fixture.pml').open('rb') as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as b, \
                (raw/'fixture.csv').open(encoding='utf-8-sig', newline='') as c:
            record = json.loads((raw/'coverage.json').read_bytes())
            if stage == 'product':
                with (result/'process-events.csv').open(encoding='utf-8-sig', newline='') as e:
                    verify(b, csv.DictReader(c), record, report, csv.DictReader(e))
            else:
                require(stage == 'qualification', 'unknown stage')
                verify(b, csv.DictReader(c), record, report)
        report['complete'] = True
    except Exception as error:
        report['reason'] = str(error) if isinstance(error, Incomplete) else type(error).__name__
        raise SystemExit('Recording rejected. See coverage receipt.') from None
    finally:
        (result/f'{stage}-coverage.json').write_text(json.dumps(report, indent=2), encoding='utf-8')


if __name__ == '__main__':
    main(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]))

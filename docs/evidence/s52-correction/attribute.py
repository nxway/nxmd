"""Offline cross-check of NXMD's qualified 4.13 PML against its ordered CSV.

Use only a private local scratch directory. Outputs contain target-PID data.
Evidence only. No path exceptions or positive decisions are implemented here.
"""
import csv
import hashlib
import json
import mmap
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path, PureWindowsPath as Win
from struct import unpack_from

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / 'scripts/footprint'))
from destinations import assess, endpoints

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
raw, evidence, out = map(Path, sys.argv[1:])
out.mkdir(exist_ok=True, parents=True)
receipt = evidence / 'smoke-results/portable'
identity = json.loads((receipt / 'identity.json').read_text())
assert identity['monitorVersion'] == '4.13'
pid = identity['targetPid']
hashes = {}
for r in json.loads((evidence / 'snapshots/raw.json').read_text()):
    path = Win(r['file'])
    if path.parent.name == 'footprint-raw' and path.name in ('fixture.pml', 'fixture.csv'):
        with (raw / path.name).open('rb') as f:
            hashes[path.name] = hashlib.file_digest(f, 'sha256').hexdigest()
        assert hashes[path.name] == r['sha256'].lower()
assert len(hashes) == 2

f = (raw / 'fixture.pml').open('rb')
m = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)


def num(fmt, offset):
    return unpack_from('<' + fmt, m, offset)[0]


def u(i):
    return num('I', i)


def q(i):
    return num('Q', i)


assert m[:4] == b'PML_' and u(4) == 9 and u(8) == 1
n, offsets, procs, strings = u(0x234), q(0x248), q(0x250), q(0x258)


def string(k):
    assert k < u(strings)
    i = strings + u(strings + 4 + k * 4)
    return m[i+4:i+4+u(i)].decode('utf-16le').rstrip(chr(0))


records = [procs + u(procs + 4 + 4*(u(procs)+i)) for i in range(u(procs))]
process, = [a for a in records if u(a+4) == pid]
assert Win(string(u(process+68))) == Win(identity['image']) == Win(identity['executable'])
modules = {}
for j in range(u(process+104)):
    t = process + 108 + 64*j
    modules[q(t+8)] = dict(size=u(t+16), path=string(u(t+20)),
                            version=string(u(t+24)), company=string(u(t+28)))
used = {}


def resolve(addr):
    for base, info in modules.items():
        if base <= addr < base + info['size']:
            key = Win(info['path']).name.lower()
            assert used.setdefault(key, info) == info
            return f'{key}+{addr-base:x}'
    return '?'


def ticks(text):
    clock, ap = text.split()
    time, frac = clock.split('.')
    h, minute, sec = map(int, time.split(':'))
    return ((h % 12 + 12*(ap == 'PM'))*3600 + minute*60 + sec)*10**7 + int(frac.ljust(7, '0'))


types = {'RegCreateKey': (2, 1), 'RegSetValue': (2, 4), 'RegDeleteValue': (2, 10),
         'WriteFile': (6, 24), 'SetStorageReservedIdInformation': (3, 26),
         'SetPipeInformation': (6, 26)}
ops = re.compile('^(WriteFile|Set.*File|Set.*Volume|Reg(Set|Create|Delete|Rename|Load|UnLoad|Restore|Replace|Save)|FlushBuffersFile)', re.I)
extra = re.compile('^Set(Rename|Link|HardLink|Disposition)Information', re.I)
before = json.loads((receipt / 'destinations.json').read_text())
unknown = iter(before['unclassified'])
expected = next(unknown, None)
events, side, all_rows, transfers = [], [], [], []
groups = defaultdict(Counter)
lifecycle = []
samples = Counter()
with (receipt / 'monitor-writes.csv').open(encoding='utf-8-sig', newline='') as old, \
        (raw / 'fixture.csv').open(encoding='utf-8-sig', newline='') as original:
    prior = list(csv.DictReader(old))
    k = 0
    for i, row in enumerate(csv.DictReader(original)):
        if row['PID'] != str(pid):
            continue
        op, path = row['Operation'], row['Path']
        o = u(offsets + i*5)
        assert row['Process Name'] == 'nxmd.exe' and u(o) == u(process)
        samples[op] += 1
        # The old observer did not include extended operations. Bind every
        # original row in order and also replay the corrected endpoint filter.
        keep = ops.match(op) or (op == 'CreateFile' and re.search(
            'Disposition: (Create|OpenIf|Overwrite|Supersede)', row['Detail'], re.I))
        if keep or extra.match(op):
            all_rows.append(row)
            if keep or (k < len(prior) and all(row[x] == v for x, v in prior[k].items())):
                assert all(row[x] == v for x, v in prior[k].items())
                k += 1
        if op in ('Process Start', 'Process Exit'):
            lifecycle.append([i, op, row['Time of Day']])
        if row['Result'] != 'SUCCESS':
            continue
        if op.startswith(('SetRename', 'SetLink', 'SetHardLink')):
            transfers.append(list(endpoints(row)))
        other = op.startswith('Set') and not keep and not extra.match(op)
        if not other and expected != dict(operation=op, path=path):
            continue
        assert u(o+36) == 0 and ticks(row['Time of Day']) == q(o+28) % 864000000000
        assert (u(o+8), num('H', o+12)) == types[op]
        frames = unpack_from('<%dQ' % num('H', o+40), m, o+52)
        user = [resolve(x) for x in frames if x < 2**63]
        names = [x.split('+')[0] for x in user]
        anchor = next((x for x in user if x.startswith('nxmd.exe+')), 'worker')
        group = next((x for x in ('comdlg32.dll', 'explorerframe.dll', 'urlmon.dll',
                                  'windows.storage.dll') if x in names), 'other')
        bucket = f'{group} / {anchor}'
        detail = row['Detail']
        kind = op
        if op == 'RegCreateKey':
            kind = detail.split('Disposition: ')[-1]
        event = dict(csv_index=i, tid=u(o+4), timestamp=row['Time of Day'], operation=op,
                     path=path, detail=detail, stack=user, group=bucket)
        if other:
            side.append(event)
        else:
            events.append(event)
            groups[bucket][kind] += 1
            expected = next(unknown, None)
    assert i+1 == n and k == len(prior) and expected is None
assert len(events) == len(before['unclassified'])
with (out / 'expanded.csv').open('w', newline='') as f:
    writer = csv.DictWriter(f, fieldnames=all_rows[0].keys())
    writer.writeheader()
    writer.writerows(all_rows)
expanded = assess(out / 'expanded.csv', Win(identity['data']), Win(identity['vault']))
summary = dict(sha256=identity['sha256'], pid=pid, hashes=hashes, records=n, pid_events=sum(samples.values()),
               lifetime=lifecycle, original_rows=k, expanded_rows=len(all_rows), original_count=len(events),
               distinct_paths=len({e['path'] for e in events}), groups=groups,
               unmapped_user_stacks=sum('?' in e['stack'] for e in events),
               other_sets=Counter(e['operation'] for e in side),
               expanded_classes=expanded['boundaries'], payload_writes=expanded['payload_writes'],
               unchanged_unknown_list=before['unclassified'] == expanded['unclassified'])
for name, data in dict(summary=summary, modules=used, events=events, side=side,
                       transfers=transfers, expanded=expanded).items():
    (out / (name + '.json')).write_text(json.dumps(data, indent=2) + '\n')
print(json.dumps(summary, indent=2))

"""Inspect the original caller boundary on the matching archived x64 executable.

Requires Python 3.11+ and GNU objdump. This never approves a destination.
"""
import csv
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path, PureWindowsPath

if not __debug__:
    raise RuntimeError('Assertions required')
exe, evidence, out = map(Path, sys.argv[1:])
receipt = evidence / 'smoke-results/portable'
subject = json.loads((out / 'summary.json').read_text())
events = json.loads((out / 'events.json').read_text())
side = json.loads((out / 'side.json').read_text())
with exe.open('rb') as binary:
    assert hashlib.file_digest(binary, 'sha256').hexdigest() == subject['sha256'].lower()


def dump(*args):
    return subprocess.check_output(['objdump', *args, str(exe)], text=True, errors='replace')


headers = dump('-p')
base = int(re.search(r'ImageBase\s+([0-9a-f]+)', headers)[1], 16)
imports = dict((base+int(i,16), sym) for i, sym in
               re.findall(r'([\da-f]{8})\s+<none>\s+\w+\s+(\w+)', headers))


def instructions(start, stop):
    s = dump('-d', '-Mintel', '--start-address='+hex(start), '--stop-address='+hex(stop))
    return [line.strip() for line in s.splitlines() if re.match(r'^\s*[0-9a-f]+:', line)]


def site(rva):
    end = base + rva
    for length in (3, 5, 6):
        lines = instructions(end-length, end)
        if len(lines) == 1 and 'call ' in lines[0]:
            line = lines[0]
            direct = re.search(r'call\s+(0x[0-9a-f]+)', line)
            if direct:
                ptr = int(direct[1],16)
                lines += instructions(ptr, ptr+6)
            reference = re.search(r'#\s*(0x[0-9a-f]+)', lines[-1])
            if reference:
                lines += [imports.get(int(reference[1],16),'unmapped')]
            return lines
    return ['unresolved']


sites = {k:site(int(k.split('+')[1],16)) for k in sorted(set(
    e['group'].split(' / ')[1] for e in events + side)) if k != 'worker'}
registry = Counter()
with (receipt / 'process-events.csv').open(encoding='utf-8-sig', newline='') as stream:
    for row in csv.DictReader(stream):
        assert int(row['pid']) == subject['pid']
        if row['provider'] != 'Microsoft-Windows-Kernel-Registry':
            continue
        fields = json.loads(row['fields'])
        if str(fields.get('Status')) == '0':
            key = {'1':'create/open '+str(fields.get('Disposition')), '5':'set', '6':'delete'}.get(row['id'])
            if key:
                registry[key] += 1
modules = json.loads((out / 'modules.json').read_text())
outside = [k for k,v in modules.items() if k != 'nxmd.exe' and
           (v['company'] != 'Microsoft Corporation' or
            not PureWindowsPath(v['path']).is_relative_to('C:/Windows'))]
report = dict(return_sites=sites, etw_successes=registry, unexpected_modules=outside,
              casefold_paths=len({e['path'].casefold() for e in events}),
              tids={k:sorted({e['tid'] for e in events if e['group']==k}) for k in subject['groups']})
(out / 'callsites.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))

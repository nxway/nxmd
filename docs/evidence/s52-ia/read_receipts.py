"""Read the two extracted Actions receipts. Does not launch any product or observer.

This checks the recorded failure, preserving both gate outcomes. A matching
receipt is evidence for rejection. It does not confer destination compliance.
Usage: python read_receipts.py path/to/extracted/ia-native path/to/extracted/ia-footprint
"""
import csv
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path, PureWindowsPath as Win

from jsonschema import Draft202012Validator

native, capture = map(Path, sys.argv[1:])
portable = capture / 'smoke-results/portable'
snapshots = capture / 'snapshots'


def read(path):
    return json.loads(path.read_bytes())


def rows(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        yield from csv.DictReader(stream)


def digest(data):
    return hashlib.sha256(data).hexdigest()


validator = Draft202012Validator(read(Path(__file__).parent.parent / 's52/appearance-v1.schema.json'))
identity = read(portable / 'identity.json')
manifest = read(native / 'candidate.json')
assert manifest == read(snapshots / 'candidate.json')
assert manifest['commit'] == 'c9eaac8323d6b119ffbc38bed9f9a90eb582da69'
assert identity['sha256'].lower() == manifest['executable_sha256'] == (
    'fdc595f947a92d5f0723a17ef0ce2b24504fca5a38b6612c16e43a9036481fb7'
)
examples = {}
for path in ('wire/before', 'wire/after', 'import/import', 'import/draft'):
    data = (native / (path + '.json')).read_bytes()
    examples[path] = dict(sha256=digest(data), valid=validator.is_valid(json.loads(data)))
assert [j['valid'] for j in examples.values()] == [False, True, False, True]
original = read(native / 'wire/before.json')
after = read(native / 'wire/after.json')
draft = read(native / 'import/draft.json')
assert after['theme'] == 'dark'
assert original[3] == after['custom'] == read(native / 'import/import.json')[2] == draft['colors']
assert draft['colors']['canvas'] == '#123456'

q = read(snapshots / 'receipt.json')
assert q['qualified'] and q['finishUtc'] < identity['processStart']
assert q['csvRows'] == q['pmlCount'] == 57881
assert [r['count'] for r in q['destinations']] == [2, 2, 2] and q['registryWrites'] == 1
assert bytes.fromhex(identity['originalHex']) == b'controlled'
assert bytes.fromhex(identity['finalHex']) == b'controlledx'
pid = str(identity['targetPid'])
assert pid == '6740'
assert identity['error'] == 'Footprint destination verification failed'
supp = read(portable / 'settings-destinations.json')
assert supp['raw'] == supp['events'] == 449526 and supp['pid'] == pid
writes = list(rows(portable / 'monitor-writes.csv'))
assert len(writes) == 1087 and all(r['PID'] == pid for r in writes)
data, vault = Win(identity['data']), Win(identity['vault'])
prefs = data / 'settings.json'
export = vault / 'explicit.json'
incoming = vault / 'incoming.json'
note = vault / 'Trace.md'
stage = vault / ('.nxmd-save-' + digest(b'trace.md')) / 'editor'
ok = [r for r in writes if r['Result'] == 'SUCCESS']


def target(row):
    return Win(row['Detail'].partition('FileName: ')[2])


# Cross-check the original PID-filtered CSV against the independent full CSV
# extract. Follow the journal explicitly without editing the failed scorer.
details = []
for i, row in enumerate(ok):
    if not row['Operation'].startswith('SetRename') or target(row) not in {stage, prefs, export}:
        continue
    temp = Win(row['Path'])
    chain = [r['Operation'] for r in ok[:i] if Win(r['Path']) == temp]
    assert chain.index('WriteFile') < chain.index('FlushBuffersFile')
    assert temp.parent == (data if target(row) == prefs else vault)
    details.append([temp.name, str(target(row).relative_to(temp.parent))])
assert len(details) == 4
retained = supp['events_of_interest']
assert all(r['PID'] == pid and r['Result'] == 'SUCCESS' for r in retained)
renames = [r for r in retained if r['Operation'].startswith('SetRename')]
assert [target(r) for r in renames] == [note, prefs, export, prefs]
assert Win(renames[0]['Path']) == stage and renames[0]['Operation'] == 'SetRenameInformationEx'
assert renames[:1] == supp['unexpected']
assert [Win(r['Path']).name for r in renames[1:]] == [r[0] for r in details[1:]]
assert sum(r['Operation'] == 'ReadFile' and Win(r['Path']) == incoming for r in retained) == 7
assert not any(r['Operation'] == 'WriteFile' and Win(r['Path']) == incoming for r in ok)
assert not any(r['Operation'] == 'SetRenameInformationEx' for r in ok)
s = snapshots / 'portable'
for settings, theme in [('initial', 'export'), ('imported', 'import')]:
    first, second = read(s / (settings + '.json')), read(s / (theme + '.json'))
    assert validator.is_valid(first) and validator.is_valid(second)
    assert first['custom'] == second['colors'] and first['base'] == second['base']

gate = read(portable / 'destinations.json')
unknown = gate['unclassified']
assert len(unknown) == 483
operations = Counter(r['operation'] for r in unknown)
dispositions = Counter(r['Detail'].partition('Disposition: ')[2] for r in ok if r['Operation']=='RegCreateKey')
assert dispositions == {'REG_OPENED_EXISTING_KEY':316, 'REG_CREATED_NEW_KEY':32}
assert operations == dict(RegCreateKey=348, RegSetValue=130, RegDeleteValue=4, WriteFile=1)
assert len({r['path'].casefold() for r in unknown}) == 119
assert gate['payload_writes']['portable data'] == gate['payload_writes']['fixture vault'] == 24
assert [Win(r['path']) for r in unknown if r['operation']=='WriteFile'] == [Win(r'\Device\NamedPipe\srvsvc')]

# Complementary ETW evidence. PID counts do not identify calling modules.
etw = Counter()
for row in rows(portable / 'process-events.csv'):
    assert row['pid'] == pid
    etw[row['provider']] += 1
    if row['provider'].endswith('Registry') and row['id'] in {'1','5','6'}:
        payload = json.loads(row['fields'])
        if payload['Status'] == '0':
            etw['Registry'+row['id']+' disposition '+payload.get('Disposition','-')] += 1
assert etw['Registry1 disposition 1'] == 32 and etw['Registry1 disposition 2'] == 316
assert etw['Registry5 disposition -'] == 145 and etw['Registry6 disposition -'] == 4
print(json.dumps(dict(commit=manifest['commit'], exe=manifest['executable_sha256'],
    invalid_input_reproduction=examples, observer_qualified=True, destination_gate='FAIL',
    destination_compliance='UNVERIFIED', raw_rows=supp['raw'], supplemental_gate='FAIL',
    monitor_rows=len(writes), payload_writes=gate['payload_writes'], publications=details,
    journal_to_note=renames[0]['Operation'], unclassified=operations,
    key_dispositions=dispositions, etw=etw), indent=2))

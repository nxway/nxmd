"""Audit the sealed 48518380028 ETL after local decryption. Print aggregate findings only."""
import argparse
import collections
import csv
import hashlib
import json
import uuid
import xml.etree.ElementTree as ET
from pathlib import Path, PureWindowsPath
import dissect.etl
from dissect.etl import ETL

PROVIDERS = {'edd08927-9cc4-4e65-b970-c2560fb5c289': 'File', '70eb4f03-c1de-4f73-a051-33d13d5413bd': 'Registry'}
DIGEST = '49e7de257b1fc9971627cba588603f705e0f381a030db064233f9c18ef9d3056'
NATIVE_CSV = '6bc0b81c35e12ea42206af89b9a79411ddf1fe2b7293e85ad528f90723147358'
SIZES = {'win:UInt16': 2, 'win:UInt32': 4, 'win:UInt64': 8}

def schemas():
    schema = {}
    root = Path(dissect.etl.__file__).parent / 'manifests/xml'
    for guid, provider in PROVIDERS.items():
        doc = ET.parse(root / ('{' + guid + '}.xml'))
        defs = {t.get('tid'): [(i.get('name'), i.get('inType'), i.get('length')) for i in t] for t in doc.findall('.//{*}template')}
        for e in doc.findall('.//{*}event'):
            schema[provider, int(e.get('value')), int(e.get('version','0'))] = defs.get(e.get('template'), [])
    # Two events from the newer runner manifest share this field layout. The TDH export
    # supplies an independent field-for-field check of every such target-PID record.
    for event_id in (31, 32):
        schema['File', event_id, 1] = schema['File', 17, 1]
    return schema

def fields(raw, schema, pointer):
    data = {}
    pos = 0
    for name, kind, length in schema:
        if kind == 'win:UnicodeString':
            end = pos
            while end+1 < len(raw) and raw[end:end+2] != b'\x00\x00':
                end += 2
            assert end+2 <= len(raw)
            value = raw[pos:end].decode('utf-16le',errors='surrogatepass')
            pos = end+2
        elif kind == 'win:Binary':
            end = pos + data[length]
            assert end <= len(raw)
            value = raw[pos:end].hex()
            pos = end
        else:
            width = pointer if kind == 'win:Pointer' else SIZES[kind]
            assert pos+width <= len(raw)
            value = int.from_bytes(raw[pos:pos+width], 'little')
            pos += width
        data[name] = value
    return data

def decode(raw_path):
    schema = schemas()
    rows, unknown, headers = [], collections.Counter(), collections.Counter()
    with raw_path.open('rb') as f:
        etl = ETL(f)
        head = etl.logfile_header.header
        quality = dict(events_lost=head.EventsLost, buffers_lost=head.BufferLost, qpc_frequency=head.PerfFreq)
        for index, event in enumerate(etl):
            h = event.header
            headers[type(h).__name__] += 1
            if not hasattr(h.header, 'Id'):
                continue
            provider = PROVIDERS.get(str(uuid.UUID(bytes_le=h.provider_id.bytes)))
            if not provider:
                continue
            key = provider, h.header.Id, h.header.Version
            if key not in schema:
                unknown[key] += 1
            payload = fields(bytes(h.payload), schema.get(key, ()), 8 if h.is_64bit else 4)
            rows.append((h.header.TimeDelta, index, h.process_id, provider, key[1], payload))
    rows.sort()
    quality['record_header_counts'] = dict(headers)
    quality['unknown_manifest_events'] = [[*k, n] for k,n in sorted(unknown.items())]
    return rows, quality, schema

def validate_native(csv_path, pid, rows, schema):
    reference, decoded = collections.Counter(), collections.Counter()
    # Numeric formatting differs across TDH and the raw little-endian decoder.
    types = {(provider,event_id,name):kind for (provider,event_id,_),spec in schema.items() for name,kind,_ in spec}
    def signature(provider, event_id, fields):
        normalized = {}
        for name, value in fields.items():
            kind = types[provider,event_id,name]
            if kind in (*SIZES, 'win:Pointer'):
                value = int(str(value), 0)
            elif kind == 'win:Binary':
                value = (value or '').lower()
            normalized[name] = value
        return provider,event_id,json.dumps(normalized,sort_keys=True)
    with csv_path.open(encoding='utf-8-sig',newline='') as f:
        for record in csv.DictReader(f):
            assert int(record['pid']) == pid
            reference[signature(record['provider'].split('-')[-1], int(record['id']), json.loads(record['fields']))] += 1
    for _,_,owner,provider,event_id,f in rows:
        if owner == pid:
            decoded[signature(provider,event_id,f)] += 1
    assert reference == decoded
    return sum(decoded.values())

def file_destinations(rows,pid,identity):
    objects, keys, write_records, renames, deleted = {}, {}, [], [], []
    raw_names = collections.defaultdict(list)
    file_events = collections.Counter()
    for tick,_,owner,kind,ev,f in rows:
        if kind != 'File':
            continue
        file_events[ev] += 1
        obj, key = f.get('FileObject'), f.get('FileKey')
        if ev in (12,30):
            # A new object lifetime replaces any binding from its previous occupant.
            objects[obj] = f['FileName']
        if ev == 10:
            keys[key] = f['FileName']
            raw_names[key].append((tick,owner,f['FileName']))
        if ev == 16 and owner == pid:
            name = objects.get(obj) or keys.get(key)
            write_records.append(dict(tick=tick, obj=obj, key=key, name=name))
        if ev == 27 and owner == pid:
            renames.append((objects.get(obj) or keys.get(key), f['FilePath']))
        if ev == 26 and owner == pid:
            deleted.append(f['FilePath'])
        if ev == 27:
            objects[obj] = f['FilePath']
            keys[key] = f['FilePath']
        if ev == 11:
            keys.pop(key,None)
        if ev == 14:
            objects.pop(obj,None)
    # Anchor the scratch directory on an observed native path with the exact full note
    # suffix. No substring-only matching against arbitrary device or DOS namespaces.
    wanted=PureWindowsPath(identity['note'])
    sampled={PureWindowsPath(to) for _,to in renames if PureWindowsPath(to).parts[-len(wanted.parts[1:]):] == wanted.parts[1:]}
    note, = sampled
    vault=note.parent
    data=vault.parent/'trace-install'/'data'
    device=PureWindowsPath(*note.parts[:3])
    def classify(name):
        p=PureWindowsPath(name)
        if p==data or data in p.parents: return 'portable_data'
        if p==vault or vault in p.parents: return 'vault'
        if p in (device/'$Mft',device/'$LogFile'): return p.name
        return 'outside'
    categories, deferred = collections.Counter(), []
    for write in write_records:
        if write['name']:
            categories[classify(write['name'])]+=1
            continue
        # A later name is an observation, not an earlier contemporaneous name.
        # Inspect the following name-record and object's continuity without promoting
        # either first use into the set of preceding-name attributions.
        key,obj,tick=write['key'],write['obj'],write['tick']
        future=[rec for rec in raw_names[key] if rec[0]>tick]
        assert len(future)==1
        later,owner,name=future[0]
        between=[ev for t,_,_,kind,ev,f in rows if tick<t<later and kind=='File'
                 and (f.get('FileObject')==obj or f.get('FileKey')==key)]
        pair=[(t,ev) for t,_,_,kind,ev,f in rows if t>later and kind=='File' and f.get('FileKey')==key and f.get('FileObject')==obj]
        deferred.append(dict(name_provider_pid=owner,relative_destination=classify(name),delay_qpc_ticks=later-tick,
                             intervening_events=between,following_same_pair_event_count=len(pair)))
    return dict(preceding_name_write_counts=categories, requests=len(write_records), subsequent_name_observations=deferred,
                rename_pairs=collections.Counter(classify(a)+' -> '+classify(b) if a else 'unmapped' for a,b in renames),
                exact_note_rename_seen=any(PureWindowsPath(b)==note for _,b in renames),
                delete_destinations=collections.Counter(classify(x) for x in deleted),
                filename_create_events=file_events[10],filename_delete_events=file_events[11])

def registry_destinations(rows,pid):
    lookup, operations, unresolved = {}, [], []
    registry_rows=[row for row in rows if row[3]=='Registry']
    for tick,_,owner,_,ev,f in registry_rows:
        key=f.get('KeyObject')
        if ev in (1,2) and f.get('Status')==0 and key:
            sub=f.get('RelativeName','')
            base=f.get('BaseName') or lookup.get(f.get('BaseObject'))
            path=sub if sub.startswith('\\') else (base.rstrip('\\')+'\\'+sub if base else None)
            if path: lookup[key]=path
            else: lookup.pop(key,None)
        if owner==pid and ev in (3,5,6,11,15,16) and f.get('Status')==0:
            name=f.get('KeyName') or lookup.get(key)
            if name:
                operations.append(dict(event=ev,info_class=f.get('InfoClass'),key=name.replace('S-1-5-21-3844424287-2097225502-1594716964-500','<runner-SID>')))
            else:
                references=[r for r in registry_rows if r[5].get('BaseObject')==key or r[5].get('KeyObject')==key]
                # Describe the valid target lifetime. A closed older key reused at the
                # same memory address is not evidence for the current name.
                unresolved.append(dict(event=ev,value_kind='executable path' if f.get('ValueName','').endswith('nxmd.exe') else 'hexadecimal token',
                                       all_process_key_references=len(references),
                                       target_open_seen=any(r[2]==pid and r[4] in (1,2) and r[0]<=tick for r in references)))
        if ev==13:
            lookup.pop(key,None)
    return dict(absolute_key_records=operations,unresolved_key_records=unresolved)

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('decrypted_capture',type=Path)
    parser.add_argument('report',type=Path)
    args=parser.parse_args()
    directory=args.decrypted_capture
    raw=directory/'events.etl'; csv_path=directory/'process-events.csv'
    assert hashlib.sha256(raw.read_bytes()).hexdigest()==DIGEST
    assert hashlib.sha256(csv_path.read_bytes()).hexdigest()==NATIVE_CSV
    identity=json.loads((directory/'identity.json').read_text(encoding='utf-8-sig'))
    pid=identity['targetPid']
    rows,quality,schema=decode(raw)
    count=validate_native(csv_path,pid,rows,schema)
    result=dict(source_run=48518380028,target_pid=pid,raw_sha256=DIGEST,native_export_sha256=NATIVE_CSV,
        trace_quality=quality,all_process_providers=dict(collections.Counter(r[3] for r in rows)),
        target_providers=dict(collections.Counter(r[3] for r in rows if r[2]==pid)),target_native_rows_crosschecked=count,
        file=file_destinations(rows,pid,identity),registry=registry_destinations(rows,pid),
        qualification='UNQUALIFIED',product_verdict='No new product verdict. Historical observer analysis only.')
    args.report.write_text(json.dumps(result,indent=2)+'\n')
    print(f'{len(rows)} all-process records, {count} native target records cross-checked')
if __name__=='__main__': main()

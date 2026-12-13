"""Read-only, offline S5.2 review. No capture, product code or policy override."""
import csv
import gzip
import hashlib
import io
import json
import re
import struct
import sys
from collections import Counter, defaultdict
from pathlib import Path, PureWindowsPath as Win

if not __debug__:
    raise RuntimeError("Run without -O")

HERE = Path(__file__).resolve().parent
OLD = 'fdc595f947a92d5f0723a17ef0ce2b24504fca5a38b6612c16e43a9036481fb7'
NEW = 'bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
SOURCE = '20db44feb1e19282c353d400d381d921fbf3989d'
OBSERVER = 'aa0b10e936feea464348695f8a85a2dcafd2cb3dabd1d47d8a57e7594783b27b'
CASES = {'base': (NEW, 9028, 'default', 162, 0), 'old': (OLD, 6740, 'rejected', 1099, 483),
         'new': (NEW, 8556, 'settings', 1091, 476)}
LEDGER_HASH = '3b5ef632f1b05adaf78ede5c97c846e74d84bba39fe52265449f7364e442da58'
CHECKS_HASH = '68d967ce8d3a948740febe1dc60182daf7ae8da7d1184cc721c3cec99d7a3dfd'
PIPE = r'\Device\NamedPipe\srvsvc'


def dig(x):
    return hashlib.sha256(x if isinstance(x, bytes) else x.encode('utf-8')).hexdigest()


def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def csv_rows(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        yield from csv.DictReader(stream)


def pe(exe, expected):
    """Check caller instructions and PE32+ IAT references without loading Windows code."""
    b = exe.read_bytes()
    assert dig(b) == expected
    def unpack(fmt, offset):
        return struct.unpack_from('<' + fmt, b, offset)[0]
    h = unpack('I', 60)
    opt = h + 24
    assert b[h:h+4] == b'PE\x00\x00' and unpack('H', h+4) == 0x8664 and unpack('H', opt) == 0x20b
    sec = opt + unpack('H', h+20)
    sections = [struct.unpack_from('<III', b, sec+40*i+12) for i in range(unpack('H', h+6))]
    def off(addr):
        pos, = [fileoff + addr-rva for rva, size, fileoff in sections if rva <= addr < rva+size]
        return pos
    def cstring(addr):
        i = off(addr)
        return b[i:b.index(b'\0', i)].decode('ascii')
    desc = off(unpack('I', opt+120))
    imports = {}
    while unpack('I',desc+12):
        dll = cstring(unpack('I', desc+12))
        target = unpack('I',desc+16)
        p = off(unpack('I',desc) or target)
        while sym := unpack('Q',p):
            if sym < 2**63:
                imports[target] = (dll, cstring(sym+2))
            p += 8
            target += 8
        desc += 20
    def rel(end, opcode):
        pos = off(end)-4
        assert b[pos-len(opcode):pos] == opcode
        return end+unpack('i', pos)
    for end, slot in ((0x48c747, 0x18), (0x4b462f,0x60)):
        assert b[off(end)-3:off(end)] == bytes([255,80,slot])
    assert rel(0x4b490d,b'\xe8') == rel(0x4b3b9a,b'\xe8') == 0x48c6c0
    shell = imports[rel(0x4b449f,b'\xff\x15')]
    site = 0xcfd816 if expected == OLD else 0xcf7b36
    crt = imports[rel(rel(site,b'\xe8')+6,b'\xff\x25')]
    assert shell[1] == 'SHCreateItemFromParsingName' and crt[1] == 'exit'
    return {'4b449f': '!'.join(shell), '4b462f': 'COM slot 0x60', '48c747': 'COM slot 0x18',
            '4b490d and 4b3b9a': 'both call 48c6c0', format(site,'x'): '!'.join(crt)}


def reg_type(detail):
    m = re.match(r'Type: (REG_\w+), Length: (\d+(?:,\d{3})*)', detail)
    assert m
    return m[1], int(m[2].replace(',',''))


def action(op, detail):
    if op == 'RegCreateKey':
        return {'REG_OPENED_EXISTING_KEY':'open', 'REG_CREATED_NEW_KEY':'create'}[detail.split('Disposition: ')[1]]
    return {'RegSetValue':'set','RegDeleteValue':'delete','WriteFile':'write',
            'SetStorageReservedIdInformation':'metadata','SetPipeInformation':'configure'}[op]


def etw(path, pid, rows):
    """Compare registry sequence within each operation, using only fields present in ETW."""
    byop = defaultdict(list)
    providers = Counter()
    for r in csv_rows(path):
        assert int(r['pid']) == pid
        provider = r['provider'].split('-')[-1]
        providers[provider] += 1
        if provider == 'Registry' and r['id'] in ('1','5','6'):
            f = json.loads(r['fields'])
            if f['Status'] == '0':
                byop[r['id']].append(f)
    detail = Counter()
    for id_, op in (('1','RegCreateKey'),('5','RegSetValue'),('6','RegDeleteValue')):
        pm = [r for r in rows if r['Operation'] == op and r['Result']=='SUCCESS']
        for r, f in zip(pm, byop[id_], strict=True):
            dest = r['Path'].casefold().rstrip('\\')
            if id_ == '1':
                assert action(op, r['Detail']) == {'1':'create','2':'open'}[f['Disposition']]
                rel = f['RelativeName'].casefold().rstrip('\\')
                if not rel:
                    detail['no_relative_name'] += 1
                else:
                    if rel.startswith('\\registry\\user\\') and '_classes\\' in rel:
                        rel = 'hkcu\\software\\classes\\' + rel.split('_classes\\')[1]
                    assert dest == rel or dest.endswith('\\'+rel)
                    detail['nonempty_suffix_matched'] += 1
            else:
                assert dest.endswith('\\'+f['ValueName'].lstrip('\\').casefold())
                if id_ == '5':
                    assert reg_type(r['Detail']) == ({'1':'REG_SZ','3':'REG_BINARY','4':'REG_DWORD'}[f['Type']],int(f['DataSize']))
                    assert f['CapturedDataSize'] == f['PreviousDataCapturedSize'] == '0'
            detail[action(op, r['Detail'])] += 1
    return dict(provider_rows=providers, registry_matched=detail)


def verify_receipt(root, data, rows):
    p, s = root/'smoke-results/portable', root/'snapshots'
    ident, qual, observer = [read(f) for f in [p/'identity.json', s/'receipt.json', s/'observer.json']]
    assert read(s/'candidate.json')['commit'] == SOURCE
    assert ident['sha256'].lower() == NEW == read(s/'candidate.json')['executable_sha256']
    assert ident['targetPid'] == data['pid'] and ident['image'] == ident['executable']
    assert ident['monitorVersion'] == observer['version'] == '4.13'
    assert observer['status'] == 'Valid' and observer['sha256'].lower() == OBSERVER
    assert qual['qualified'] and not qual['productLaunched'] and qual['finishUtc'] < ident['processStart']
    assert qual['pmlCount'] == qual['csvRows'] > 0 and qual['writerStarts'] == qual['writerExits'] == 1
    assert [r['count'] for r in qual['destinations']] == [2,2,2] and qual['registryWrites'] == 1
    assert [Win(r['path']).name for r in qual['destinations']] == ['allowed.txt','Note.md','denied.txt']
    assert bytes.fromhex(ident['originalHex']) == b'controlled'
    assert bytes.fromhex(ident['finalHex']) == b'controlledx'
    hashes = {Win(i['file']).name:i['sha256'].lower() for i in read(s/'raw.json')
              if Win(i['file']).parent.name == 'footprint-raw'}
    assert all(hashes[k] == v for k,v in data['hashes'].items())
    for r, monitor in zip(rows,csv_rows(p/'monitor-writes.csv'),strict=True):
        assert all(r[k] == monitor[k] for k in ('PID','Operation','Path','Result','Detail'))
    result = dict(qualification_records=qual['csvRows'],writer_pid=qual['writer'],file_witnesses=[2,2,2],
                  registry_witnesses=1, **etw(p/'process-events.csv',data['pid'],rows))
    if data['pid'] == 8556:
        assert ident['monitorError'] == 'Footprint destination verification failed'
        witness = read(p/'settings-destinations.json')
        assert witness['events'] == witness['raw'] == data['records'] and witness['complete']
        assert witness['pid'] == '8556' and not witness['unexpected']
        assert witness['publications'] == ['stage note','backup','publish note','settings','export','settings']
        ordered = ['stage','backup','publish','initial','export']+['read']*7+['commit']
        inputs = {}
        for step, r in zip(ordered,witness['events_of_interest'],strict=True):
            assert r['PID'] == '8556' and r['Result'] == 'SUCCESS'
            if step == 'read':
                assert Win(r['Path']) == Win(ident['vault'])/'incoming.json' and r['Operation'] == 'ReadFile'
                m = re.match(r'Offset: ([\d,]+), Length: ([\d,]+)',r['Detail'])
                pos,size = [int(x.replace(',','')) for x in m.groups()]
                assert pos == sum(inputs.values()) and size > 0
                inputs[pos] = size
            else:
                assert r in rows and r['Operation'].startswith('SetRename')
        snapshots = s/'portable'
        initial, export, incoming, saved = [read(snapshots/(x+'.json')) for x in ('initial','export','import','imported')]
        assert sum(inputs.values()) == (snapshots/'import.json').stat().st_size
        for prefs, theme in [(initial,export),(saved,incoming)]:
            assert prefs['custom'] == theme['colors'] and prefs['theme'] == 'custom'
            assert len(prefs['custom']) == 61 and prefs['base'] == theme['base'] and prefs['version'] == theme['version'] == 1
        changes = {k:v for k,v in saved['custom'].items() if initial['custom'][k]!=v}
        assert changes == {'canvas':'#243728','selection_rgba':'#9370EC6A'}
        result.update(import_bytes=sum(inputs.values()),read_count=len(inputs),changed=changes,matching_roles=[61,61])
    else:
        assert not ident['monitorError']
    return result, read(p/'destinations.json'), Win(ident['data']), Win(ident['vault'])


def boundaries(rows,data,vault):
    """Independent decomposition of both transfer endpoints and the positive payload controls."""
    classes, payloads = Counter(), Counter()
    unknown, transfers = [], []
    written, flushed = set(), set()
    pubs = []
    journal = vault/('.nxmd-save-'+dig('trace.md'))
    note, stage, displaced = vault/'Trace.md', journal/'editor', journal/'displaced'
    settings, export = data/'settings.json', vault/'explicit.json'
    for r in rows:
        op, path, detail = r['Operation'], r['Path'], r['Detail']
        if r['Result'] != 'SUCCESS':
            classes['unsuccessful'] += 1
            continue
        paths = [path]
        file = Win(path)
        if op.startswith(('SetRename','SetLink','SetHardLink')):
            assert op.startswith('SetRename') and detail.count('FileName: ')==1
            dest = detail.split('FileName: ')[1]
            paths.append(dest)
            transfers.append([path,dest])
            to = Win(dest)
            if (file,to) in [(note,displaced),(stage,note)]:
                assert op == 'SetRenameInformationEx'
                pubs.append('backup' if file==note else 'publish')
            else:
                assert file in flushed and file.name.startswith('.tmp')
                assert file.parent == (vault if to == stage else to.parent)
                if to in (stage,settings,export):
                    pubs.append({stage:'stage',settings:'settings',export:'export'}[to])
                else:
                    assert to.name in ('session.json','draft.json')
                flushed.remove(file)
                written.remove(file)
        elif op == 'WriteFile':
            assert file not in (note,stage,displaced,settings,export,vault/'incoming.json')
            written.add(file)
        elif op == 'FlushBuffersFile' and file in written:
            flushed.add(file)
        for endpoint in paths:
            wp = Win(endpoint)
            if op == 'RegSetInfoKey' and detail == 'KeySetInformationClass: KeySetHandleTagsInformation, Length: 0':
                cls = 'registry handle tag'
            elif op == 'RegSetValue' and endpoint.casefold().startswith((
                  'hklm\\system\\currentcontrolset\\services\\bam\\state\\usersettings\\',
                  'hklm\\software\\microsoft\\windows nt\\currentversion\\notifications\\data\\')):
                cls = 'Windows registry activity'
            elif op == 'WriteFile' and endpoint.casefold() in ('c:\\$mft','c:\\$logfile'):
                cls = 'NTFS metadata'
            elif wp.is_absolute() and '..' not in wp.parts and wp.is_relative_to(data):
                cls = 'portable data'
            elif wp.is_absolute() and '..' not in wp.parts and wp.is_relative_to(vault):
                cls = 'fixture vault'
            else:
                cls = 'unclassified'
                assert len(paths) == 1
                unknown.append(r)
            classes[cls] += 1
            if op == 'WriteFile':
                payloads[cls] += 1
    assert payloads['portable data'] and payloads['fixture vault']
    return classes, payloads, unknown, transfers, pubs


def boundary(e, modules, old):
    """Infer an execution site from ordered frames. Do not use the submitted group as input."""
    stack = e['stack']
    names = []
    for frame in stack:
        mod, rva = frame.split('+')
        info = modules[mod]
        assert int(rva,16) < info['size'] and Win(info['path']).name.casefold() == mod
        if mod != 'nxmd.exe':
            assert info['company']=='Microsoft Corporation' and Win(info['path']).is_relative_to(Win('C:/Windows'))
        names.append(mod)
    assert names[:1]==['ntdll.dll'] and names[-2:]==['kernel32.dll','ntdll.dll']
    app = [x[9:] for x in stack if x.startswith('nxmd.exe+')]
    if not app:
        assert 'windows.storage.dll' in names and 'shcore.dll' in names
        label = 'worker_comdlg' if 'comdlg32.dll' in names else (
            'worker_explorer' if 'explorerframe.dll' in names else 'worker_storage')
    else:
        pos = names.index('nxmd.exe')
        assert names[pos:-2] == ['nxmd.exe']*len(app)
        outer = ['389e27','49fb66','a986c0' if old else 'a929e0']
        if app[0] == ('cfd816' if old else 'cf7b36'):
            assert len(app)==1
            assert list(dict.fromkeys(names[:pos]))==['ntdll.dll','kernelbase.dll','kernel32.dll','ucrtbase.dll']
            assert names[pos-1] == 'ucrtbase.dll'
            label = 'exit'
        elif app[0] == '4b449f':
            assert names[pos-1]=='windows.storage.dll' and 'urlmon.dll' in names
            assert app[1:]==['47bb22']+outer
            label = 'parse'
        else:
            assert names[pos-1]=='comdlg32.dll'
            branch = tuple(app[:-3])
            assert app[-3:]==outer
            label = {('4b462f','47bb22'):'set_folder',
                     ('48c747','4b490d','47bb22'):'show_save',
                     ('48c747','4b3b9a','47b4be'):'show_open'}[branch]
    op = e['operation']
    if op in ['SetPipeInformation','WriteFile']:
        assert e['path'] == PIPE and label == 'show_save'
        chain = ['rpcrt4.dll','srvcli.dll','ntshrui.dll','windows.storage.dll','explorerframe.dll','comdlg32.dll']
        assert [names.index(x) for x in chain] == sorted(names.index(x) for x in chain)
        assert e['detail'] == ('Offset: 0, Length: 160, Priority: Low' if op == 'WriteFile' else '')
    if op == 'SetStorageReservedIdInformation':
        assert 'thumbcache.dll' in names and e['detail']==''
        assert Win(e['path']).parts[-6:-1] == ('AppData','Local','Microsoft','Windows','Explorer')
        assert Win(e['path']).name in ('iconcache_idx.db','iconcache_16.db','iconcache_32.db')
    return label


def family(path):
    if path == PIPE:
        return 'srvsvc'
    if path.startswith('C:'):
        return 'iconcache'
    parts = path.rstrip('\\').lower().split('\\')
    for f in ('ZoneMap','RunMRU','MuiCache','BagMRU','Bags','ComDlg32','CIDSave','CIDOpen','NavPane',
              'AggregateResults','CLSID','DelegateFolders','Namespace'):
        if f.lower() in parts:
            return f
    return 'parents_or_other'


def review_event(e, tag, sequence, modules):
    label = boundary(e,modules,tag=='old')
    op, path, detail = e['operation'], e['path'], e['detail']
    effect, fam = action(op,detail), family(path)
    hive = path.split('\\')[0] if op.startswith('Reg') else 'device' if path==PIPE else 'profile'
    kind, length, shown = '', '', ''
    if effect == 'set':
        kind, length = reg_type(detail)
        if kind == 'REG_BINARY':
            shown = len(bytes.fromhex(detail.split('Data: ')[1])) if length else 0
            assert shown == min(length,16)
        if fam == 'ZoneMap':
            sub = path.split('\\')[-1]
            val = {'ProxyBypass':1, 'IntranetName':1,'UNCAsIntranet':1,'AutoDetect':0}[sub]
            assert detail == f'Type: REG_DWORD, Length: 4, Data: {val}'
        if fam == 'MuiCache':
            text = detail.split('Data: ')[1]
            assert text in ('Gallery','Gallery (%1 folder)','Details','Contacts','This PC','Libraries','Network')
            assert len(text.encode('utf-16le'))+2 == length
    if effect == 'delete':
        assert path.casefold().endswith('\\comdlg32\\cidsizemru\\0') and detail==''
    if effect == 'write':
        length = 160
    return dict(case=tag,ordinal=str(sequence),index=str(e['csv_index']),tid=str(e['tid']),boundary=label,
                hive=hive,family=fam,effect=effect,kind=kind,size=str(length),binary_visible=str(shown),
                path_sha256=dig(path),detail_sha256=dig(detail),stack_sha256=dig('\n'.join(e['stack'])))


def derive(repo, results, default, focused, oldexe, newexe):
    public = repo/'docs/evidence/s52-correction'
    evidence, allrows, paths = {}, [], {}
    for tag,(sha,pid,label,total,n) in CASES.items():
        d = results/tag
        data = read(d/'summary.json')
        assert data == read(public/(label+'-trace.json'))
        assert data['sha256'].lower() == sha and data['pid'] == pid
        assert [v[1] for v in data['lifetime']] == ['Process Start','Process Exit']
        rows = list(csv_rows(d/'expanded.csv'))
        assert len(rows)==total and all(int(r['PID'])==pid and r['Process Name']=='nxmd.exe' for r in rows)
        modules = read(d/'modules.json')
        result = evidence[tag] = dict(exe_sha256=sha, pid=pid, records=data['records'], pid_rows=data['pid_events'],
                                    original_rows=data['original_rows'],expanded_rows=total,receipt_digests=data['hashes'])
        reported = read(d/'expanded.json')
        if tag != 'old':
            check, prior, root, vault = verify_receipt(default if tag=='base' else focused,data,rows)
            assert prior==reported
            result.update(check)
        else:
            install = Win(modules['nxmd.exe']['path']).parent
            root, vault = install/'data', install.parent/'test-vault'
        classes,payloads,unknown,transfers,publications = boundaries(rows,root,vault)
        assert classes == reported['boundaries'] == data['expanded_classes']
        assert payloads == reported['payload_writes'] == data['payload_writes']
        assert transfers == read(d/'transfers.json') and len(unknown)==n
        assert publications == ['stage','backup','publish']+(['settings','export','settings'] if n else [])
        assert [dict(operation=r['Operation'],path=r['Path']) for r in unknown]==reported['unclassified']
        result.update(endpoints=classes,payloads=payloads,transfers=len(transfers),publications=publications)
        if not n:
            continue
        result.update(caller_checks=pe(oldexe if tag=='old' else newexe,sha))
        orig = public/(tag+'-occurrences.csv')
        events, side = read(d/'events.json'), read(d/'side.json')
        assert len(events)==n and len(side)==24
        assert Win(modules['nxmd.exe']['path']).parent == root.parent
        paths[tag] = {e['path'].casefold() for e in events}
        result.update(exact_paths=len({e['path'] for e in events}), folded_paths=len(paths[tag]),
                      ledger_sha256=dig(orig.read_bytes()),module_count=len(modules),
                      module_metadata_sha256=dig((d/'modules.json').read_bytes()))
        batch = []
        for i,(r,e,record) in enumerate(zip(unknown,events,csv_rows(orig),strict=True),1):
            assert [r[k] for k in ('Time of Day','Operation','Path','Detail')] == [e[k] for k in ('timestamp','operation','path','detail')]
            assert record['local_time']==e['timestamp'] and int(record['tid'])==e['tid']
            assert int(record['zero_based_csv_index'])==e['csv_index'] and int(record['occurrence'])==i
            assert record['destination_sha256_utf8']==dig(e['path'])
            assert record['operation']==e['operation']+(' '+e['detail'].split('Disposition: ')[1] if e['operation']=='RegCreateKey' else '')
            first = next(m for m in e['stack'] if not m.startswith(('kernelbase.dll+','ntdll.dll+')))
            assert record['first_component_after_ntdll_and_base']==first
            batch.append(review_event(e,tag,i,modules))
        batch += [review_event(e,tag,'S'+str(i),modules) for i,e in enumerate(side,1)]
        assert len(set(r['index'] for r in batch))==n+24
        assert all(data['lifetime'][0][0]<int(r['index'])<data['lifetime'][1][0] for r in batch)
        assert all(int(batch[i-1]['index'])<int(batch[i]['index']) for i in range(1,n))
        assert all( int(batch[0]['index'])<int(r['index'])<int(batch[n-3]['index'])
                    for r in batch if r['boundary'].startswith('worker_'))
        allrows += batch
    assert paths['old']==paths['new'] and len(paths['new'])==119
    return allrows,evidence


def encode(rows):
    out = io.StringIO()
    writer = csv.DictWriter(out,fieldnames=list(rows[0]),lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
    return out.getvalue().encode()


def view(r):
    """Proposed interpretation only. Called on the pinned observation set, never as a path filter."""
    edge, op, fam, hive = (r[x] for x in ('boundary','effect','family','hive'))
    if op == 'open':
        return 'existing_key'
    if fam == 'srvsvc':
        assert edge=='show_save' and hive=='device'
        assert r['path_sha256']==dig(PIPE)
        if op=='configure':
            return 'side_pipe_config'
        assert op=='write' and r['size']=='160'
        return 'ipc'
    if fam == 'iconcache':
        assert op=='metadata' and hive=='profile'
        return 'side_icon_metadata'
    assert op in ('set','delete','create')
    if edge=='exit':
        assert hive=='HKLM' and op=='set' and fam=='AggregateResults' and r['kind']=='REG_BINARY'
        return 'exit_aggregate'
    assert hive=='HKCU'
    if edge.startswith('worker_'):
        assert fam=='MuiCache' and op=='set' and r['kind']=='REG_SZ'
        return 'worker_cache'
    if edge=='parse':
        assert fam=='ZoneMap' and op=='set' and r['kind']=='REG_DWORD' and r['size']=='4'
        return 'zone_settings'
    assert edge in ('set_folder','show_save','show_open')
    if fam=='RunMRU':
        assert op=='create'
        return 'run_key'
    assert fam in ('BagMRU','Bags','ComDlg32','CIDSave','CIDOpen','NavPane','MuiCache')
    return 'direct_shell_state'


def count(rows):
    result = {}
    for tag in ('old','new'):
        scope = [r for r in rows if r['case']==tag]
        primary = [r for r in scope if not r['ordinal'].startswith('S')]
        assert len(primary)==CASES[tag][4] and len(scope)==len(primary)+24
        assert len({r['path_sha256'] for r in primary})==121
        def table(field):
            t=defaultdict(Counter)
            for r in primary:
                t[r[field]][r['effect']]+=1
            return dict(t)
        assert sorted(set(r['tid'] for r in primary if r['boundary'] in ('parse','set_folder','show_save','show_open')))==['1400' if tag=='old' else '8404']
        result[tag]=dict(primary=len(primary), effects=Counter(r['effect'] for r in primary),
                         by_hive=table('hive'), by_boundary=table('boundary'), by_family=table('family'),
                         interpretation=Counter(view(r) for r in primary),
                         outside_original_filter=Counter(view(r) for r in scope if r not in primary),
                         short_binary_previews=sum(int(r['binary_visible'])<int(r['size']) for r in primary if r['kind']=='REG_BINARY'))
    return result


def compare(actual, policy_input, evidence, reference):
    """Match only the reviewed corrective evidence. There is deliberately no authorization result."""
    if policy_input != evidence['new'] or policy_input.get('exe_sha256') != NEW:
        return 'hold: evidence'
    if len(actual)!=len(reference):
        return 'hold: count'
    for got, known in zip(actual,reference):
        if got.keys()!=known.keys():
            return 'hold: fields'
        for key in known:
            if got[key]!=known[key]:
                return 'hold: '+key
        view(got)
    return 'reviewed; owner decision required'


def negatives(rows,evidence):
    target = [r for r in rows if r['case']=='new']
    doc = evidence['new']
    result = {}
    def check(label, observed=target, control=doc):
        reason = compare(observed,control,evidence,target)
        assert reason.startswith('hold:'), label
        result[label] = reason
    def changed(label, category, **fields):
        i = next(i for i,r in enumerate(target) if view(r)==category and (category!='direct_shell_state' or r['effect']=='set'))
        edit = dict(target[i],**fields)
        check(label,target[:i]+[edit]+target[i+1:])
    assert compare(target,doc,evidence,target)=='reviewed; owner decision required'
    check('rejected build',control=dict(doc,exe_sha256=OLD))
    check('other process',control=dict(doc,pid=9028))
    check('different recording',control=dict(doc,receipt_digests={'fixture.csv':dig('other')}))
    check('preflight missing registry witness',control=dict(doc,registry_witnesses=0))
    check('no vault writes',control=dict(doc,payloads={'portable data':24}))
    check('no second settings publication',control=dict(doc,publications=doc['publications'][:-1]))
    check('missing side observation',target[:-1])
    check('extra row',target+[target[0]])
    check('duplicate replaces missing',target[:1]+target[:1]+target[2:])
    check('reorder',target[1:2]+target[:1]+target[2:])
    changed('new key disguised as open','existing_key',effect='create')
    changed('same shell caller writes application preferences','direct_shell_state',
            path_sha256=dig(r'HKCU\Software\NXMD\settings'))
    changed('same registry family new value','direct_shell_state',
            path_sha256=dig(r'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ComDlg32\NXMD'))
    changed('same value via unreviewed Windows stack','direct_shell_state',
            stack_sha256=dig('ntdll.dll+162e44\nkernelbase.dll+1ac6a\nnxmd.exe+1'))
    changed('unmapped worker frame','worker_cache',stack_sha256=dig('?'))
    changed('application data in resource cache','worker_cache',detail_sha256=dig('Type: REG_SZ, Length: 18, Data: settings'))
    changed('worker claims direct caller','worker_cache',boundary='show_save')
    changed('changed zone setting','zone_settings',detail_sha256=dig('Type: REG_DWORD, Length: 4, Data: 0'))
    changed('RunMRU value set','run_key',effect='set')
    changed('other pipe','ipc',path_sha256=dig(r'\Device\NamedPipe\other'))
    changed('larger IPC','ipc',size='161')
    changed('TIP value outside teardown','exit_aggregate',boundary='show_save')
    changed('different TIP binary length','exit_aggregate',size='2568')
    changed('profile payload disguised as icon metadata','side_icon_metadata',effect='write')
    changed('different pipe configuration','side_pipe_config',detail_sha256=dig('other'))
    # Exercise endpoint checks independently of the sealed record comparison.
    data, vault = Win('C:/fixture/data'), Win('C:/fixture/vault')
    def fake(op,path,detail=''):
        return dict(Operation=op,Path=str(path),Detail=detail,Result='SUCCESS')
    ok = [fake('WriteFile',data/'log'),fake('WriteFile',vault/'note')]
    def check_bad(label, trial):
        try:
            boundaries(trial,data,vault)
        except AssertionError:
            result[label] = 'hold: endpoint or positive payload'
        else:
            raise AssertionError(label)
    tmp = vault/'.tmpX'
    staged = ok + [fake('WriteFile',tmp),fake('FlushBuffersFile',tmp)]
    assert not boundaries(staged+[fake('SetRenameInformationEx',tmp,'FileName: '+str(vault/'explicit.json'))],data,vault)[2]
    for label,op,detail in [
        ('outbound extended rename','SetRenameInformationEx',r'FileName: C:\elsewhere\session.json'),
        ('missing endpoint','SetRenameInformationEx',''),
        ('ambiguous endpoint','SetRenameInformationEx','FileName: x FileName: y'),
        ('hard link from staged file','SetHardLinkInformationEx','FileName: '+str(vault/'explicit.json'))]:
        check_bad(label,staged+[fake(op,tmp,detail)])
    check_bad('missing positive portable write',ok[1:])
    check_bad('missing positive vault write',ok[:1])
    return result


def prefix_counterexample():
    """Equal previews do not show whether a truncated payload contains application data."""
    first = bytes(range(16))
    a = first + bytes(2504)
    b = first + b'private!' + bytes(2496)
    def observed(value):
        return len(value), value[:16]
    assert a != b and observed(a)==observed(b)
    print('Synthetic limit reproduced: distinct 2520-byte values have identical 16-byte previews.')


def check_public(repo, rows, evidence):
    root = repo/'docs/evidence/s52-correction'
    for tag in ('old','new'):
        ledger = root/(tag+'-occurrences.csv')
        assert dig(ledger.read_bytes())==evidence[tag]['ledger_sha256']
        records = [r for r in rows if r['case']==tag and r['ordinal'].isdigit()]
        for r, entry in zip(records,csv_rows(ledger),strict=True):
            assert [r['index'],r['ordinal'],r['tid'],r['path_sha256']]==[
                entry[k] for k in ('zero_based_csv_index','occurrence','tid','destination_sha256_utf8')]
            op, _, disposition = entry['operation'].partition(' ')
            assert r['effect']==action(op,'Disposition: '+disposition)
    print('Public source ledgers matched all primary occurrences.')


def main():
    raw = gzip.decompress((HERE/'rows.csv.gz').read_bytes())
    summary = (HERE/'results.json').read_bytes()
    assert dig(raw)==LEDGER_HASH and dig(summary)==CHECKS_HASH
    rows = list(csv.DictReader(io.StringIO(raw.decode())))
    report = json.loads(summary)
    evidence = report['evidence']
    assert count(rows)==report['counts']
    assert negatives(rows,evidence)==report['rejected_counterexamples']
    print('Public replay matched 483 + 476 observations and 24 + 24 supplemental operations.')
    print('Rejected counterexamples:',len(report['rejected_counterexamples']))
    print('Default PASS for captured interval. Extended destination assertion FAIL. Compliance UNVERIFIED.')
    prefix_counterexample()
    if len(sys.argv)==3 and sys.argv[1]=='--ledger':
        check_public(Path(sys.argv[2]),rows,evidence)
    elif len(sys.argv)>1:
        if len(sys.argv)!=8 or sys.argv[1]!='--derive':
            raise SystemExit('Usage: review.py [--ledger REPO | --derive REPO RESULTS DEFAULT FOCUSED OLD_EXE NEW_EXE]')
        actual, checks = derive(*map(Path,sys.argv[2:]))
        assert encode(actual)==raw and checks==evidence
        print('Private derived inputs, PE callers, PID receipts and public ledgers matched.')


if __name__=='__main__':
    main()

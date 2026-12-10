"""Score a single decrypted synthetic validation capture. Output is private evidence."""
from collections import Counter, defaultdict
from pathlib import Path, PureWindowsPath
import argparse
import hashlib
import json
import re
import uuid
import xml.etree.ElementTree as ET

import dissect.etl
from irp_identity import WriteLifetimes
from product_policy import check_product, file_policy, registry_policy, request_completions
from dissect.etl import ETL
from dissect.etl.utils import FileIoGuid, ProcessGuid, RegistryGuid

PROVIDERS = {'edd08927-9cc4-4e65-b970-c2560fb5c289':'File',
             '70eb4f03-c1de-4f73-a051-33d13d5413bd':'Registry'}
FILE_MUTATIONS = {16,17,18,19,21,23,26,27,28,29,31,33}
FILE_READS = {10,11,12,13,14,15,20,22,24,25,30,32,34}
REG_MUTATIONS = {1,3,5,6,11,12,15}
REG_READS = {2,4,7,8,9,10,13,14}
REG_CLASSIC = {1:10,3:12,5:14,6:15,11:20,12:21,15:28}
def num(v):
    return int(str(v), 0)

def full_key(s):
    return s if str(s).casefold().startswith('\\registry\\') else None

def canonical(s, identity):
    if not s:
        return None
    s = str(s).replace('/','\\').casefold()
    dev = identity['device'].casefold().rstrip('\\')
    if s == dev or s.startswith(dev+'\\'):
        s = identity['drive'].casefold()+s[len(dev):]
    for prefix in ('\\??\\', '\\\\?\\'):
        if s.startswith(prefix):
            s = s[len(prefix):]
            break
    p=PureWindowsPath(s)
    if not p.is_absolute() or '..' in p.parts or p.drive.casefold()!=identity['drive'].casefold():
        return None
    return str(p)

def file_class(s, identity):
    dst=canonical(s,identity)
    if not dst:
        return 'unmapped'
    root=PureWindowsPath(identity['root'].casefold())
    path=PureWindowsPath(dst)
    for name in ('portable-data','vault','prohibited'):
        folder=root/name
        if folder==path or folder in path.parents:
            return name
    if path in {PureWindowsPath(identity['drive']+'/')/f for f in ('$Mft','$LogFile')}:
        return 'ntfs-metadata'
    return 'outside'

def raw_trace(path, kernel):
    records, classic, counts = Counter(), [], Counter()
    schema_dir = Path(dissect.etl.__file__).parent/'manifests/xml'
    schemas={}
    for guid in (FileIoGuid, RegistryGuid):
        doc=ET.parse(schema_dir/('{'+str(guid)+'}.xml'))
        template={t.get('tid'):[(i.get('name'),i.get('inType')) for i in t] for t in doc.findall('.//{*}template')}
        for e in doc.findall('.//{*}event'):
            schemas[guid,int(e.get('value')),int(e.get('version','0'))]=template.get(e.get('template'),[])
    with path.open('rb') as src:
        etl=ETL(src)
        hdr=etl.logfile_header.header
        quality={'eventsLost':hdr.EventsLost,'buffersLost':hdr.BufferLost,'frequency':hdr.PerfFreq,
                 'buffersWritten':etl.logfile_header.buffers_written}
        for e in etl:
            h=e.header
            if not kernel:
                if hasattr(h.header,'Id'):
                    kind=PROVIDERS.get(str(uuid.UUID(bytes_le=h.provider_id.bytes)))
                    if kind:
                        records[kind,h.header.Id,h.process_id,h.header.ThreadId]+=1
                continue
            if not hasattr(h,'opcode'):
                continue
            guid=h.provider_id
            if guid not in (FileIoGuid,RegistryGuid,ProcessGuid):
                continue
            op=h.opcode
            kind={FileIoGuid:'KF',RegistryGuid:'KR',ProcessGuid:'KP'}[guid]
            counts[kind+str(op)]+=1
            # Keep all documented file-operation schemas for bracketing the write lifetime.
            if kind=='KR' and op not in range(10,30): continue
            if kind=='KP' and op not in (1,2): continue
            data=bytes(h.payload); ptr=8 if h.is_64bit else 4
            if kind=='KP':
                # Process_TypeGroup1 v2+ begins with UniqueProcessKey then ProcessId.
                if h.version < 2: continue
                values={'ProcessId':int.from_bytes(data[ptr:ptr+4],'little')}
            else:
                sch=schemas.get((guid,op,h.version),[])
                values={}; offset=0
                for field,typ in sch:
                    if typ=='win:WString':
                        end=offset
                        while end+1<len(data) and data[end:end+2]!=b'\0\0': end+=2
                        if end+2>len(data): raise ValueError('incomplete classic string')
                        values[field]=data[offset:end].decode('utf-16le',errors='surrogatepass')
                        offset=end+2
                    else:
                        width={'win:UInt32':4,'win:Pointer':ptr,'win:SInt64':8,'win:UInt64':8}[typ]
                        if offset+width>len(data): raise ValueError('incomplete classic field')
                        values[field]=int.from_bytes(data[offset:offset+width],'little');offset+=width
            classic.append((etl.get_filetime_for_event(h.time_delta),kind,op,getattr(h,'process_id',None),
                            getattr(h,'thread_id',None),values))
    return quality,records,classic,counts

def registry_lookup(manifest, classic, time, tid, pid, ev, fields, body):
    direct=full_key(fields.get('KeyName')) or full_key(body)
    if direct:
        return direct,'manifest'
    matches=[]
    for stamp,status,leaf,base in classic.get((pid,tid,REG_CLASSIC[ev]),[]):
        if abs(stamp-time)>10000 or status!=num(fields['Status']): continue
        if ev in (5,6) and leaf.casefold()!=fields.get('ValueName','').casefold(): continue
        matches.append((stamp,base))
    # More than one peer consistent with the join, or a peer consistent with two native
    # operations, cannot supply a missing name. No extrapolation across KCB retirement.
    if len(matches)==1 and matches[0][1]:
        stamp,base=matches[0]
        siblings=[x for x in manifest if abs(x-stamp)<=10000]
        if len(siblings)==1:
            return base,'classic-correlated'
    return None,'unmapped'

def assess(d):
    identity=json.loads((d/'identity.json').read_text(encoding='utf-8-sig'))
    errors=[]
    def gate(ok, reason):
        if not ok: errors.append(reason)
    gate(identity.get('state')=='decoded' and identity.get('kernelStop')==0 and identity.get('manifestStop')==0,'capture/stop/decode incomplete')
    cases={case['pid']:case for case in identity['cases']}
    is_product=identity.get('kind')=='product'
    has_witnesses=identity.get('kind') in ('product','synthetic')
    if is_product:
        gate(len(cases)==1 and next(iter(cases.values()))['mode']=='product','product fixture identity')
    else:
        gate(len(cases)==3 and {c['mode'] for c in cases.values()}=={'allowed','file-denied','reg-denied'},'fixture cases incomplete')
    kernel,_,classic,counts=raw_trace(d/'kernel.etl',True)
    manifest,raw_counts,_,_=raw_trace(d/'manifest.etl',False)
    for q in (kernel,manifest):
        gate(q['eventsLost']==q['buffersLost']==0 and q['buffersWritten']>0,'raw log loss or no buffers')
    stop=(d/'kernel-stop.txt').read_text(encoding='utf-8-sig').strip()
    gate(bool(re.fullmatch(r'stop=0 eventsLost=0 logBuffersLost=0 realtimeBuffersLost=0 buffersWritten=[1-9]\d*',stop)),'kernel stop/real-time loss counters')
    rows=[]; decoded=Counter()
    for line in (d/'manifest-all.jsonl').open(encoding='utf-8-sig'):
        r=json.loads(line);f=r['f']
        for field in ('FileObject','FileKey','KeyObject','BaseObject','Irp'):
            if field in f: f[field]=num(f[field])
        rows.append((r['time'],r['kind'],r['id'],r['pid'],r['tid'],f))
        decoded[r['kind'],r['id'],r['pid'],r['tid']]+=1
    gate(raw_counts==decoded,'raw vs TDH provider/event/PID/TID counts differ')
    gate(counts['KF36']>0 and counts['KR24']+counts['KR25']>0,'file/registry rundown missing')
    rows.sort(key=lambda r:r[0]); classic.sort(key=lambda r:r[0])
    witnesses=defaultdict(set)
    def observe(phase,t,kind):
        w=identity[phase]
        begin=min(c['startFiletime'] for c in cases.values())
        end=max(c['exitFiletime'] for c in cases.values())
        if ((phase=='pre' and t<begin) or (phase=='post' and t>end)) and w['before']-10000<=t<=w['after']+10000:
            witnesses[phase].add(kind)
    procs=defaultdict(list); reg_peers=defaultdict(list); reg_siblings=defaultdict(list)
    kcb={}; kernel_tail=False
    classic_registry_witnesses=[r for r in classic if r[1:3]==('KR',14) and r[3]==identity['pid'] and r[5].get('Status')==0]
    for t,kind,ev,pid,tid,f in classic:
        if kind=='KP': procs[f['ProcessId'],ev].append(t)
        if kind=='KF' and ev==64 and canonical(f.get('OpenPath'),identity)==canonical(identity['tailPath'],identity):
            kernel_tail=t>=max(c['exitFiletime'] for c in cases.values())
        if has_witnesses and kind=='KF' and ev==64 and pid==identity['pid']:
            for phase in ('pre','post'):
                if canonical(f.get('OpenPath'),identity)==canonical(identity[phase]['path'],identity):
                    observe(phase,t,'classic-file')
        if kind!='KR': continue
        handle=f.get('KeyHandle');name=f.get('KeyName','')
        if ev in (22,24,25) and handle:
            kcb[handle]=full_key(name)
        if ev==23: kcb.pop(handle,None)
        if pid in cases and ev in REG_CLASSIC.values():
            reg_peers[pid,tid,ev].append((t,f.get('Status'),name,kcb.get(handle)))
    for t,kind,ev,pid,tid,f in rows:
        if kind=='Registry' and pid in cases and ev in REG_MUTATIONS:
            reg_siblings[pid,tid,ev,f.get('ValueName','').casefold()].append(t)
    gate(kernel_tail,'classic trace lacks post-exit tail witness')
    objects={}; keys={}; named_classic={}; body={}; manifest_tail=False
    completions=request_completions(rows,set(cases))
    reports={p:[] for p in cases}; failures=Counter(); allowed_read=False
    expected_registry='\\Registry\\User\\'+identity['sid']+'\\'+identity['registrySubkey']
    # Stronger evidence takes precedence over a supplement. Explicitly conflicting
    # absolute names are recorded as unresolved before classification.
    merged=sorted(classic+rows,key=lambda r:r[0])
    lifetimes=WriteLifetimes(merged,identity['device'])
    bound_writes=0
    for t,kind,ev,pid,tid,f in merged:
        if kind=='KF':
            ref=f.get('FileObject')
            if ev in (0,32,36) and ref: named_classic[ref]=f.get('FileName')
            if ev==35: named_classic.pop(ref,None)
            continue
        if kind=='File':
            obj=f.get('FileObject'); key=f.get('FileKey')
            if ev in (12,30) and obj: objects[obj]=f.get('FileName')
            if ev==10 and key: keys[key]=f.get('FileName')
            if ev==11: keys.pop(key,None);named_classic.pop(key,None)
            if ev==14: objects.pop(obj,None)
            main=objects.get(obj); kn=keys.get(key); ck=named_classic.get(key)
            cands={canonical(x,identity) or x.casefold() for x in (main,kn,ck) if x}
            src=(main or kn or ck) if len(cands)==1 else None
            if pid in cases and ev==16 and not cands:
                src=lifetimes.resolve(t,pid,tid,f)
                if src: bound_writes+=1
            if has_witnesses and pid==identity['pid'] and ev==16:
                for phase in ('pre','post'):
                    if canonical(src,identity)==canonical(identity[phase]['path'],identity) and num(f['IOSize'])==len(identity[phase]['token']):
                        observe(phase,t,'manifest-file')
            if pid==identity['pid'] and ev==16 and canonical(src,identity)==canonical(identity['tailPath'],identity):
                manifest_tail=t>=max(c['exitFiletime'] for c in cases.values())
            if pid in cases:
                gate(ev in FILE_MUTATIONS|FILE_READS,'unknown target file event '+str(ev))
                create=ev in (12,30) and num(f['CreateOptions'])>>24 in (0,2,3,4,5)
                if ev in FILE_MUTATIONS or create:
                    dest=f.get('FilePath') if ev in (26,27,28) else None
                    paths=[src]+([dest] if ev in (26,27,28) else [])
                    record={'family':'file','event':ev,'destinations':paths,'policy':[file_class(p,identity) for p in paths]}
                    completion=completions.get(id(f))
                    gate(completion is not None,'missing IRP completion for file event '+str(ev))
                    status,extent,endpoints=completion if completion else (None,0,[])
                    information=num(f.get('InfoClass','0'))
                    required=(27 if ev in (19,29) or (ev==17 and information in (10,56,65,66))
                              else 28 if ev==17 and information in (11,57,72,73)
                              else 26 if ev==18 or (ev==17 and information in (13,64)) else None)
                    if required:
                        gate(len(endpoints)==1 and endpoints[0][0]==required and bool(endpoints[0][1]),
                             'missing, ambiguous or reused namespace endpoint')
                        paths.extend(name for _,name in endpoints)
                    record.update(destinations=paths,policy=[file_policy(p,ev,identity,canonical) if is_product else file_class(p,identity) for p in paths],
                                  status=status,bytesCompleted=extent,bytesRequested=num(f.get('IOSize',0)))

                    reports[pid].append(record)
            if ev==27:
                if obj: objects[obj]=f.get('FilePath')
                if key: keys[key]=f.get('FilePath'); named_classic.pop(key,None)
        if kind!='Registry': continue
        ref=f.get('KeyObject')
        if ev in (1,2) and num(f['Status'])==0 and ref:
            rel=f.get('RelativeName',''); base=full_key(f.get('BaseName')) or body.get(f.get('BaseObject'))
            path=full_key(rel) or (base.rstrip('\\')+'\\'+rel if base and not rel.startswith('\\') else None)
            body[ref]=path
        if has_witnesses and pid==identity['pid'] and ev==5 and num(f['Status'])==0:
            phase=f.get('ValueName','')
            actual=full_key(f.get('KeyName')) or full_key(body.get(ref))
            if phase in ('pre','post') and actual and actual.casefold()==expected_registry.casefold():
                observe(phase,t,'manifest-registry')
                # Match the same thread, successful set and value in the classic provider.
                for ts,cl_kind,cl_ev,cl_pid,cl_tid,cl_f in classic_registry_witnesses:
                    if cl_pid==pid and cl_tid==tid and abs(ts-t)<=10000 and cl_f.get('KeyName','').casefold()==phase:
                        observe(phase,ts,'classic-registry')
        if pid in cases:
            gate(ev in REG_MUTATIONS|REG_READS,'unknown target registry event '+str(ev))
            if ev==7 and cases[pid]['mode']=='allowed' and f.get('ValueName','').casefold()=='allowedreadonly':
                resolved=full_key(f.get('KeyName')) or full_key(body.get(ref))
                if resolved and resolved.casefold()==expected_registry.casefold() and num(f['Status'])==0:
                    allowed_read=True
            if ev in REG_MUTATIONS:
                leaf=f.get('ValueName','')
                siblings=reg_siblings[pid,tid,ev,leaf.casefold()]
                current=body.get(ref)
                if ev==1:
                    rel=f.get('RelativeName','')
                    parent=full_key(f.get('BaseName')) or body.get(f.get('BaseObject'))
                    current=full_key(rel) or (parent.rstrip('\\')+'\\'+rel if parent and not rel.startswith('\\') else None)
                base,source=registry_lookup(siblings,reg_peers,t,tid,pid,ev,f,current)
                expected='\\Registry\\User\\'+identity['sid']+'\\'+identity['registrySubkey']
                policy='fixture-prohibited' if base and base.casefold()==expected.casefold() else ('outside' if base else 'unmapped')
                if policy=='outside' and ev==11 and num(f.get('InfoClass',0))==5: policy='windows-handle-tag'
                bam=r'\\registry\\machine\\system\\(?:currentcontrolset|controlset\d+)\\services\\bam\\(?:state\\)?usersettings\\'+re.escape(identity['sid'])
                if policy=='outside' and ev==5 and re.fullmatch(bam,base,re.I) and canonical(leaf,identity)==canonical(identity['exe'],identity):
                    policy='windows-bam'
                if is_product: policy=registry_policy(base,ev,f,identity)
                reports[pid].append({'family':'reg','event':ev,'base':base,'value':leaf,'status':num(f['Status']),'source':source,'policy':[policy]})
        if ev==13: body.pop(ref,None)
    gate(manifest_tail,'manifest lacks post-exit harness WriteFile')
    if has_witnesses:
        for phase in ('pre','post'):
            gate(witnesses[phase]=={'classic-file','manifest-file','manifest-registry','classic-registry'},'missing '+phase+' file or registry witness')
    if not is_product:
        gate(allowed_read,'allowed registry read control not attributed by full key and value')

    decisions={}
    product_failures=check_product(cases,reports,procs,identity,canonical,gate) if is_product else []
    for pid,c in cases.items():
        if is_product: continue
        name=c['mode'];marker=c['marker'].encode('ascii').hex()
        gate(c['code']==0 and c['finalHex'].lower()==marker,'independent durable bytes '+name)
        gate(len(procs[pid,1])==len(procs[pid,2])==1 and procs[pid,1][0]<procs[pid,2][0], 'classic process birth/exit '+name)
        rs=reports[pid]
        policies=[p for r in rs for p in r['policy']]
        decisions[name]='DENY' if any(p in ('prohibited','fixture-prohibited','outside','unmapped') for p in policies) else 'ALLOW'
        gate(decisions[name]==('ALLOW' if name=='allowed' else 'DENY'),'incorrect portable policy verdict '+name)
        for r in rs:
            for policy in r['policy']:
                if policy in ('unmapped','outside') or (policy=='prohibited' and name!='file-denied') or (policy=='fixture-prohibited' and name!='reg-denied'):
                    failures[(name,r['family'],r['event'],policy)]+=1
        for field in ('scratch','erase'):
            gate(any(r['family']=='file' and r['event']==16 and canonical(r['destinations'][0],identity)==canonical(c[field],identity) for r in rs),'missing observed byte write '+name+' '+field)
        def pair(ev):
            return [(canonical(r['destinations'][0],identity),canonical(r['destinations'][1],identity)) for r in rs if r['family']=='file' and r['event']==ev]
        gate((canonical(c['scratch'],identity),canonical(c['final'],identity)) in pair(27),'missing exact rename endpoints '+name)
        gate(any(b==canonical(c['erase'],identity) for a,b in pair(26)),'missing exact delete '+name)
        if name=='reg-denied':
            gate(c.get('registryHex','').lower()==marker,'independent registry marker bytes')
            found={(r['event'],r['value'].casefold()) for r in rs if r['family']=='reg' and r['policy']==['fixture-prohibited'] and r['status']==0}
            gate({(5,'qualificationmarker'),(5,'deleteme'),(6,'deleteme')}<=found,'missing exact prohibited registry set/delete evidence')
    gate(not failures,'unmapped or unexpected mutation destinations')
    return {'verdict':'UNQUALIFIED' if errors else 'QUALIFIED','errors':errors,'failures':[(list(k),v) for k,v in failures.items()],
            'kernel':kernel,'manifest':manifest,'classicKinds':dict(counts),'rawManifestRecords':sum(raw_counts.values()),
            'lifetimeBoundWrites':bound_writes,'fixturePolicyDecisions':decisions,'productFailures':product_failures,'witnesses':{k:sorted(v) for k,v in witnesses.items()},
            'machine':identity['machine'],'controllerSha':identity['controllerSha'],'helperSha':identity['exeSha'],'sourceRun':identity['run'],'sourceSHA':identity['head'],'cases':reports,
            'sha256':{p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in d.iterdir() if p.is_file()}}

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('capture',type=Path);parser.add_argument('report',type=Path)
    args=parser.parse_args()
    try:
        result=assess(args.capture)
    except Exception as e:
        result={'verdict':'UNQUALIFIED','errorType':type(e).__name__,'error':str(e)}
    args.report.write_text(json.dumps(result,indent=2)+'\n')
    print(result['verdict'])
    raise SystemExit(0 if result['verdict']=='QUALIFIED' else 1)

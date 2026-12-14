"""Reconcile Process Monitor 4.13 PML v9 with the full native CSV, then apply portable policy."""
import collections, csv, hashlib, json, mmap, re, struct, sys
from pathlib import Path, PureWindowsPath
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"scripts"/"footprint"))
from destinations import assess, classify

def utc_filetime(x):
    sec, frac = divmod(x,10_000_000)
    from datetime import datetime, timezone
    return datetime.fromtimestamp(sec-11644473600,tz=timezone.utc).strftime('%Y-%m-%dT%H:%M:%S.')+str(frac).zfill(7)+'Z'

def seconds(day):
    x=re.fullmatch(r'(\d+):(\d+):(\d+)[.](\d{7}) (AM|PM)',day)
    a,b,c,d,e=x.groups()
    return ((int(a)%12+12*(e=='PM'))*3600+int(b)*60+int(c))*10_000_000+int(d)

def write(row):
    # Union of the default predicate and the prior standalone analyzer.
    op,detail=row['Operation'],row['Detail']
    return (re.match(r'^(WriteFile|Set.*File|Set.*Volume|SetDisposition|SetRename|SetLink|SetSecurity|SetEA|Reg(Set|Create|Delete|Rename|Load|UnLoad|Restore|Replace|Save|Flush)|FlushBuffersFile|DeleteFile|CreateHardLink)',op,re.I)
        or (op=='CreateFile' and re.search(r'Disposition: (Create|OpenIf|Overwrite|Supersede)|Delete On Close|OpenResult: (Created|Overwritten|Superseded)',detail,re.I))
        or (op=='FileSystemControl' and not re.match(r'^Control: FSCTL_(GET_|QUERY_|IS_)',detail)))
# Unrecognized successful activity by a product PID holds the decision for review.
# Lock operations, memory mappings and transport connections do not by themselves
# establish a durable mutation. All mapped writes still need a classified destination.
neutral = re.compile(r'^(?:Query\w+|Reg(?:CloseKey|EnumKey|EnumValue|OpenKey|Query\w+)|ReadFile|CloseFile|CreateFile|CreateFileMapping|FileSystemControl|LockFile|UnlockFile\w*|NotifyChangeDirectory|Thread (?:Create|Exit)|Process (?:Profiling|Start|Exit)|Load Image|FASTIO_(?:ACQUIRE_FOR_CC_FLUSH|RELEASE_FOR_CC_FLUSH|MDL_READ_COMPLETE|RELEASE_FOR_SECTION_SYNCHRONIZATION)|IRP_MJ_CLOSE)$')
def score(root,spec,out,problems,output=None):
    if output is None:output=root
    def require(ok,label):
        if not ok and label not in problems:problems.append(label)
    kind=spec['kind']
    roles=[a['role'] for a in spec['actors']]
    actors={str(a['id']):a for a in spec['actors']}
    require(len(actors)==len(roles),'PID reuse')
    require(roles==(['qualification'] if kind=='qualification' else ['before','upgrade','restart','after']),'Wrong role sequence')
    pml,csvfile=root/'fixture.pml',root/'fixture.csv'
    out['hashes']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (pml,csvfile)}
    with pml.open('rb') as f, mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as b, csvfile.open(encoding='utf-8-sig',newline='') as c:
        u=lambda i:struct.unpack_from('<I',b,i)[0]
        q=lambda i:struct.unpack_from('<Q',b,i)[0]
        n,off,procs=u(0x234),q(0x248),q(0x250)
        if b[:8]!=b'PML_\t\0\0\0' or procs-off!=5*n:raise ValueError('unsupported PML')
        out['pmlRows']=n
        proc=lambda i:procs+u(procs+4+4*(u(procs)+i))
        ids={u(proc(j)):str(u(proc(j)+4)) for j in range(u(procs))}
        counters=out['actors']={}
        full=out['operationCounts']=collections.Counter()
        out['csvRows']=0
        out['sequenceGaps']=out['timestampMismatch']=out['pidMismatch']=0
        payload=[]
        data,vault=(PureWindowsPath(spec[x]) for x in ('data','vault')) if kind=='product' else (None,None)
        published=[data/'profile'/'session.v1.backup.json',data/'profile'/'session.json',vault/'Trace.md'] if data else []
        # Class 5 is a separate TCP/UDP sequence in the captured PML v9.
        # The second recording can start after 1 when the driver remains loaded.
        # Check each complete indexed domain independently. A missing, duplicated,
        # out-of-order or cross-domain event is an error, even outside the fixture.
        streams=out['streams']={}
        journal = vault/('.nxmd-save-'+hashlib.sha256(b'trace.md').hexdigest()) if vault else None
        stage={}
        displacement={}
        out['chains']=[]
        out['platformRows']=[]
        out['drains']={}
        markers={a['moveMarker'].casefold() for a in actors.values() if 'moveMarker' in a}
        out['moveMarkers']=[]
        require(spec['stage']=='observed' and spec.get('stopped') and spec.get('exported'),'incomplete acquisition')
        writes=collections.Counter()
        out['reviewRequired']=collections.Counter()
        out['lifetimePlatformEvents']=collections.Counter()
        for pid,a in actors.items():
            require(list(ids.values()).count(pid)==1,'missing or reused PML process '+a['role'])
            counters[a['role']]=dict(pid=int(pid),start=None,exit=None,rows=0,writeRows=0,files=[0,0,0],registry=0,anyPidFiles=[0,0,0],anyPidRegistry=0,operations=collections.Counter(),renames=[],drain=0)
        for i,row in enumerate(csv.DictReader(c),1):
            pid,op,path,success,detail=row['PID'],row['Operation'],row['Path'],row['Result']=='SUCCESS',row['Detail']
            full[op]+=1
            out['csvRows']=i
            if i>n:continue
            base=u(off+5*(i-1))
            instant=q(base+28)
            if i==1:out['firstUTC']=utc_filetime(instant)
            family,sequence=u(base+8),u(base+16)
            net=family==5
            require(1<=family<=6 and bool(re.match('^(TCP|UDP) ',op))==net,'wrong event class')
            require((sequence>>29)==int(net),'wrong sequence domain')
            group=streams.setdefault('network' if net else 'main',dict(first=sequence,last=sequence-1,count=0))
            out['sequenceGaps']+=int(sequence!=group['last']+1)
            group['last']=sequence
            group['count']+=1
            out['timestampMismatch']+=int(seconds(row['Time of Day'])!=instant%864000000000)
            out['pidMismatch']+=int(ids.get(u(base))!=pid)
            require(not re.search('events? (lost|dropped)|(dropped|lost) events?',op,re.I),'PML reports loss')
            if success and op in ['WriteFile','RegSetValue']:
                if op=='WriteFile' and pid==str(spec['controller']) and path.casefold() in markers and 'Paging I/O' not in detail:
                    out['moveMarkers'].append(i)
                for who,test in actors.items():
                    if 'files' not in test:continue
                    r=counters[test['role']]
                    if op=='WriteFile':
                        if test.get('drain','').casefold()==path.casefold() and pid==str(spec['controller']) and r['exit'] and r['exit']<i:
                            r['drain']+=1
                            out['drains'][test['role']]=i
                        for j,fname in enumerate(test['files']):
                            if path.casefold()==fname.casefold():
                                r['anyPidFiles'][j]+=1
                                if pid==who and r['start'] and not r['exit']:r['files'][j]+=1
                    elif path.casefold()==('HKCU\\'+test['reg']+'\\denied').casefold():
                        r['anyPidRegistry']+=1
                        if pid==who and r['start'] and not r['exit']:r['registry']+=1
            if pid not in actors: continue
            actor=actors[pid]; role=actor['role'];r=counters[role]
            require(row['Process Name'].casefold()==actor['image'].casefold(),role+' image mismatch')
            r['rows']+=1;r['operations'][op]+=1
            if op=='Process Start':
                require(success and not r['start'] and actor['exe'].casefold() in detail.casefold(),role+' wrong start')
                r['start']=i;r['beginUTC']=utc_filetime(instant)
            if op=='Process Exit':
                require(success and not r['exit'] and re.match(r'^Exit Status: 0(,|$)',detail),role+' wrong exit')
                r['exit']=i;r['endUTC']=utc_filetime(instant)
            if success and 'files' not in actor and not write(row) and not neutral.fullmatch(op):
                out['reviewRequired'][op]+=1
            if write(row):
                r['writeRows']+=1
                if 'files' not in actor:
                    payload.append(row)
                    if success and (not r['start'] or r['exit']):
                        category=classify(row,path,data,vault)
                        out['lifetimePlatformEvents'][category]+=1
                        out['platformRows'].append(dict(row=i,role=role,op=op,category=category))
                        require(category in ('Windows registry activity','NTFS metadata'),role+' mutation outside lifetime')
                    src=(pid,PureWindowsPath(path))
                    if success and op=='WriteFile' and 'Paging I/O' not in detail:
                        size=re.match(r'^Offset: 0, Length: ([0-9,]+)',detail)
                        if size:
                            stage[src]=dict(write=i,bytes=int(size[1].replace(',','')))
                    if success and op=='FlushBuffersFile' and src in stage:
                        stage[src]['flush']=i
                    if success and op.startswith(('SetRename','SetLink','CreateHardLink')):
                        dest=detail.partition('FileName: ')[2]
                        require(bool(dest) and PureWindowsPath(dest).is_absolute(),role+' missing destination')
                        r['renames'].append([path,dest])
                        to=PureWindowsPath(dest)
                        require(op.startswith('SetRename'),'unexpected hardlink')
                        # Consume proof once. The only permitted multi-hop staging
                        # is the exact ReplaceFileW transaction in windows_save.rs.
                        chain=stage.pop(src,{})
                        if to==journal/'editor':
                            require(src[1].parent==vault and src[1].name.startswith('.tmp')
                                    and chain.get('bytes')==11 and chain.get('flush'),role+' bad journal stage')
                            stage[pid,to]=dict(chain,stage=i)
                        elif to==journal/'displaced':
                            require(src[1]==published[2] and (pid,journal/'editor') in stage,
                                    role+' invalid displacement')
                            displacement[pid]=i
                        elif to in published:
                            require(chain.get('flush') and chain.get('bytes'),role+' unobserved write before publish')
                            if to==published[2]:
                                moved=displacement.pop(pid,0)
                                require(src[1]==journal/'editor' and chain.get('stage',0)<moved<i and 'stage' in chain,
                                        role+' broken replacement chain')
                                chain['displace']=moved
                            else:
                                require(src[1].parent==to.parent and src[1].name.startswith('.tmp'),role+' wrong publish source')
                            writes[(role,to)]+=1
                            out['chains'].append(dict(role=role,dest=to.name,publish=i,**chain))
        require(not displacement,'unfinished replacement')
        require('main' in streams and (kind!='qualification' or streams['main']['first']==1),'unexpected first sequence')
        require(not out['reviewRequired'],'additional operation needs review')
        require(n and n==out['csvRows'],'PML/CSV mismatch')
        for k in ('timestampMismatch','sequenceGaps','pidMismatch'):require(out[k]==0,k)
        if n and out['csvRows']:
            out['lastUTC']=utc_filetime(instant)
            # Unindexed bytes do not count as evidence. Flag any plausible extra
            # controller witness or product records after the last indexed event.
            out['extraHeaders']=0
            cur=base
            for seq in range(streams['main']['last']+1,streams['main']['last']+10000):
                k=b.find(seq.to_bytes(4,'little'),cur+17,off)
                if k<0:break
                cur=k-16
                if not (1<=u(cur+8)<=6 and instant<=q(cur+28)<instant+100000000):break
                out['extraHeaders']+=1
                require(ids.get(u(cur)) not in actors,'unindexed actor after final witness')
        last=0
        for role in roles:
            r=counters[role]
            require((r['start'] or 0)>last and (r['exit'] or 0)>(r['start'] or 0),role+' process lifetime')
            last=r['exit'] or last
            require(r['writeRows']>0,role+' lacks positive writes')
            if role in ('qualification','before','after'):
                require(min(r['files'])>0,role+' missing file writes')
                require(r['registry']>0,role+' missing registry write')
                require(r['drain']>0,role+' no controller drain after writer exit')
    if kind=='product':
        target=output/'monitor-writes.csv'
        with target.open('w',encoding='utf-8-sig',newline='') as f:
            w=csv.DictWriter(f,fieldnames=['PID','Operation','Result','Path','Detail'],extrasaction='ignore')
            w.writeheader();w.writerows(payload)
        data,vault=(PureWindowsPath(spec[x]) for x in ('data','vault'))
        decision=assess(target,data,vault)
        (output/'destinations.json').write_text(json.dumps(decision,indent=2))
        out['payload']=decision['payload_writes'];out['classes']=decision['boundaries']
        require(not decision['unclassified'],'unclassified destination')
        require(all(decision['payload_writes'][k] for k in ('portable data','fixture vault')),'missing payloads')
        out['published']={role:{path.name:writes[(role,path)] for path in published} for role in ('upgrade','restart')}
        for path,need in zip(published,[1,2,1]):
            require(writes['upgrade',path]>=need,'missing staged payload for '+path.name)
        require(not writes['restart',published[0]] and not writes['restart',published[2]],'unexpected rewrite on restart')
        require(not writes['restart',published[1]] or spec.get('restartBytesVerified'),'restart content not verified')
        # Steady launch profile v3, with separate immutable copies for the
        # exact transition from null placement to a real native rectangle.
        v3=json.loads((root.parent/'upgraded.json').read_bytes())['version']==3
        upgraded=(root.parent/'upgraded.json').stat().st_size
        legacy=(root.parent/'legacy.json').stat().st_size
        final=(root.parent/'upgrade-session.json').stat().st_size
        expanded=(root.parent/'expanded.json').stat().st_size if v3 else final
        sessions=[c for c in out['chains'] if c['dest']==published[1].name]
        if v3:
            require(spec.get('restartBytesVerified') and len(markers)==1 and len(out['moveMarkers'])==1,'missing move evidence')
            marker=out['moveMarkers'][0] if out['moveMarkers'] else 0
            require(len(sessions)>=3 and sessions[1]['publish']<marker<sessions[2].get('write',0),
                    'wrong move boundary')
            require((root.parent/'moved.json').stat().st_size==final and writes['upgrade',published[1]]>=3,
                    'missing separate move publication')
        ordered_sizes=[upgraded,expanded]+[final]*max(0,len(sessions)-2)
        require([entry.get('bytes') for entry in sessions]==ordered_sizes,'staged payload length differs')
        for entry in out['chains']:
            if entry['dest']==published[1].name:continue
            expected=legacy if entry['dest']==published[0].name else 11
            require(entry.get('bytes')==expected,'staged payload length differs')
        etw=spec.get('etw',[])
        require(len(etw)==5 and etw[0]==etw[1]==etw[3]==etw[4]==0 and etw[2]>0,'ETW loss, stop or buffer failure')
        (output/'actor-details.json').write_text(json.dumps(counters,indent=2))
        for r in counters.values():r['renames']=len(r['renames'])
if __name__=='__main__':
    root=Path(sys.argv[1]);problems=[]; out={'issues':problems}
    try:
        score(root,json.loads((root/'spec.json').read_bytes()),out,problems)
    except Exception as e:
        problems.append(type(e).__name__);raise SystemExit(1) from None
    finally:
        for r in out.get('actors',{}).values():
            if isinstance(r['renames'],list):r['renames']=len(r['renames'])
        (Path('results')/(root.name+'.json')).write_text(json.dumps(out,indent=2))
    if problems:sys.exit('Incomplete evidence. See per-condition counters.')

"""Run without -O. All files and NTFS ACL changes confined to a fresh temp tree."""
from pathlib import Path
import contextlib, csv, ctypes, hashlib, json, os, platform, subprocess, sys, tempfile
from publisher import Publisher, Lease, Conflict

WIN = os.name=='nt'
def state(n):
    v = 'C:/Fixture/Vault'+str(n%2)
    return dict(vault=v,recent=[v],tabs=['東京.md',str(n)+'.md'],active=n%2,
                sidebar_width=256+n%80,sidebar_visible=n%3!=0)

def validate(b):
    def pairs(xs):
        if len(dict(xs))!=len(xs): raise ValueError('duplicate')
        return dict(xs)
    x=json.loads(b,object_pairs_hook=pairs)
    if {k:type(v) for k,v in x.items()} != {k:type(v) for k,v in state(0).items()}:
        raise ValueError('fixture shape')

def sha(b):
    return hashlib.sha256(b).hexdigest()

def deny(stage):
    def hook(s):
        if s==stage:
            raise OSError(13 if s!='flush' else 5,'injected '+s)
    return hook

@contextlib.contextmanager
def shared(path,delete=False):
    if not WIN:
        yield deny('replace')
        return
    k=ctypes.WinDLL('kernel32',use_last_error=True)
    k.CreateFileW.restype=ctypes.c_void_p
    h=k.CreateFileW(str(path),0x80000000,7 if delete else 3,None,3,128,None)
    if h==ctypes.c_void_p(-1).value: raise ctypes.WinError(ctypes.get_last_error())
    try: yield lambda s:None
    finally: assert k.CloseHandle(ctypes.c_void_p(h))

def child(d,stage):
    lock=Lease(d/'guard')
    pub=Publisher(d/'data',validate)
    pub.offer(0,state(1))
    def gate(s):
        if stage==s:
            print(s,flush=True)
            sys.stdin.readline()
    pub.tick(150,gate)
    raise RuntimeError('missed '+stage)

def exercise(name,d):
    data=d/'data'
    data.mkdir()
    path=data/'session.json'
    prior=json.dumps(state(0),indent=2).encode()
    path.write_bytes(prior)
    protected={d/'東京.md':'a\r\n東京'.encode(),d/'draft.json':b'{"text":"dirty","generation":19}',
               d/'lease':b'',d/'settings.json':b'unchanged'}
    for k,v in protected.items(): k.write_bytes(v)
    def check():
        assert all(k.read_bytes()==v for k,v in protected.items())
    report=dict(name=name,platform=platform.platform(),python=platform.python_version(),
                before=sha(prior),protected={k.name:sha(v) for k,v in protected.items()},events=[])
    if name.startswith('kill-'):
        stage=name[5:]
        with subprocess.Popen([sys.executable,__file__,'--child',str(d),stage],
                              stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as proc:
            assert proc.stdout.readline().strip()==stage
            try:
                other=Lease(d/'guard')
            except OSError: pass
            else: raise AssertionError('missing exclusion')
            proc.kill()
            report['exit']=proc.wait(timeout=10)
        assert report['exit']!=0
        guard=Lease(d/'guard')
        report['orphans']=[p.stat().st_size for p in data.glob('.research-*')]
        assert json.loads(path.read_bytes())==state(int(stage=='published'))
        if stage!='published': assert path.read_bytes()==prior
        report.update(session=json.loads(path.read_bytes()),after=sha(path.read_bytes()))
        check()
        guard.close()
        return report
    guard=Lease(d/'guard')
    pub=Publisher(data,validate)
    def record():
        check()
        report['events'].append(dict(attempt=pub.attempts,offer=pub.seq,ack=pub.ack,
                latest=pub.latest[0] if pub.latest else None,due=pub.due,
                result=pub.message,error=pub.error,pubs=pub.pubs))
    pub.offer(0,state(1))
    final=1
    if name in ('create','flush','replace'):
        assert not pub.tick(150,deny(name))
        record()
        assert path.read_bytes()==prior and pub.latest
        assert pub.manual(500)
    elif name in ('sharing','persistent','share-delete','discard'):
        with shared(path,name=='share-delete') as h:
            ok=pub.tick(150,h)
            record()
            if ok: assert name=='share-delete'
            else:
                assert path.read_bytes()==prior and pub.message=='retry'
                if name in ('persistent','discard'):
                    for n in range(2,502): pub.offer(150+n//10,state(n))
                    final=501
                    while pub.due is not None:
                        assert not pub.tick(pub.due,h)
                        record()
                        assert pub.attempts<=5
                    assert pub.attempts==5 and pub.close(8000)=='veto with choices'
                    assert pub.latest[0]==501 and path.read_bytes()==prior
                    if name=='discard':
                        assert pub.close(9000,True)=='explicit workspace discard'
                        assert not pub.tick(10000)
                        final=0
        if name=='persistent':
            assert pub.manual(9000)
        elif name!='discard' and not ok:
            assert pub.tick(250)
    elif name=='ntfs-acl':
        sid=next(csv.reader(subprocess.check_output(['whoami','/user','/fo','csv','/nh'],text=True).splitlines()))[1]
        def acl(*args):
            subprocess.run(['icacls',str(data),*args],check=True,stdout=subprocess.DEVNULL)
        acl('/deny','*'+sid+':(WD)')
        try:
            kernel=ctypes.WinDLL('kernel32',use_last_error=True)
            kernel.CreateFileW.restype=ctypes.c_void_p
            h=kernel.CreateFileW(str(data/'acl-test'),0x40000000,0,None,1,128,None)
            report['create_winerror']=ctypes.get_last_error()
            if h!=ctypes.c_void_p(-1).value:
                kernel.CloseHandle(ctypes.c_void_p(h))
                raise AssertionError('ACL not enforced')
            assert report['create_winerror']==5
            assert not pub.tick(150)
            record()
            assert path.read_bytes()==prior and pub.error[0]==13 and pub.message=='retry'
        finally: acl('/remove:d','*'+sid)
        assert pub.tick(250)
    elif name in ('external','deleted','same-bytes-new-id','directory','redirect','hardlink','midflush'):
        other=d/'other'
        other.mkdir()
        foreign=other/'session.json'
        foreign.write_bytes(b'foreign')
        def change():
            if name in ('external','midflush'): path.write_bytes(b'keep external bytes')
            if name=='deleted': path.unlink()
            if name=='same-bytes-new-id':
                f=d/'replacement'
                f.write_bytes(prior)
                os.replace(f,path)
            if name=='hardlink': os.link(path,d/'second')
            if name in ('directory','redirect'):
                data.rename(d/'moved')
                if name=='directory':
                    data.mkdir()
                    path.write_bytes(prior)
                elif WIN: subprocess.run(['cmd','/c','mklink','/J',str(data),str(other)],check=True,stdout=subprocess.DEVNULL)
                else: data.symlink_to(other,target_is_directory=True)
        if name!='midflush': change()
        assert not pub.tick(150,lambda s:change() if s=='synced' else None)
        record()
        assert pub.message=='conflict' and not pub.manual(400) and pub.close(401)=='veto with choices'
        assert foreign.read_bytes()==b'foreign'
        if name in ('directory','redirect'): assert (d/'moved/session.json').read_bytes()==prior
        if name=='redirect':
            if WIN: data.rmdir()
            else: data.unlink()
        elif name=='deleted': assert not path.exists()
        else: assert path.read_bytes()==(b'keep external bytes' if name in ('external','midflush') else prior)
        final=None
    elif name=='churn':
        for n in range(2,1001):
            t=(n-1)*10
            pub.offer(t,state(n))
            if pub.tick(t): record()
        final=1000
        assert pub.close(10000)=='clean' and pub.pubs==10
    elif name in ('supersede','late-ack'):
        def inject(s):
            if s==('synced' if name=='supersede' else 'published'):
                assert pub.close(151)=='wait'
                pub.offer(151,state(2))
                pub.offer(152,state(3))
                assert not pub.tick(310)
        assert pub.tick(150,inject)==(name=='late-ack')
        record()
        assert not pub.finish((1,1)) and not pub.fire(303,(1,150))
        assert json.loads(path.read_bytes())==state(int(name=='late-ack'))
        assert pub.tick(303)
        final=3
    else: raise ValueError(name)
    record()
    assert pub.active is None
    if final is not None:
        assert json.loads(path.read_bytes())==state(final) and not pub.latest
        assert pub.pubs==0 if final==0 else pub.ack==final
        assert pub.close(12000)=='clean'
        report.update(session=json.loads(path.read_bytes()),after=sha(path.read_bytes()))
    assert not list(data.glob('.research-*'))
    guard.close()
    return report

if __name__=='__main__':
    if not __debug__: raise RuntimeError('assertions required')
    if sys.argv[1]=='--child': child(Path(sys.argv[2]),sys.argv[3])
    cases='create flush replace sharing persistent discard external deleted directory redirect hardlink same-bytes-new-id midflush churn supersede late-ack kill-created kill-written kill-synced kill-published'.split()
    if WIN: cases+=['share-delete','ntfs-acl']
    bad=[]
    with open(sys.argv[1],'x',encoding='utf8') as output:
        for name in cases:
            print(name,flush=True)
            with tempfile.TemporaryDirectory() as d:
                try: result=exercise(name,Path(d))
                except Exception:
                    import traceback
                    result={'name':name,'failure':traceback.format_exc()}
                    bad.append(name)
                print(json.dumps(result),file=output,flush=True)
    print(len(cases),'cases, failures',bad)
    sys.exit(bool(bad))

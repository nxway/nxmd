"""Independent, one-request diagnostic. Query only this script's own handles
in fresh private synthetic directories. Never reuse an outstanding buffer or
release its handle while an operation may still own it."""
import ctypes as C,time,tempfile,os,sys,threading,platform,json
from pathlib import Path
P=C.c_void_p
N=C.c_size_t
U=C.c_uint32
W=C.c_wchar_p
class OV(C.Structure):
    _fields_=[('status',N),('n',N),('offset',U),('hi',U),('event',P)]
k=C.WinDLL('kernel32',use_last_error=True)
def bind(fn,rt,*args):
    f=getattr(k,fn)
    f.argtypes=args;f.restype=rt
    return f
open_dir=bind('CreateFileW',P,W,U,U,P,U,U,P)
event=bind('CreateEventW',P,P,U,U,P)
read=bind('ReadDirectoryChangesW',U,P,P,U,U,U,P,P,P)
wait=bind('WaitForMultipleObjects',U,U,P,U,U)
one=bind('WaitForSingleObject',U,P,U)
done=bind('GetOverlappedResult',U,P,P,P,U)
dup=bind('DuplicateHandle',U,P,P,P,P,U,U,U)
kind=bind('GetFileType',U,P)
name=bind('GetFinalPathNameByHandleW',U,P,W,U,U)
close=bind('CloseHandle',U,P)
metadata=bind('GetFileInformationByHandle',U,P,P)
import subprocess as sp
if len(sys.argv)>1:
    parent,d,query=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]
    assert parent==os.getppid()
    opened=bind('OpenProcess',P,U,U,U)(0x440,0,parent)
    assert opened
    q=P()
    assert dup(opened,d,P(-1),C.byref(q),0,0,2)
    assert kind(q)==1
    r=dict(pid=os.getpid(),parent=parent)
    if query=='name':
        s=C.create_unicode_buffer(1024)
        z=name(q,s,len(s),0)
        r.update(name_n=z,path=s.value)
    elif query=='metadata':
        data=C.create_string_buffer(1024)
        assert metadata(q,data)
    assert close(q)
    assert close(opened)
    print(json.dumps(r))
    sys.exit(0)
results=[]
live=[]
def probe(td,index,dedicated,query):
    root=td/f'cell-{index}'
    root.mkdir()
    if index%5:
        for i in range(4):
            leaf=root/f"group-{i}"/"Child"
            leaf.mkdir(parents=True)
            (leaf/"Hello.md").write_text("ordinary",encoding="ascii")
    
    t=time.perf_counter()
    d=open_dir(str(root),0x100081,7,None,3,0x42200000,None)
    stop=event(None,1,0,None)
    h=event(None,1,0,None) if dedicated else None
    assert d and d!=P(-1).value and stop and (not dedicated or h)
    handles=(P*2)(stop,h or d)
    buf=(U*16384)()
    ov=OV()
    ov.event=h
    data=C.create_string_buffer(1024)
    assert metadata(d,data)
    def ts(): return round((time.perf_counter()-t)*1000,3)
    r=dict(index=index,dedicated=dedicated,query=query,pid=os.getpid(),steps=[])
    def status(what):
        begin=ts()
        mark=dict(what=what,ms=begin,wait=wait(2,handles,0,0),file=one(d,0),status=int(ov.status),n=int(ov.n))
        r['steps'].append(mark)
        return mark
    live.append((buf,ov,handles))
    issued=read(d,buf,C.sizeof(buf),1,0x15f,None,C.byref(ov),None)
    assert issued or C.get_last_error()==997
    for p in root.rglob("*"):
        p.stat()
    r['initial']=wait(2,handles,0,4000)
    status('quiet')
    if query!='none':
        process=sp.check_output([sys.executable,sys.argv[0],str(os.getpid()),str(d),query])
        receipt=json.loads(process)
        assert receipt['pid']!=os.getpid() and receipt['parent']==os.getpid()
        r['other']=receipt
        status('other inspected')
        if query=='name':
            resolved=receipt['path']
            z=receipt['name_n']
            receipt.pop('path')
            r['name']=dict(z=z,ends=resolved.endswith(str(root)),leaf=Path(resolved).name)
    r['after']=wait(2,handles,0,100)
    status('closed copy')
    trigger=root/'Independent-marker.md'
    def publish():
        r['producer']=ts()
        trigger.write_text('nonempty',encoding='ascii')
    timer=None
    n=U(0)
    if r['after']==1:
        timer=threading.Timer(0.75,publish)
        timer.start()
        C.set_last_error(0)
        passed=done(d,C.byref(ov),C.byref(n),1)
        error=C.get_last_error() if not passed else None
        r['result']=dict(ok=passed,error=error,n=n.value,ms=ts(),status=int(ov.status),premature=not trigger.exists() and 'producer' not in r and ov.status==0x103)
        status('result')
        timer.join()
    else:
        publish()
    for _ in range(500):
        if ov.status!=0x103:break
        time.sleep(0.01)
    status('final')
    assert ov.status!=0x103
    C.set_last_error(0)
    passed=done(d,C.byref(ov),C.byref(n),1)
    r['final']=dict(ok=passed,error=C.get_last_error() if not passed else None,n=n.value,ms=ts(),status=int(ov.status))
    if n.value>=12:
        size=int(buf[2])
        r['first']=bytes(buf)[12:12+size].decode('utf-16le')
    assert close(d) and close(stop)
    if h:assert close(h)
    results.append(r)
    print(json.dumps(r),flush=True)
    Path('wake.json').write_text(json.dumps(dict(host=platform.platform(),image=os.environ.get('ImageVersion'),sha=os.environ.get('GITHUB_SHA'),run=os.environ.get('GITHUB_RUN_ID'),results=results),indent=2))
    r["valid"]=r["initial"]==258 and r.get("first")==trigger.name
    if query=="name":
        r["identityMatch"]=bool(z and os.path.samefile(root,resolved))
        r["valid"] &= r["identityMatch"]
with tempfile.TemporaryDirectory() as td:
    for x in [False,True]:
        for op in ['none','duplicate','name','metadata','name']:
            probe(Path(td),len(results),x,op)

Path("wake.json").write_text(json.dumps(dict(host=platform.platform(),image=os.environ.get("ImageVersion"),sha=os.environ.get("GITHUB_SHA"),run=os.environ.get("GITHUB_RUN_ID"),results=results),indent=2))
assert all(row["valid"] for row in results)

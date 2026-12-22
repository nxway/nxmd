from native import *
from fixture import generate
import tempfile, traceback
here=Path('receipts');here.mkdir(exist_ok=True)
root=Path(tempfile.mkdtemp(prefix='mixed-cost-',dir=os.environ['RUNNER_TEMP']))
save(here/'runtime.json',dict(image=os.environ.get('ImageVersion'),host=str(sys.getwindowsversion()),run=os.environ['GITHUB_RUN_ID'],driver=os.environ['GITHUB_SHA'],**memguards()))
k=C.WinDLL('kernel32');nt=C.WinDLL('ntdll');papi=C.WinDLL('psapi')
k.OpenThread.argtypes=[W.DWORD,W.BOOL,W.DWORD];k.OpenThread.restype=W.HANDLE
k.GetThreadDescription.argtypes=[W.HANDLE,C.POINTER(W.LPWSTR)]
k.LocalFree.argtypes=[W.LPVOID]
nt.NtQueryInformationThread.argtypes=[W.HANDLE,W.DWORD,W.LPVOID,W.DWORD,W.LPVOID]
papi.GetMappedFileNameW.argtypes=[W.HANDLE,W.LPVOID,W.LPWSTR,W.DWORD]
k.CloseHandle.argtypes=[W.HANDLE]
def details(proc,tid):
    h=k.OpenThread(0x0400|0x40,False,tid)
    if not h:return {}
    try:
        out={}
        if k.GetProcessIdOfThread(W.HANDLE(h))!=proc.pid:return {}
        s=W.LPWSTR()
        if k.GetThreadDescription(h,C.byref(s))==0:
            out['desc']=s.value
            k.LocalFree(C.cast(s,W.LPVOID))
        ptr=W.LPVOID()
        if nt.NtQueryInformationThread(h,9,C.byref(ptr),C.sizeof(ptr),None)==0:
            buf=C.create_unicode_buffer(512)
            if papi.GetMappedFileNameW(int(proc._handle),ptr,buf,512)>0:out['module']=buf.value.split('\\')[-1]
        return out
    finally:k.CloseHandle(h)
def snap(a,what,ident=False):
    a.focus()
    z=counters(a.tree())
    th=a.obs.threads()
    a.event('at',test=what,stamp=time.time(),thread={x.id:round(1000*(x.user_time+x.system_time),4) for x in th},info={x.id:details(a.p,x.id) for x in th} if ident else {},ui=user.GetWindowThreadProcessId(a.h,None),**z)
def run(app,kib):
    label=f'{app}-{kib}'
    vault=root/label/'vault'
    vault.mkdir(parents=True)
    file=vault/'01.md'; body=generate(kib,'plain')
    file.write_bytes(body);(vault/'00.md').write_bytes(b'neutral')
    a=App(label,root/label/'app',vault,here/label,['00.md'],app)
    try:
        a.event('fixture',sha=sha(body))
        a.go();a.regular()
        a.copy('neutral')
        a.focus()
        need(user.SetCursorPos(a.x+72,a.y+149),'cursor')
        user.mouse_event(2,0,0,0,0);user.mouse_event(4,0,0,0,0)
        a.wait(lambda:a.state() and a.state()['tabs'][a.state()['active']]=='01.md','open')
        time.sleep(2)
        expected=body.decode()
        a.copy(expected,'initial')
        time.sleep(3)
        a.screen('active')
        a.mark('ready')
        snap(a,'quiet',True);time.sleep(7);snap(a,'quietEnd')
        ix=0
        for test,n in [('original',24),('edit',14),('select',14),('plain',14),('reprise',14)]:
            a.mark(test)
            snap(a,test,True)
            for i in range(n):
                ix+=1
                repl='x'+chr(97+ix%26)
                if test=='select':seed()
                elif test!='plain':seed(repl)
                seq=user.GetClipboardSequenceNumber()
                t=now()
                if test=='select':
                    a.key('ctrl+end','shift+left','shift+left','shift+left','ctrl+c')
                else:
                    expected=expected[:-2]+repl
                    if test=='plain':a.key('ctrl+end','shift+left','shift+left',repl[0],repl[1])
                    elif test=='edit':a.key('ctrl+end','shift+left','shift+left','ctrl+v')
                    else:a.key('ctrl+end','shift+left','shift+left','ctrl+v','shift+left','shift+left','shift+left','ctrl+c')
                if test not in ('plain','edit'):
                    a.wait(lambda:user.GetClipboardSequenceNumber()!=seq and clip()==expected[-3:],'exact suffix')
                    a.key('right')
                a.event('gesture',test=test,i=i,elapsed=ms(t),stamp=time.time())
                time.sleep(max(0,1.0-(now()-t)))
            snap(a,test+'End',True)
            a.mark('rest')
            time.sleep(4)
            snap(a,test+'Rest')
            a.copy(expected,test+'Body')
            time.sleep(2)
        a.key('ctrl+s')
        a.wait(lambda:read(file)==expected.encode(),'exact save')
        a.close()
        need(file.read_bytes()==expected.encode(),'final UTF8')
        a.event('complete',sha=sha(expected.encode()))
    finally:a.finish()
fails=[]
lane=int(sys.argv[1])
for app,order in ([('S6',[1024,4096,8])] if lane==1 else [('S5',[4096,1024]),('S6',[8,4096,1024])]):
    for size in order:
        guard()
        try:run(app,size)
        except Exception as e:
            fails.append(f'{app}-{size}')
            traceback.print_exc()
            if 'safety' in str(e):raise
if fails:raise RuntimeError(','.join(fails))

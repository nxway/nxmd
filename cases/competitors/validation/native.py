"""Black-box observer for isolated foreground trials. All windows belong to the child tree."""
import ctypes as C
from ctypes import wintypes as W
from pathlib import Path
import json, os, sys, shutil, threading, time, subprocess, hashlib, re
import msvcrt
import psutil
from PIL import ImageGrab, Image
now = time.perf_counter
ms = lambda t: round((now()-t)*1000,3)
sha = lambda b: hashlib.sha256(b).hexdigest()
def save(p, data): p.write_text(json.dumps(data, ensure_ascii=False, indent=1), encoding='utf-8')
def encode(o): return json.dumps(o, ensure_ascii=False, separators=(',',':'))+'\n'
def need(x,reason):
    if not x: raise RuntimeError(reason)
def read(p):
    # A default Python reader denies delete-sharing, which can perturb atomic replacement.
    raw=kernel.CreateFileW(str(p),0x80000000,7,None,3,0x80,None)
    if raw in (None,P(-1).value):return None
    try:fd=msvcrt.open_osfhandle(raw,os.O_BINARY|os.O_RDONLY)
    except Exception:
        kernel.CloseHandle(raw)
        raise
    try:
        with os.fdopen(fd,'rb') as f:return f.read()
    except OSError:return None
def append(p, o):
    with p.open('a', encoding='utf-8') as f:f.write(encode(o))
def guard():
    status = (C.c_size_t*19)()
    need(C.windll.psapi.GetPerformanceInfo(C.byref(status), C.sizeof(status)), 'GetPerformanceInfo')
    need(status[1] < .85*status[2], '85% commit guard')
    need(psutil.virtual_memory().available > 2**30, '1GiB RAM guard')
    need(shutil.disk_usage(os.environ['RUNNER_TEMP']).free>2*2**30,'2GiB disk guard')
def memguards():
    guard()
    return dict(cpu=psutil.cpu_count(),ram=psutil.virtual_memory().total,
                avail=psutil.virtual_memory().available,free=shutil.disk_usage(os.environ['RUNNER_TEMP']).free)

SIZE=C.c_size_t
P=C.c_void_p
U=C.c_uint32
user, kernel=C.windll.user32,C.windll.kernel32
def fn(lib,name,restype,*args):
    f=getattr(lib,name)
    f.restype=restype
    f.argtypes=args
    return f
fn(user,'SetProcessDpiAwarenessContext',C.c_int,P)(P(-4))
fn(user,'GetForegroundWindow',P)
fn(user,'GetWindowThreadProcessId',U,P,P)
fn(user,'GetDpiForWindow',U,P)
fn(user,'ClientToScreen',U,P,P)
fn(user,'GetClientRect',U,P,P)
fn(user,'GetWindowTextW',U,P,P,U)
fn(user,'IsWindowVisible',U,P)
fn(user,'SetForegroundWindow',U,P)
fn(user,'PostMessageW',U,P,U,SIZE,SIZE)
fn(user,'SendMessageTimeoutW',SIZE,P,U,SIZE,SIZE,U,U,P)
fn(user,'GetGuiResources',U,P,U)
fn(user,'MoveWindow',U,P,C.c_int,C.c_int,U,U,U)
fn(user,'OpenClipboard',U,P)
fn(user,'SetClipboardData',P,U,P)
fn(user,'GetClipboardData',P,U)
fn(kernel,'GlobalAlloc',P,U,SIZE)
fn(kernel,'GlobalLock',P,P)
fn(kernel,'GlobalUnlock',U,P)
fn(kernel,'GlobalFree',P,P)
fn(kernel,'OpenProcess',P,U,U,U)
fn(kernel,'CloseHandle',U,P)
fn(kernel,'GetProcessTimes',U,P,P,P,P,P)
fn(kernel,'CreateFileW',P,W.LPCWSTR,U,U,P,U,U,P)
fn(user,'GetMessageW',C.c_int,P,P,U,U)
fn(user,'TranslateMessage',C.c_int,P)
fn(user,'DispatchMessageW',SIZE,P)
# The synthetic owner must service WM_DESTROYCLIPBOARD while the sampler observes NXMD.
owner_ready=threading.Event()
owner=None
def serve_clipboard():
    global owner
    owner=fn(user,'CreateWindowExW',P,U,W.LPCWSTR,W.LPCWSTR,U,U,U,U,U,P,P,P,P)(
        0,'STATIC','scale clipboard',0,0,0,0,0,None,None,None,None)
    msg=W.MSG()
    owner_ready.set()
    while user.GetMessageW(C.byref(msg),None,0,0)>0:
        user.TranslateMessage(C.byref(msg));user.DispatchMessageW(C.byref(msg))
threading.Thread(target=serve_clipboard,daemon=True).start()
need(owner_ready.wait(3) and owner,'clipboard owner init')
def clip(text=None):
    if not user.OpenClipboard(owner):
        if text is not None: raise RuntimeError('clipboard held by another writer')
        return
    try:
        if text is None:
            mem=user.GetClipboardData(13)
            ptr=kernel.GlobalLock(mem) if mem else None
            if ptr:
                try:return C.wstring_at(ptr)
                finally:kernel.GlobalUnlock(mem)
        else:
            data=(text+'\0').encode('utf-16-le')
            mem=kernel.GlobalAlloc(0x42,len(data))
            ptr=kernel.GlobalLock(mem)
            need(ptr,'clipboard lock')
            C.memmove(ptr,data,len(data))
            kernel.GlobalUnlock(mem)
            need(user.EmptyClipboard() and user.SetClipboardData(13,mem),'clipboard write')
    finally:user.CloseClipboard()

def seed(s='audit:s6:empty'):
    t=now()
    while True:
        try:clip(s);return
        except RuntimeError:
            if ms(t)>1000:raise
            time.sleep(.015)
class Input(C.Structure):
    _fields_=[('kind',U),('pad',U),('vk',C.c_ushort),('scan',C.c_ushort),('flags',U),
              ('clock',U),('extra',SIZE),('pad2',SIZE)]
need(C.sizeof(Input)==40,'requires x64')
keys={'ctrl':17,'shift':16,'alt':18,'tab':9,'esc':27,'enter':13,'left':37,'right':39,'up':38,'down':40,'end':35,'home':36,'pgup':33,'pgdn':34,'del':46,'back':8}
def dispatch(*chords):
    seq=[]
    for chord in chords:
        order=[keys[k] if k in keys else ord(k.upper()) for k in chord.split('+')]
        for v in order:seq.append(Input(1,0,v,0,1 if 33<=v<=46 else 0))
        for v in reversed(order):seq.append(Input(1,0,v,0,3 if 33<=v<=46 else 2))
    arr=(Input*len(seq))(*seq)
    need(user.SendInput(len(arr),C.byref(arr),40)==len(arr),'SendInput count')
def pid(h):
    x=U()
    user.GetWindowThreadProcessId(h,C.byref(x))
    return x.value
def title(h):
    b=C.create_unicode_buffer(256)
    user.GetWindowTextW(h,b,256)
    return b.value
def hwnd(process,app):
    choices=[]
    @C.WINFUNCTYPE(C.c_int,P,P)
    def visit(h,_):
        if user.IsWindowVisible(h) and pid(h)==process.pid:
            caption=title(h)
            if (caption=='NXMD' if app in ('S5','S6') else 'note' in caption.lower() or app=='OB' and 'obsidian' in caption.lower()):
                choices.append(h)
        return 1
    user.EnumWindows(visit,0)
    return choices[0] if choices else None
def geometry(h):
    rect=W.RECT()
    xy=W.POINT()
    need(user.ClientToScreen(h,C.byref(xy)) and user.GetClientRect(h,C.byref(rect)),'client geometry')
    return xy.x,xy.y,rect.right,rect.bottom,user.GetDpiForWindow(h)

def counters(tree):
    fields='private ws peakWS handles threads read write reads writes cpu user gdi'.split()
    out=[0]*len(fields)
    seen=[]
    for proc in tree:
        try:
            with proc.oneshot():
                m=proc.memory_info();io=proc.io_counters();cpu=proc.cpu_times()
                handle=kernel.OpenProcess(0x0400,0,proc.pid)
                try:
                    row=[m.private,m.rss,m.peak_wset,proc.num_handles(),proc.num_threads(),
                         io.read_bytes,io.write_bytes,io.read_count,io.write_count,
                         round((cpu.user+cpu.system)*1000,4),
                         user.GetGuiResources(handle,1) if handle else -1,user.GetGuiResources(handle,0) if handle else -1]
                finally:
                    if handle:kernel.CloseHandle(handle)
            seen.append(proc.pid)
            out=[a+b for a,b in zip(out,row)]
        except (psutil.NoSuchProcess,psutil.AccessDenied):
            if proc.pid==tree[0].pid:raise
    return dict(zip(fields,out),pids=seen)

class App:
    def __init__(self,slug,install,vault,out,initial,app='S6',verbose=False,args=(),env=None):
        self.label=slug; self.app=app; self.out=out; self.h=None
        self.nx=app in ('S6','S5')
        self.p=None
        self.vault=vault
        self.initial=initial;self.install=install;self.out.mkdir(parents=True,exist_ok=False)
        self.events=out/'events.jsonl';self.error=None;self.stop=threading.Event()
        if self.nx:
            auth=json.loads((Path('authentication')/('archive.json' if app=='S6' else 'prior.json')).read_bytes())
            shutil.copytree(Path('artifacts' if app=='S6' else 'baseline'),install)
            self.binary=install/'nxmd.exe'
            need(sha(self.binary.read_bytes())==auth['exe'],'staged binary hash')
            self.profile=install/'data/profile';self.profile.mkdir(parents=True)
            self.session=self.profile/'session.json'
            sess=dict(version=5,vault=dict(current=str(vault),explorer=[]),recent=[str(vault)],
                      tabs=list(initial),active=0,sidebar_width=256.,sidebar_visible=True,window=None,carets=[])
            save(self.session,sess)
            save(self.out/'seed-session.json',sess)
        else:
            self.binary=install
        self.cwd=vault.parent
        self.env=os.environ.copy()
        if env:self.env.update(env)
        if verbose:self.env['NXMD_DIAGNOSTICS']='verbose'
        self.args=args; self.slow=False; self.phase='startup';self.shotindex=0
        self.t0=now()
        self.event('identity',app=app,binary=str(self.binary),sha=sha(self.binary.read_bytes()),verbose=verbose,seedTabs=len(initial),
            environment=memguards(),utc=time.time())
    def t(self):return ms(self.t0)
    def tree(self):
        # For a single known NXMD process, avoid frequent scans of unrelated system PIDs.
        return [self.obs]+([] if self.nx else self.obs.children(recursive=True))
    def event(self,kind,**kwargs):append(self.events,dict(kind=kind,at=self.t(),**kwargs))
    def sampler(self):
        watchdog=now();last_check=now()
        with (self.out/'series.jsonl').open('w',encoding='utf-8') as f:
            while not self.stop.is_set():
                try:
                    begin=now()
                    z=counters(self.tree())
                    if now()-last_check>=1:
                        guard()
                        last_check=now()
                    if z['private']>2200*1024**2:raise RuntimeError('2.2 GiB private guard')
                    z.update(at=self.t(),phase=self.phase,sampleMs=ms(begin))
                    f.write(encode(z));f.flush()
                    self.stop.wait(.5 if self.slow else .10)
                except psutil.NoSuchProcess:return
                except BaseException as e:
                    if self.p.poll() is None:
                        self.error=str(e)
                        self.p.kill()
                    return
    def mark(self,phase):
        self.check()
        self.phase=phase
        tr=self.tree()
        z=counters(tr)
        try:z['privateWS']=sum(p.memory_full_info().uss for p in tr)
        except (psutil.AccessDenied,psutil.NoSuchProcess):z['privateWS']=None
        self.event('mark',name=phase,**z)
    def check(self):
        if self.error:raise RuntimeError(self.error)
        if self.p.poll() is not None:raise RuntimeError('process exited, rc='+str(self.p.returncode))
    def wait(self,predicate,why,seconds=15,delay=.015):
        start=now()
        while True:
            self.check()
            value=predicate()
            if value:return value
            if now()-start>=seconds:raise TimeoutError(why)
            time.sleep(delay)
    def go(self):
        user.SetCursorPos(user.GetSystemMetrics(0)-2,user.GetSystemMetrics(1)-2)
        self.t0=now()
        self.p=subprocess.Popen([str(self.binary),*map(str,self.args)],cwd=self.cwd,env=self.env)
        self.obs=psutil.Process(self.p.pid)
        self.th=threading.Thread(target=self.sampler,daemon=True); self.th.start()
        self.event('launch',pid=self.p.pid)
        self.h=self.wait(lambda:hwnd(self.p,self.app),'visible titled window')
        self.event('window',caption=title(self.h),hwnd=self.h,pid=pid(self.h))
        need(Path(self.obs.exe()).samefile(self.binary),'unexpected process image')
        user.SetForegroundWindow(self.h)
        self.wait(self.front,'foreground window')
        need(user.MoveWindow(self.h,0,0,min(998,user.GetSystemMetrics(0)),min(671,user.GetSystemMetrics(1)),1),'move to origin')
        self.x,self.y,self.width,self.height,dpi=geometry(self.h)
        self.event('placedInitial',x=self.x,y=self.y,width=self.width,height=self.height,dpi=dpi)
        need(self.width>=800 and self.height>=540 and dpi==96,'desktop geometry')
    def front(self):return self.h and user.GetForegroundWindow()==self.h and pid(self.h)==self.p.pid
    def focus(self):
        self.check()
        need(self.front(),'target lost foreground')
    def key(self,*chords):
        self.focus()
        dispatch(*chords)
    def frame(self):
        self.focus()
        x,y,w,h,dpi=geometry(self.h)
        need(x>=0 and y>=0 and x+w<=user.GetSystemMetrics(0) and y+h<=user.GetSystemMetrics(1),'client outside display')
        return ImageGrab.grab((x,y,x+w,y+h))
    def screen(self,name,image=None):
        if image is None:image=self.frame()
        path=self.out/(name+'.png');image.save(path)
        self.event('frame',name=name,sha=sha(path.read_bytes()))
    def log(self):
        return '\n'.join((read(f) or b'').decode('utf-8','replace') for f in (self.install/'data/logs').glob('*.log'))
    def state(self):
        try:return json.loads(read(self.session) or b'{}')
        except ValueError:return {}
    def regular(self):
        if not self.nx:return
        seen=0; white=0
        def appeared():
            nonlocal seen,white
            f=self.frame()
            seen+=1
            color=f.getpixel((self.width-30, self.height-90))
            if color==(255,255,255):white+=1
            # 171717 canvas and text in the first few lines, or an empty vault.
            hastext=any(v>195 for v in f.crop((275,84,self.width-30,289)).convert('L').getextrema()[1:])
            if (color==(23,23,23) or f.getpixel((self.width-30,300))==(23,23,23)) and (not self.initial or hastext):return f
        image=self.wait(appeared,'Graphite canvas with ink')
        self.event('firstBody',samples=seen,whitePixelSamples=white)
        return image
    def watch(self,s,why='copy'):
        def equal():
            txt=clip()
            return txt is not None and txt==s
        self.wait(equal,why)
    def copy(self,expected,name='selectCopy'):
        seed();start=now()
        self.key('ctrl+a','ctrl+c')
        self.watch(expected,name)
        self.event(name,elapsed=ms(start),bytes=len(expected.encode('utf-8')))
        self.key('ctrl+end')
    def ping(self):
        start=now()
        ok=user.SendMessageTimeoutW(self.h,0,0,0,2,15000,None)
        self.event('ping',elapsed=ms(start),phase=self.phase)
        need(ok,'unresponsive WM_NULL')
    def until_log(self,pat,label,offset=0):
        regex=re.compile(pat);t=now()
        while True:
            self.check()
            value=regex.search(self.log()[offset:])
            if value:return value
            self.ping()
            if ms(t)>240000:raise TimeoutError(label)
            time.sleep(.25)
    def close(self):
        self.mark('shutdown');self.focus()
        t=now()
        need(user.PostMessageW(self.h,16,0,0),'WM_CLOSE')
        rc=self.p.wait(15)
        self.event('exit',rc=rc,elapsed=ms(t),launchToExit=self.t())
        need(rc==0,'shutdown result')
    def finish(self):
        self.stop.set()
        if hasattr(self,'th'):self.th.join(3)
        if self.p and self.p.poll() is None:
            try:self.screen('failed')
            except Exception:pass
            self.p.kill();self.p.wait(10)
            self.event('driverStop',reason=self.error)
        if self.nx:
            logs=self.log()
            if logs:(self.out/'app.log').write_text(logs[-180000:],encoding='utf-8')
            files={str(f.relative_to(self.install)):f.stat().st_size for f in (self.install/'data').rglob('*') if f.is_file()}
            self.event('fileInventory',files=files)
            if self.session.exists():shutil.copyfile(self.session,self.out/'final-session.json')

"""Minimal adapter for the unchanged post-S6 scale census. Restrict to a synthetic pair."""
import ctypes as C,time
SIZE=C.c_size_t
P=C.c_void_p
U=C.c_uint32
kernel=C.windll.kernel32
def fn(lib,name,restype,*args):
    f=getattr(lib,name)
    f.restype=restype
    f.argtypes=args
    return f
fn(kernel,'OpenProcess',P,U,U,U)
fn(kernel,'CloseHandle',U,P)
now=time.perf_counter
def ms(t):return (now()-t)*1e3
def need(test,label):
 if not test:raise RuntimeError(label)
if __name__=='__main__':
    from census import census
    from types import SimpleNamespace
    import os,sys,json
    from pathlib import Path
    _,target,binary,vault,expected,phase=sys.argv
    image=Path(binary).resolve(strict=True)
    vault=Path(vault).resolve(strict=True)
    root=Path(os.environ['RUNNER_TEMP']).resolve(strict=True)
    need(image.is_relative_to(root) and image.name=='nxmd.exe' and image.parent.name=='app' and vault==image.parent.parent/'Fieldwork','non-disposable target')
    import hashlib
    need(hashlib.sha256(image.read_bytes()).hexdigest()==expected.lower(),'pin')
    process=kernel.OpenProcess(0x1000,0,int(target))
    need(process,'image access')
    try:
        cap=U(32768)
        path=C.create_unicode_buffer(cap.value)
        need(fn(kernel,'QueryFullProcessImageNameW',U,P,U,P,P)(process,0,path,C.byref(cap)) and image.samefile(path.value),'target identity')
        def handles():
            count=U()
            need(fn(kernel,'GetProcessHandleCount',U,P,P)(process,C.byref(count)),'count')
            return count.value
        def emit(k,**kw):
            need(k=='census','census unavailable')
            print(json.dumps(dict(pid=int(target),**kw)))
        census(SimpleNamespace(p=SimpleNamespace(pid=int(target)),vault=vault,phase=phase,obs=SimpleNamespace(num_handles=handles),event=emit))
    finally:kernel.CloseHandle(process)


"""Read the running trial process's handle table. Do not retain, modify or close its handles.
Use a duplicate only to obtain a type name and classify local files inside the disposable vault.
Keep all external path strings out of the evidence.
"""
# Adapted from the retained 0.5 and efficiency handle controls.
import ctypes as C,time,json,sys
P,U,SIZE = C.c_void_p,C.c_uint32,C.c_size_t
kernel = C.windll.kernel32
now = time.perf_counter
ms = lambda t: 1000*(now()-t)
def need(x,message):
    if not x: raise RuntimeError(message)
def fn(module,name,result,*args):
    f=getattr(module,name)
    f.argtypes=args
    f.restype=result
    return f
fn(kernel,'OpenProcess',P,U,U,U)
fn(kernel,'CloseHandle',U,P)
fn(kernel,'QueryFullProcessImageNameW',U,P,U,P,P)
fn(kernel,'GetProcessHandleCount',U,P,P)
from collections import Counter
import os

class Entry(C.Structure):
    _fields_=[('value',P),('refs',SIZE),('ptrs',SIZE),('access',U),('kind',U),('attributes',U),('reserved',U)]
class NativeString(C.Structure):
    _fields_=[('length',C.c_ushort),('capacity',C.c_ushort),('ptr',P)]
query=fn(C.windll.ntdll,'NtQueryInformationProcess',C.c_long,P,U,P,U,P)
object_type=fn(C.windll.ntdll,'NtQueryObject',C.c_long,P,U,P,U,P)
dup=fn(kernel,'DuplicateHandle',U,P,P,P,P,U,U,U)
file_type=fn(kernel,'GetFileType',U,P)
file_name=fn(kernel,'GetFinalPathNameByHandleW',U,P,P,U,U)

def census(pid,exe,root,phase):
    def event(tag,**values):
        print(json.dumps(dict(tag=tag,pid=pid,**values)))
    def count_handles():
        n=U()
        need(kernel.GetProcessHandleCount(target,C.byref(n)),'handle count')
        return n.value
    t=now()
    target=kernel.OpenProcess(0x440,0,pid)
    if not target:return event('censusUnavailable',error='access')
    try:
        img=C.create_unicode_buffer(32768)
        n=U(len(img))
        need(kernel.QueryFullProcessImageNameW(target,0,img,C.byref(n)) and img.value.casefold()==exe.casefold(),'image changed')
        table=C.create_string_buffer(1024**2)
        used=U()
        before=count_handles()
        status=query(target,51,table,len(table),C.byref(used))
        if status<0:return event('censusUnavailable',status=status)
        count=SIZE.from_buffer(table).value
        need(count*C.sizeof(Entry)+16<=len(table),'invalid snapshot')
        arr=(Entry*count).from_buffer(table,16)
        kinds={};vault=0;named=0;disk=Counter()
        base=root.casefold()
        for e in arr:
            if e.kind in kinds and kinds[e.kind]!='File':continue
            temporary=P()
            if not dup(target,e.value,P(-1),C.byref(temporary),0,0,2):continue
            try:
                if e.kind not in kinds:
                    buf=C.create_string_buffer(8192)
                    if object_type(temporary,2,buf,len(buf),C.byref(used))>=0:
                        s=NativeString.from_buffer(buf)
                        if s.ptr and 0<s.length<512 and C.addressof(buf)<=s.ptr<=C.addressof(buf)+len(buf)-s.length:
                            kinds[e.kind]=C.wstring_at(s.ptr,s.length//2)
                if kinds.get(e.kind)=='File' and file_type(temporary)==1:
                    b=C.create_unicode_buffer(1024)
                    z=file_name(temporary,b,len(b),0)
                    if 0<z<len(b):
                        named+=1
                        f=b.value.removeprefix('\\\\?\\').casefold()
                        family='other'
                        if f==base or f.startswith(base+os.sep):
                            family='external parent'
                            vault+=1
                        elif f.endswith(('.ttf','.ttc','.otf','.otc')): family='font'
                        elif f.endswith('.md'): family='Markdown'
                        elif f.startswith(os.path.dirname(exe).casefold()+os.sep): family='portable'
                        elif f.startswith(os.path.dirname(root).casefold()+os.sep): family='other fixture'
                        disk[family]+=1
            finally:kernel.CloseHandle(temporary)
        classes=Counter(kinds.get(e.kind,'unknown-'+str(e.kind)) for e in arr)
        event('census',before=before,after=count_handles(),count=count,classes=classes,
                diskResolved=named,diskKinds=disk,vaultFilesOrDirs=vault,stage=phase,elapsed=ms(t))
    finally:kernel.CloseHandle(target)

if __name__=="__main__": census(int(sys.argv[1]),*sys.argv[2:])

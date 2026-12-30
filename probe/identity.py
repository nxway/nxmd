"""Observe path and live-handle identity on this job's disposable drive."""
from ctypes import *
from ctypes.wintypes import HANDLE,DWORD,BOOL,LPCWSTR
import os,json,sys,platform,uuid
from pathlib import Path
k=WinDLL("kernel32",use_last_error=True)
create=k.CreateFileW
create.restype=HANDLE
create.argtypes=[LPCWSTR,DWORD,DWORD,c_void_p,DWORD,DWORD,HANDLE]
def func(name,*args):
 fn=getattr(k,name)
 fn.argtypes=[HANDLE,*args];fn.restype=BOOL
 return fn
legacy=func("GetFileInformationByHandle",c_void_p)
ext=func("GetFileInformationByHandleEx",DWORD,c_void_p,DWORD)
close=func("CloseHandle")
dest=Path(sys.argv[2])
def emit(**d):
 with dest.open('a') as f:print(json.dumps(d),file=f)
def handle(p):
 h=create(str(p),128,7,None,3,0x2200000,None)
 if h==HANDLE(-1).value:raise WinError(get_last_error())
 return h
def observe(tag,p=None,h=None):
 own=h is None
 if own:h=handle(p)
 info=create_string_buffer(52)
 e=create_string_buffer(24)
 status=ext(h,18,e,24)
 err=get_last_error() if not status else 0
 ok=legacy(h,info)
 error=get_last_error() if not ok else 0
 toN=lambda a:int.from_bytes(a,'little')
 name=create_unicode_buffer(40); serial=DWORD()
 vol=func('GetVolumeInformationByHandleW',c_void_p,DWORD,POINTER(DWORD),c_void_p,c_void_p,c_void_p,DWORD)
 volume=vol(h,None,0,byref(serial),None,None,name,40)
 volerr=0 if volume else get_last_error()
 st=create_string_buffer(24)
 std=ext(h,1,st,24)
 stderr=0 if std else get_last_error()
 final=create_unicode_buffer(32768)
 full=func('GetFinalPathNameByHandleW',c_void_p,DWORD,DWORD)
 result=full(h,final,32768,1)
 guid=final.value[:48] if result else get_last_error()
 emit(tag=tag,fs=name.value,vs=serial.value,verr=volerr,standard=stderr,deleted=st.raw[20],guid=guid,links=toN(info[40:44]),modernOk=status,modernError=err,modern=e.raw.hex(),legacyOk=ok,legacyError=error,volume=toN(info[28:32]),index=(toN(info[44:48])<<32)+toN(info[48:52]),creation=toN(info[4:12]),attributes=toN(info[:4]))
 if own:close(h)
base=Path(sys.argv[1])
root=base/"ART WORK"
root.mkdir()
emit(platform=platform.platform(),version=platform.version())
observe('root',root)
observe('root_repeat',root)
for typ in ['file','directory']:
 a,b,c=(root/f'{typ}{i}.md' for i in range(3))
 def make(p):
  if typ=='file':p.write_bytes(b'Hello')
  else:p.mkdir()
 make(a);make(b)
 h=handle(a)
 observe(typ+'_A',h=h)
 observe(typ+'_A_again',a)
 observe(typ+'_B',b)
 a.rename(c)
 observe(typ+'_moved_C',c)
 observe(typ+'_live_C',h=h)
 make(a)
 observe(typ+'_new_A',a)
 close(h)
 b.rename(a/'moved' if typ=='directory' else root/'directory-place.md')
 if typ=='directory':
  f=root/'file2.md'
  orig=handle(f)
  observe('before_cross',h=orig)
  f.rename(a/f.name)
  observe('after_cross',a/f.name)
  observe('live_cross',h=orig)
  close(orig)
  for n in range(10):
   d=a/'replaced'
   d.write_bytes(b'copy')
   observe('same_path_'+str(n),d)
   d.unlink()
observe('root_final',root)
for n in range(3):
 destfile=root/'session.json'
 stage=root/('new-staged-payload-000000000'+str(n)+'.tmp')
 stage.write_bytes(b'checked')
 keep=handle(stage)
 observe('stage_'+str(n),h=keep)
 os.replace(stage,destfile)
 observe('installed_'+str(n),destfile)
 observe('live_'+str(n),h=keep)
 close(keep)
for typ in ['file','directory']:
 src=root/('Short'+typ)
 mv=root/('Some long and different name for the '+typ)
 make(src)
 h=handle(src)
 observe('short_'+typ,h=h)
 src.rename(mv)
 observe('long_'+typ,mv)
 observe('long_live_'+typ,h=h)
 make(src)
 observe('replaced_'+typ,src)
 close(h)
replace=func("ReplaceFileW",LPCWSTR,LPCWSTR,DWORD,c_void_p,c_void_p)
replace.argtypes=[LPCWSTR,LPCWSTR,LPCWSTR,DWORD,c_void_p,c_void_p]
for n in range(2):
 text=root/'tiny.md'
 text.write_bytes(b'old')
 stage=root/'stage with quite a bit of text.tmp'
 stage.write_bytes(b'new')
 witness=handle(stage)
 before=handle(text)
 stage.rename(a/'staged')
 observe('staged',h=witness)
 ok=replace(str(text),str(a/'staged'),str(root/f'backup{n}'),0,None,None)
 if not ok:
  emit(error=get_last_error())
  close(witness);close(before)
  break
 observe('installed',text)
 observe('witness',h=witness)
 observe('old',h=before)
 close(witness);close(before)

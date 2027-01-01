"""Defensive checks of the authenticated package and locked build inputs.
Only fixture bytes and public dependency metadata may leave the runner.
"""
from pathlib import Path
import hashlib, json, os, struct, subprocess as sp, sys, tempfile, tomllib, urllib.request, zipfile
base=Path("results")
out=base/"security"
out.mkdir()
def emit(key,obj):
    (out/(key+".json")).write_text(json.dumps(obj, indent=2),encoding="utf-8")
    print("REPORT",key,json.dumps(obj,ensure_ascii=True),flush=True)
def require(value,reason):
    if not value: raise ValueError(reason)
def checked(cmd,**kw):
    return sp.check_output(cmd,text=True,encoding="utf-8",errors="replace",**kw)
def sha(b): return hashlib.sha256(b).hexdigest()
def static():
    pin=json.loads((base/"current.json").read_bytes())
    original=json.loads(Path("verification/pin.json").read_bytes())
    require(all(pin[k]==v for k,v in original.items()) and pin["aggregateConclusion"]=="success" and pin["aggregateAttempt"]==2 and pin["attempt"]==1,"run mismatch")
    root=Path('current')
    exe=(root/'nxmd.exe').read_bytes()
    require(sha(exe)==pin['exe'] and exe[:2]==b'MZ','image changed')
    start=struct.unpack_from('<I',exe,60)[0]
    require(exe[start:start+4]==b'PE\0\0','PE signature')
    off=start+24
    machine,sections=struct.unpack_from('<HH',exe,start+4)
    require(machine==0x8664 and struct.unpack_from('<H',exe,off)[0]==523,'x64')
    flags=struct.unpack_from('<H',exe,off+70)[0]
    opt=struct.unpack_from('<H',exe,start+20)[0]
    wx=[]
    for i in range(sections):
        p=off+opt+40*i
        c=struct.unpack_from('<I',exe,p+36)[0]
        if c&0xa0000000==0xa0000000: wx.append(exe[p:p+8].rstrip(b'\x00').decode('ascii','replace'))
    bits={k:bool(flags & n) for k,n in [('ASLR',64),('highEntropyVA',32),('NX',256),('CFG',16384)]}
    members=sorted(t.name for t in root.iterdir())
    extras=[s for s in members if s!='nxmd.exe' and Path(s).suffix.lower() not in {'.txt','.html','.md','.json'}]
    signed=struct.unpack_from('<II',exe,off+112+4*8)[1]>0
    emit('PE',dict(**bits,certificateTable=signed,extraMembers=extras,writeExecute=wx,count=len(members),exe=sha(exe),zip=pin["zip"]))
    require(not wx and bits["ASLR"] and bits["NX"] and not signed and not extras and len(members)==18,'package hardening or content mismatch')
require(os.environ['RUNNER_ENVIRONMENT']=='github-hosted','disposable host only')
static()

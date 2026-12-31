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
    require(all(pin[k]==v for k,v in original.items()) and pin["originalConclusion"]=="success","run mismatch")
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
def tests():
    log=out/'locked-windows.log'
    with log.open('wb') as f:
        res=sp.run(['cargo','test','--locked','--no-default-features'],stdout=f,stderr=sp.STDOUT)
    lines=log.read_text(errors="replace").splitlines()
    emit('locked',{'results':[l for l in lines if l.startswith('test result:')], 'failure':[l for l in lines if 'FAILED' in l][:20]})
    require(res.returncode==0 and any('test result: ok' in l for l in lines),'locked test failure')
def audit():
    dbsha='3231c6234257742c4c9db43aa07cf9eaad7f9279'
    with tempfile.TemporaryDirectory() as t:
        temp=Path(t)
        url='https://github.com/rustsec/rustsec/releases/download/cargo-audit/v0.23.0/cargo-audit-x86_64-pc-windows-msvc-v0.23.0.zip'
        data=urllib.request.urlopen(url,timeout=60).read()
        require(sha(data)=='aafeb61206730029601a72e669a12231f8674427e6248d02f6cb382cb36d56b4','tool integrity')
        arc=temp/'tool.zip'
        arc.write_bytes(data)
        tool=temp/'cargo-audit.exe'
        with zipfile.ZipFile(arc) as z:
            fn,=[n for n in z.namelist() if Path(n).name=='cargo-audit.exe']
            tool.write_bytes(z.read(fn))
        print(checked([tool,'audit','--version']).strip())
        db=temp/'db'
        checked(['git','init','-q',db])
        checked(['git','-C',db,'fetch','--quiet','--depth=1','https://github.com/RustSec/advisory-db.git',dbsha])
        checked(['git','-C',db,'checkout','--detach','-q','FETCH_HEAD'])
        require(checked(['git','-C',db,'rev-parse','HEAD']).strip()==dbsha,'advisory source')
        raw=sp.run([tool,'audit','--db',db,'--no-fetch','--json'],capture_output=True)
        if not raw.stdout: print(raw.stderr.decode(errors='replace')[-1000:])
        result=json.loads(raw.stdout)
        (out/'cargo-audit.json').write_bytes(raw.stdout)
        cmd=['cargo','tree','--locked','--target','x86_64-pc-windows-msvc','-p','nxmd','--prefix','none','--format','{p}']
        deps={}
        for edge in ['normal','normal,build']:
            lines=checked(cmd+['--edges',edge],stderr=sp.DEVNULL).splitlines()
            deps[edge]={tuple(a.split()[:2]) for a in lines}
        def summary(x):
            p=x['package']; a=x['advisory']; k=(p['name'],'v'+p['version'])
            scope='runtime graph' if k in deps['normal'] else 'Windows build graph' if k in deps['normal,build'] else 'outside Windows default graph'
            return [a['id'],p['name'],p['version'],scope,a['title']]
        vul=result['vulnerabilities']['list']
        v=[summary(x)for x in vul]
        warn={k:[summary(x) if x.get('advisory') else [x['package']['name'],x['package']['version']] for x in vals] for k,vals in result['warnings'].items()}
        emit('advisories',dict(db=dbsha,packages=len(tomllib.loads(Path('Cargo.lock').read_text())['package']),windows=len(deps['normal']),vulns=v,warnings=warn,status=raw.returncode))
        require(not v and raw.returncode==0,'advisories require review')
require(os.environ['RUNNER_ENVIRONMENT']=='github-hosted','disposable host only')
failed=[]
for fun in [static,tests,audit]:
    try: fun()
    except Exception as e:
        print("INCOMPLETE",fun.__name__,type(e).__name__,str(e)[:320]); failed.append(fun.__name__)
require(not failed,'review checks '+str(failed))

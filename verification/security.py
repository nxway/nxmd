"""Defensive checks of the authenticated package and locked build inputs.
Only fixture bytes and public dependency metadata may leave the runner.
"""
from pathlib import Path
import hashlib, json, os, struct, subprocess as sp, sys, tempfile, tomllib, urllib.request, zipfile
base=Path("results")
out=base/"security"
out.mkdir(parents=True)
def emit(key,obj):
    (out/(key+".json")).write_text(json.dumps(obj, indent=2),encoding="utf-8")
    print("REPORT",key,json.dumps(obj,ensure_ascii=True),flush=True)
def require(value,reason):
    if not value: raise ValueError(reason)
def checked(cmd,**kw):
    return sp.check_output(cmd,text=True,encoding="utf-8",errors="replace",**kw)
def sha(b): return hashlib.sha256(b).hexdigest()
def audit():
    dbsha='bd8e9a5389d07533b1467deb732f839417655237'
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
        old=temp/'before'
        old.mkdir()
        (old/'Cargo.lock').write_bytes(sp.check_output(['git','show','HEAD^:Cargo.lock']))
        earlier=sp.run([tool,'audit','--db',db,'--no-fetch','--json'],cwd=old,capture_output=True)
        (out/'before.json').write_bytes(earlier.stdout)
        hist=json.loads(earlier.stdout)
        ids=[x['advisory']['id'] for x in hist['vulnerabilities']['list']]
        print('PRIOR',len(ids),sorted(ids))
        require(earlier.returncode!=0 and 'RUSTSEC-2026-0752' in ids,'missing prior finding')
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
        require(not warn.get('unsound') and not warn.get('yanked'), 'unsound or yanked dependency')
        require(deps['normal'] and ('heapless','v0.9.4') in deps['normal'], 'Windows graph')
        for k,vals in deps.items():
            (out/(k+'.txt')).write_text('\n'.join(' '.join(t) for t in sorted(vals)))
require(os.environ['RUNNER_ENVIRONMENT']=='github-hosted','disposable host only')
require(checked(['git','rev-parse','HEAD']).strip()=='d32a0bcfa421a0929a910f34998791b5a271b8f3','wrong product')
require(sha(Path('Cargo.lock').read_bytes().replace(b'\r\n',b'\n'))=='ed2397610be9673a9e1bf46e16252a2c8554f879d0f80e6ecd771a157705b17b','lockfile contents')
audit()

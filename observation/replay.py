"""Rescore locally decrypted originals. Never rewrite a PML, CSV or receipt."""
import argparse, csv, hashlib, json, subprocess, sys
from pathlib import Path
from tempfile import TemporaryDirectory
from score import score

def load(path):
    return json.loads(path.read_bytes())

def verify(ok,reason):
    if not ok:
        raise ValueError(reason)

def replay(raw,proof):
    result={}
    pin=load(proof/'pin.json')
    meta=load(proof/'target.json')
    manifest=load(proof/'package.json')
    sentinel=load(proof/'qualification-complete.json')
    verify(pin['source']==meta['source']==manifest['commit'] and pin['run']==meta['sourceRun'] and pin['id']==meta['artifact'],'source')
    verify(pin['archive']==meta['zip'].lower() and pin['executable']==meta['sha256'].lower()==manifest['executable_sha256'].lower(),'pin')
    verify(hashlib.file_digest((raw/'raw.zip').open('rb'),'sha256').hexdigest()==load(proof/'digests.json')[0]['Hash'].lower(),'raw.zip')
    result['driver']=meta['driver']
    result['submission']=meta['run']
    result['pin']=pin
    result['observer']=load(raw/'observer.json')
    verify(result['observer']['sha256'].lower()=='aa0b10e936feea464348695f8a85a2dcafd2cb3dabd1d47d8a57e7594783b27b'
           and result['observer']['status']=='Valid' and result['observer']['version']=='4.13','tool')
    for kind in ('qualification','product'):
        folder=raw/kind
        prior=load(proof/(kind+'.json'))
        spec=load(folder/'spec.json')
        verify(not any(s.endswith(('Error','error')) for s in spec),'observer error')
        if kind=='qualification':
            verify(spec['stopped']<spec['exported']<sentinel['completedUtc'] and not prior['issues'],'preflight')
        else:
            verify(sentinel['completedUtc']<spec['arm'],'launch sequence')
        out={};issues=[]
        with TemporaryDirectory() as work:
            scratch=Path(work)
            score(folder,spec,out,issues,scratch)
            verify(not issues,str(issues))
            verify(out['hashes']==prior['hashes'],'PML/CSV digest')
            if kind=='product':
                verify((scratch/'monitor-writes.csv').read_bytes()==(folder/'monitor-writes.csv').read_bytes(),'filtered rows')
                subprocess.run([sys.executable,str(Path(__file__).resolve().parents[1]/'scripts/footprint/destinations.py'),
                                str(scratch),spec['data'],spec['vault']],check=True)
                verify(load(scratch/'destinations.json')==load(folder/'destinations.json'),'destination assessment')
        for a in out['actors'].values():
            if isinstance(a['renames'],list):a['renames']=len(a['renames'])
        out['clocks']={k:spec[k] for k in ('arm','idle','stopRequest','stopped','exported')}
        for a in spec['actors']:
            keys=('start','exitUtc','observedUtc','progress','tree','inputUtc','autosavedUtc','consentUtc','upgradedUtc','publishedUtc','finalHex','window','moveUtc','moveTimings','requestMs','movePublications','moveAcknowledgedUtc','etwFile','etwRegistry')
            out['actors'][a['role']]['evidence']={k:a[k] for k in keys if k in a}
            if 'files' not in a:
                role=a['role']
                verify(a['sha256'].lower()==pin['executable'] and a['etwFile'] and a['etwRegistry'],'product identity or ETW')
                verify((raw/(role+'-source.md')).read_bytes()==b'controlledx','autosave')
                verify((raw/(role+'-hidden.md')).read_bytes()==b'untouched','hidden note')
                verify((raw/(role+'-backup.json')).read_bytes()==(raw/'legacy.json').read_bytes(),'legacy backup')
                if role=='upgrade':verify(bytes.fromhex(a['originalHex'])==b'controlled','source')
        result[kind]=out
    verify(result['product']['streams']['main']['first']>result['qualification']['streams']['main']['last'],'unexpected recording order')
    verify((raw/'upgrade-session.json').read_bytes()==(raw/'restart-session.json').read_bytes(),'restart altered session')
    legacy=load(raw/'legacy.json')
    verify(legacy==dict(vault=spec['vault'],tabs=['Trace.md'],active=0),'legacy')
    paths=['upgraded.json','upgrade-session.json','restart-session.json']
    if pin['version']==3:
        paths[1:1]=['expanded.json','moved.json']
        verify((raw/'moved.json').read_bytes()==(raw/'restart-session.json').read_bytes(),'window or session changed')
        before,after=spec['actors'][1:3]
        verify(len(before['movePublications'])==1 and before['movePublications'][0]-before['requestMs']>=350,'settle')
        display=before['before']['display']
        for who in (before,after):
            geom=who['window']
            verify(geom['normal'] and geom['display']==display and geom['dpi']>0,'monitor')
            scale=lambda n:(n*geom['dpi']+48)//96
            verify((geom['left'],geom['top'],geom['width'],geom['height'])==
                   (geom['work']['Left']+scale(52),geom['work']['Top']+scale(36),scale(672),scale(436)),'geometry')
    vault_key=load(raw/'upgrade-session.json')['vault']['explorer'][0]['identity']
    for file in paths:
        session=load(raw/file)
        expected=dict(version=pin['version'],vault=dict(current=spec['vault'],explorer=[]),recent=[],tabs=['Trace.md'],active=0,sidebar_width=256.,sidebar_visible=True)
        if pin['version']==3:
            expected['window']=None if file in ('upgraded.json','expanded.json') else dict(
                x=52,y=36,width=672,height=436,maximized=False,display=display)
        if file!='upgraded.json':
            marker=session['vault']['explorer'][0]['identity']
            verify(marker==vault_key and len(bytes.fromhex(marker))==32,'vault identity')
            expected['vault']['explorer']=[dict(root=spec['vault'],identity=marker,expanded=['Nested'])]
        verify(expected==session,'session')
    result['qualificationComplete']=sentinel
    result['scorer']=hashlib.file_digest(Path(__file__).with_name('score.py').open('rb'),'sha256').hexdigest()
    result['etw']=spec['etw']
    return result

if __name__=='__main__':
    a=argparse.ArgumentParser()
    a.add_argument('raw',type=Path)
    a.add_argument('results',type=Path)
    x=a.parse_args()
    print(json.dumps(replay(x.raw,x.results),indent=2))

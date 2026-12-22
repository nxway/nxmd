from native import *
from pathlib import Path
import tempfile
import json
import random

def normalized_source():
    # A printable fixed-byte workload with ordinary wraps and a stable ASCII suffix.
    lines=['At dawn we heard the wind move over the grass near the river.',
           'A yellow bridge crossed the road beside the station house.',
           'Footpaths lead down to the shore and back up the hillside.',
           'The streets filled up by eight, as the first boats came in.',
           '']
    block='\r\n'.join(lines)+'\r\n'
    striped=(block*22)[:4070]
    base=striped.rsplit('\r\n',1)[0]+'\r\n'
    source=base+'She took the last train across the river.'
    need(len(source)==4100 and max(map(len,source.splitlines()))<84,'size/line control')
    return source

def handed(a,expected,action):
    # Poll the public sequence first. The observer never races Ctrl+C by opening
    # a clipboard that has not advanced from the distinct seed.
    seed()
    seq=user.GetClipboardSequenceNumber()
    began=now()
    a.key(*action)
    obs=None
    while True:
        a.check()
        if user.GetClipboardSequenceNumber()!=seq:
            obs=clip()
            if obs is not None and (obs==expected or (not a.nx and obs.replace('\r\n','\n')==expected.replace('\r\n','\n') and expected.count('\n')>0)):
                return ms(began),obs!=expected
        if ms(began)>15000:
            a.event('clipboardTimeout',seedSeq=seq,nowSeq=user.GetClipboardSequenceNumber(),got=sha(obs.encode()) if obs else None,
                    expected=sha(expected.encode()),owner=user.GetClipboardOwner())
            raise TimeoutError('no matching clipboard witness')
        time.sleep(.015)

def full(a,expected,stage):
    elapsed,eol=handed(a,expected,['ctrl+a','ctrl+c'])
    a.event(stage,elapsed=elapsed,clipboardEolChanged=eol)
    a.key('ctrl+end')

def fixture(root,app,text):
    subtree=root/'vault'
    subtree.mkdir(parents=True)
    file=subtree/'Note.md'
    file.write_bytes(text.encode())
    env={k:str(root/k) for k in ['LOCALAPPDATA','APPDATA','TEMP','TMP']}
    for directory in env.values():Path(directory).mkdir()
    if app in ('S5','S6'):return subtree,file,root/'app',(),env
    known=json.loads(Path('receipts/rivals.json').read_bytes())[app]
    if 'unavailable' in known:raise RuntimeError('unavailable '+known['unavailable'])
    binary=Path(known['path'])
    need(sha(binary.read_bytes())==known['sha'].lower(),'rival binary identity')
    if app=='NP':return subtree,file,binary,[file],env
    if app=='NPP':
        dst=root/'npp'
        shutil.copytree(binary.parent,dst)
        exe=dst/binary.name
        need(sha(exe.read_bytes())==known['sha'].lower(),'portable copy')
        return subtree,file,exe,['-multiInst','-nosession',file],env
    # Fresh Obsidian-only user-data directory. No extensions and no first-run account.
    profile=root/'APPDATA'/'obsidian'
    profile.mkdir()
    save(profile/'obsidian.json',{'vaults':{'8a77bddfabb73120':{'path':str(subtree),'ts':int(time.time()*1000),'open':True}},'updateDisabled':True})
    ws=subtree/'.obsidian';ws.mkdir()
    save(ws/'app.json',{'showUnsupportedFiles':False,'promptDelete':True})
    leaf=dict(id='8047991a01b713ce',type='leaf',state=dict(type='markdown',state=dict(file=file.name,mode='source',source=False),title=file.stem,icon='lucide-file'))
    tabs=dict(id='00f055433d4f84b9',type='tabs',children=[leaf])
    main=dict(id='e8b03952eec42e70',type='split',direction='vertical',children=[tabs])
    save(ws/'workspace.json',dict(main=main,active=leaf['id'],lastOpenFiles=[]))
    return subtree,file,binary,['--user-data-dir='+str(profile)],env

def compare(label,app,idx,root,out):
    base=normalized_source()
    vault,path,binary,args,env=fixture(root/label,app,base)
    a=App(label,binary,vault,out/label,[path.name],app,False,args,env)
    try:
        a.go()
        # Match client pixels and source. Native chrome, default font and sidebar remain app-specific.
        need(user.MoveWindow(a.h,0,0,998,671+612-a.height,1),'matched resize')
        a.x,a.y,a.width,a.height,dpi=geometry(a.h)
        a.event('placed',x=a.x,y=a.y,width=a.width,height=a.height,dpi=dpi)
        need((a.width,a.height,dpi)==(982,612,96),'unequal native client')
        # Same exact-copy preflight for all. No typing before matching the sole note.
        t=now()
        seed()
        attempts=0
        while True:
            attempts+=1
            seq=user.GetClipboardSequenceNumber()
            a.key('ctrl+a','ctrl+c')
            for _ in range(10):
                time.sleep(.015)
                if user.GetClipboardSequenceNumber()!=seq:
                    found=clip()
                    if found==base or (found and not a.nx and found.replace('\r\n','\n')==base.replace('\r\n','\n')):break
            else:
                if ms(t)>12000:raise TimeoutError('no matching source in current editor')
                continue
            break
        a.event('editable',elapsed=ms(t),attempts=attempts,clipboardEolChanged=found!=base)
        a.key('ctrl+end')
        expected=base
        steps=100
        def edit(i):
            nonlocal expected
            char=chr(97+i%26)
            began=now()
            elapsed,_=handed(a,char,['ctrl+end','shift+left',char,'shift+left','ctrl+c'])
            a.event('editCopy',iteration=i,elapsed=elapsed,warmup=i<=10)
            expected=expected[:-1]+char
            time.sleep(max(0,.2-(now()-began)))
        edit(1)
        a.event('firstEdit')
        for i in range(2,11):edit(i)
        full(a,expected,'warmCopy')
        a.key('ctrl+s')
        a.wait(lambda:read(path)==expected.encode(),'warm save')
        time.sleep(3)
        a.mark('comparable-start')
        a.slow=True
        time.sleep(10)
        a.slow=False
        a.mark('comparable-end')
        a.screen('comparable')
        a.mark('input')
        for i in range(11,steps+11):edit(i)
        a.mark('input-end')
        full(a,expected,'editedCopy')
        t=now();a.key('ctrl+s')
        a.wait(lambda:read(path)==expected.encode(),'final save')
        a.event('save',elapsed=ms(t))
        a.mark('after-save')
        if a.nx:
            a.wait(lambda:active_path(a,path.name),'active session')
        descendants=[p for p in a.tree() if p.pid!=a.p.pid]
        a.close()
        if descendants:
            _,alive=psutil.wait_procs(descendants,timeout=10)
            a.event('remainingChildren',pids=[p.pid for p in alive])
        need(path.read_bytes()==expected.encode(),'integrity: competitor file')
        a.event('oracle',initial=sha(base.encode()),bytes=len(base),after=sha(expected.encode()))
    finally:
        if sys.exc_info()[0]:
            data=read(path)
            a.event('failureBytes',sha=sha(data) if data else None,expected=sha(expected.encode()) if 'expected' in locals() else None,
                    crlf=data.count(b'\r\n') if data else None,lf=data.count(b'\n') if data else None)
        a.finish()

def active_path(a,name):
    x=a.state()
    return x.get('version')==5 and x['tabs'][x['active']]==name

def compare_all(run,root,out):
    # Rotate positions, alternate directions. If one app fails the content preflight, exclude that app only.
    unqualified=set()
    for i,order in enumerate([['S5','NPP','OB','NP','S6'],['S6','NP','OB','NPP','S5'],['OB','S5','S6','NP','NPP']]):
        for app in order:
            if app in unqualified:continue
            label=f'{app}-reference-{i}'
            run(label,compare,app,i,root,out)
            if not (out/label/'events.jsonl').is_file() or '"kind":"oracle"' not in (out/label/'events.jsonl').read_text(encoding='utf-8'):
                unqualified.add(app)

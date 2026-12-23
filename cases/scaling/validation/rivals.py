from native import *
from pathlib import Path
import tempfile
import json
import random

def normalized_source():
    block='The footpath turned away from the roadside toward a clearing at the edge of the city. '
    return (block*60)[:4099]+'a'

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
        # Same exact-copy preflight for all. No typing before matching the sole note.
        t=now()
        seed()
        attempts=0
        while True:
            attempts+=1
            a.key('ctrl+a','ctrl+c')
            for _ in range(10):
                time.sleep(.015)
                if clip()==base:break
            else:
                if ms(t)>12000:raise TimeoutError('no matching source in current editor')
                continue
            break
        a.event('editable',elapsed=ms(t),attempts=attempts)
        a.key('ctrl+end')
        expected=base
        steps=100
        def edit(i):
            nonlocal expected
            char=chr(97+i%26)
            seed();t=now()
            a.key('ctrl+end','shift+left',char,'shift+left','ctrl+c')
            a.watch(char,'typed character copy')
            a.event('editCopy',iteration=i,elapsed=ms(t),warmup=i<=10)
            expected=expected[:-1]+char
        edit(1)
        a.event('firstEdit')
        for i in range(2,11):edit(i)
        a.copy(expected,'warmCopy')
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
        a.copy(expected,'editedCopy')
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
    finally:a.finish()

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

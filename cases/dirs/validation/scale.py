from native import *
from census import census
from fixture import generate
import base64, random, tempfile, traceback, math
from PIL import ImageDraw

lane=sys.argv[1]
root=Path(tempfile.mkdtemp(prefix='nx-s6-',dir=os.environ['RUNNER_TEMP']))
out=Path('receipts')
out.mkdir(exist_ok=True)
save(out/'host.json',dict(run=os.environ['GITHUB_RUN_ID'],driver=os.environ['GITHUB_SHA'],
    lane=lane,image=os.environ.get('ImageVersion'),host=str(sys.getwindowsversion()),
    desktop=[user.GetSystemMetrics(0),user.GetSystemMetrics(1)],pid=os.getpid(),**memguards()))
failed=[]
def run(label,trial,*args):
    print(label,time.ctime(),flush=True)
    guard()
    try:trial(label,*args)
    except Exception as e:
        failed.append(label)
        print('incomplete:',repr(e),flush=True)
        append(out/'partial.jsonl',dict(label=label,reason=repr(e),traceback=traceback.format_exc()))
        if 'guard' in str(e) or 'integrity' in str(e):raise
    else:append(out/'verified.jsonl',dict(label=label))

def folder(label):
    p=root/label/'vault'
    p.mkdir(parents=True)
    return p

def tree_hash(p):
    data=hashlib.sha256();n=0;size=0
    for f in sorted(p.rglob('*')):
        if f.is_file():
            b=f.read_bytes();n+=1;size+=len(b)
            data.update(f.relative_to(p).as_posix().encode()+b'\0'+hashlib.sha256(b).digest())
    return dict(files=n,sourceBytes=size,tree=data.hexdigest())

def timed_settle(a,stage,sec):
    a.mark(stage+'-start');a.slow=sec>=30
    time.sleep(sec);a.slow=False;a.mark(stage+'-end')

def active(a,rel):
    s=a.state()
    return s.get('version')==5 and s['tabs'] and s['tabs'][s['active']].replace('\\','/')==rel and Path(s['vault']['current'])==a.vault

def quick(a,query,filename,text):
    # Existing QuickFrame witness, computed from the actual client pixels.
    def inspect(visible,selected):
        frame=a.frame()
        x=round(a.width/2-240);y=round(a.height/2-190)
        narrow=frame.crop((x-3,y,x+8,y+380))
        border,rail=0,0
        for xx in range(narrow.width):
            col=bytes(1 if narrow.getpixel((xx,i))==(73,73,73) else 2 if narrow.getpixel((xx,i))==(227,84,91) else 0 for i in range(narrow.height))
            border|=b'\x01'*26 in col
            rail|=b'\x02'*18 in col
        if bool(border)==visible and bool(rail)==selected:return frame
    t=now()
    a.key('ctrl+p')
    a.wait(lambda:inspect(True,True),'Quick Open list')
    a.event('quickOpen',elapsed=ms(t))
    seed('no-such-note-af536a');a.key('ctrl+a','ctrl+v')
    a.wait(lambda:inspect(True,False),'quick no hits')
    seed(query);a.key('ctrl+a')
    t=now();a.key('ctrl+v')
    shot=a.wait(lambda:inspect(True,True),'quick target')
    a.event('quickVisible',elapsed=ms(t),query=query)
    a.screen('quick-'+filename.split('/')[-1],shot)
    t=now();a.key('enter')
    a.wait(lambda:inspect(False,False),'quick dismissal')
    a.event('quickDismissed',elapsed=ms(t))
    a.wait(lambda:active(a,filename),'durable active path')
    a.event('quickSession',elapsed=ms(t),filename=filename)
    a.copy(text,'activatedExact')
    a.event('quickThroughCopy',elapsed=ms(t))

def vault_setup(label,n):
    vault=folder(label)
    first='00.md'
    needle='Qz473a872End'; target='Needle_最終.md'
    manifest=hashlib.sha256()
    img=Image.new('RGB',(16,16),(40,120,128))
    dirs=set()
    for i in range(n):
        if i%5000==0:guard()
        if i==0:parent=vault
        elif i%2:parent=vault/'Flat'
        else:
            group=i//400
            parent=vault/'Research'/f'group-{group:03}'
            if group%10==0:parent=parent.joinpath(*[f'j{k}' for k in range(10)])
        if parent not in dirs:parent.mkdir(parents=True,exist_ok=True);dirs.add(parent)
        name=(first if i==0 else target if i==n-1 else 'Résumé 東京.md' if i%400==2 else f'Übung {i:06}.md' if i%7==0 else f'Note {i:06}.md')
        path=parent/name
        text=(f"# Research {i} · 東京\n\nCombining e\u0301, שלום and [[00]] · [[Archive|Reference]].\n\n"
              f"- [x] Data {i}\n- [ ] Next\n\n"
              f"| Year | Value |\n| --- | ---: |\n| 2026 | {i} |\n\n"
              +("Read **strong** facts and inspect local files. "* (30 if i%5==1 else 7))+'\n\n')
        if i%50==1:
            pic=parent/f'圖{i}.png';img.putpixel((0,0),(i%255,128,64));img.save(pic)
            text+=f'![]({pic.name})\n\n'
        if i==n-1:
            text+=needle
            dest=path
        if i%6==0:text=text.replace('\n','\r\n')
        path.write_bytes(text.encode())
    before=tree_hash(vault)
    append(out/'vault-manifest.jsonl',dict(root=label,**before))
    return vault,first,dest if n else None,before,needle

def measure_vault(label,app,n,manifest):
    vault,first,target,before,needle=manifest
    a=App(label,root/label/'app',vault,out/label,[first] if n else [],app,True)
    try:
        a.go();image=a.regular()
        a.screen('first',image)
        if n:a.copy((vault/first).read_bytes().decode(),'editable')
        ready=a.until_log(r'Explorer catalog .*?ready=true unreadable=0 rows=(\d+)','complete catalog')
        a.event('catalogObserved',rows=int(ready[1]))
        timed_settle(a,'catalog',4)
        census(a)
        if n:
            quick(a,target.name,target.relative_to(vault).as_posix(),target.read_bytes().decode())
            a.mark('vaultSearch')
            a.key('ctrl+shift+f');time.sleep(.4)
            offset=len(a.log())
            seed(needle)
            t=now()
            a.key('ctrl+a','ctrl+v')
            r=a.until_log(r'vault search publication first=(true|false) done=true files=(\d+) matches=(\d+) elapsed_ms=(\d+)', 'complete scan',offset)
            a.event('scan',elapsed=ms(t),files=int(r[2]),matches=int(r[3]),appMs=int(r[4]))
            need(int(r[2])==n and int(r[3])==1,'wrong final search publication')
            time.sleep(.25);a.screen('search')
            a.key('esc');time.sleep(.2)
            a.copy(target.read_bytes().decode(),'afterSearch')
            timed_settle(a,'afterSearch',3)
        new=vault/'Added-走.md'
        text='Externally introduced note 20261222'
        offset=len(a.log());t=now()
        new.write_bytes(text.encode())
        try:
            a.until_log(r'Explorer catalog .*?ready=true unreadable=0 rows=(\d+)','incremental publication',offset)
            a.event('refreshObserved',elapsed=ms(t))
            quick(a,new.name,new.name,text)
            a.event('refreshThroughVerifiedOpen',elapsed=ms(t))
            a.close()
            need(new.read_bytes()==text.encode() and active(a,new.name),'integrity: external note')
        finally:
            # Remove only the harness addition, after confirmed close and exact comparison.
            if a.p.poll()==0 and new.read_bytes()==text.encode():new.unlink()
    finally:
        a.finish()
    post=tree_hash(vault)
    a.event('oracle',initial=before,after=post)
    need(post==before,'integrity: initial tree')
def vaults(counts):
    for i,n in enumerate(counts):
        v=vault_setup('n'+str(n),n)
        for app in (('S6','S5') if i%2 else ('S5','S6')):
            label=f'{app}-files-{n}'
            run(label,measure_vault,app,n,v)
            # If a predecessor left an incomplete fixture, preserve it and stop this cell.
            if failed and label==failed[-1] and tree_hash(v[0])!=v[3]:break
        if not any(f'-files-{n}' in s for s in failed):shutil.rmtree(v[0])

def simple(i,kib=8):
    text=(f'Note {i:04d} · 東京\n\n'+
        ('A **local** paragraph with field observations, landmarks and evidence.\n\n' * 8))
    # Fill the remainder with complete short ASCII rows and an identifier.
    stem=text.encode()
    end=f'\n\nEnd {i:04d}'.encode()
    fill=b'Visit a note to read it, then return to the last waypoint. \n'
    blocks,extra=divmod(kib*1024-len(stem)-len(end),len(fill))
    return stem+fill*blocks+b'.'*extra+end

def tabs(label,app,n):
    vault=folder(label)
    paths=[f'Note {i:03}.md' for i in range(100)]
    for i,name in enumerate(paths):(vault/name).write_bytes(simple(i))
    initial=tree_hash(vault)
    a=App(label,root/label/'app',vault,out/label,paths[:n],app,True)
    try:
        a.go();first=a.regular()
        a.copy(simple(0).decode(),'editable')
        a.until_log(r'Explorer catalog .*?ready=true unreadable=0','100-note catalog')
        a.screen('first',first)
        timed_settle(a,'remembered',4)
        census(a)
        if app=='S6' and n>1:
            for i in list(range(1,n))+[0]:
                seed()
                t=now();a.key('ctrl+tab','ctrl+a','ctrl+c')
                a.watch(simple(i).decode(),'Ctrl+Tab exact copy')
                a.event('switchCopy',elapsed=ms(t),index=i)
                a.key('ctrl+end')
            a.wait(lambda:active(a,paths[0]),'revisited first')
        if n==100:timed_settle(a,'warmup',120)
        timed_settle(a,'visited' if app=='S6' else 'repeat',120 if n==100 else 4)
        census(a)
        a.copy(simple(0).decode(),'stillEditable')
        a.close()
        need(active(a,paths[0]) and a.state()['tabs']==paths[:n],'integrity: tab order')
        need(tree_hash(vault)==initial,'integrity: tab files')
    finally:a.finish()

def doc(name,kib,path):
    if name in ('plain','formatted','heading','rtl','unicode','mixed','paragraph','unbroken','single'):
        return generate(kib,name)
    block={
        'lists':''.join('  '*i+'- layer with **nested** text\n' for i in range(12))+'\n',
        'links':'[Local](00.md) [[00]] [Jump](#section) [[docs|東京]]\n\n',
        'code':'```rust\n'+'    fn example() {println!("Hello");}\n'*2000+'```\n\n',
        'task':'- [x] Send the first letter\n- [ ] Return the document\n',
        'images':'![](test.png)\n\n![[test.png]]\n\n',
        'ordinary':'This is an ordinary paragraph of running English text. '*4+'\n\n',
    }[name].encode()
    if name=='images':
        Image.new('RGB',(256,160),(24,104,144)).save(path/'test.png')
    size=kib*1024
    n,tail=divmod(size,len(block))
    if tail<3 and n:n,tail=n-1,tail+len(block)
    return block*n+b'.'*tail

def select_edit(a,path,expected,depth):
    # Replace two ASCII bytes at the end of each generated note.
    need(expected[-3:].isascii() and '\n' not in expected[-3:] and '\r' not in expected[-3:],'expected ASCII end marker')
    def save_bytes(expected,name):
        t=now();a.key('ctrl+s')
        raw=expected.encode()
        a.wait(lambda:read(path)==raw,'exact source on disk')
        a.event(name,elapsed=ms(t),sha=sha(raw))
    last=expected
    for i in range(1,depth+1):
        replacement='x'+chr(97+i%26)
        seed(replacement);seq=user.GetClipboardSequenceNumber()
        last=expected;expected=expected[:-2]+replacement
        t=now()
        a.key('ctrl+end','shift+left','shift+left','ctrl+v','shift+left','shift+left','shift+left','ctrl+c')
        a.wait(lambda:user.GetClipboardSequenceNumber()!=seq and clip()==expected[-3:],'two-byte edit plus prefix copy')
        a.event('editCopy',iteration=i,elapsed=ms(t))
        a.key('right')
        if depth>1:time.sleep(max(0,1.0-(now()-t)))
        if i==256 and depth>=320:timed_settle(a,'capped',120)
        if i%32==0 or i==depth:a.mark('edit-'+str(i))
    save_bytes(expected,'manualSave')
    a.copy(expected,'afterEditCopy')
    if depth>1:
        timed_settle(a,'history',120)
    t=now();a.key('ctrl+z');a.copy(last,'undoCopy')
    a.event('undoThroughCopy',elapsed=ms(t))
    t=now();a.key('ctrl+y');a.copy(expected,'redoCopy')
    a.event('redoThroughCopy',elapsed=ms(t))
    a.key('ctrl+z')
    save_bytes(last,'savedUndo')
    return last

def docs(label,app,kib,name,depth=1):
    vault=folder(label)
    path=vault/'01.md'; body=doc(name,kib,vault)
    need(len(body)==kib*1024,'fixture size')
    path.write_bytes(body)
    (vault/'00.md').write_bytes(b'neutral')
    a=App(label,root/label/'app',vault,out/label,['00.md'],app)
    a.event('fixture',sha=sha(body),bytes=len(body),lines=body.count(b'\n')+1,tables=body.count(b'| --- |'),depth=depth)
    try:
        a.go();a.regular()
        a.copy('neutral','editable')
        timed_settle(a,'neutral',120 if depth>1 else 2)
        a.mark('opening')
        t=now()
        # First two rows are 00.md and 01.md. Check exact durable path after button release.
        a.focus()
        need(user.SetCursorPos(a.x+72,a.y+149),'cursor')
        user.mouse_event(2,0,0,0,0);user.mouse_event(4,0,0,0,0)
        a.wait(lambda:active(a,path.name),'01.md session')
        a.event('activePublished',elapsed=ms(t))
        def document_canvas():
            frame=a.frame()
            # Require visible non-background body content beyond the neutral six-letter line.
            roi=frame.crop((280,148,a.width-55,300))
            if sum(v for v,pixel in roi.getcolors(1000000) if max(pixel)-min(pixel)>40 or min(pixel)>120)>200:
                return frame
        image=a.wait(document_canvas,'document body after open')
        a.event('openedBody',elapsed=ms(t))
        a.screen('document',image)
        timed_settle(a,'open',120 if depth>1 else (5 if kib>=1024 else 3))
        a.mark('copy')
        text=body.decode()
        a.copy(text,'documentCopy')
        a.mark('copied')
        a.mark('editing')
        expected=select_edit(a,path,text,depth)
        a.mark('closing')
        a.key('ctrl+w')
        a.wait(lambda:active(a,'00.md') and a.state()['tabs']==['00.md'],'document retired')
        a.copy('neutral','closedCopy')
        timed_settle(a,'closed',120 if depth>1 else (8 if kib>=1024 else 4))
        census(a)
        a.close()
        need(path.read_bytes()==expected.encode(),'integrity: selected edits')
        need((vault/'00.md').read_bytes()==b'neutral','integrity: neutral note')
        a.event('oracle',original=sha(body),after=sha(path.read_bytes()),expected=sha(expected.encode()))
    finally:
        if sys.exc_info()[0]:
            data=read(path)
            a.event('failureBytes',sha=sha(data) if data else None,tail=data[-80:].hex() if data else None)
        a.finish()

def distribution(label,n):
    vault=folder(label)
    top=vault/'Tree'
    for i in range(2000):
        group=top/f'b{i%n:04d}'
        if i<n:group.mkdir(parents=True)
        (group/f'Note{i:04d}.md').write_bytes(simple(i,1))
    return vault,tree_hash(vault)

def check_directory(label,app,n,manifest):
    vault,before=manifest
    a=App(label,root/label/'app',vault,out/label,[],app,True)
    other=root/label/'empty'
    other.mkdir()
    sess=a.state()
    sess['recent'].append(str(other))
    save(a.session,sess)
    save(a.out/'seed-session.json',sess)
    a.event('directoryMetadata',total=n+2,docs=2000,before=before)
    try:
        a.go();image=a.regular()
        a.screen('first',image)
        a.until_log(r'Explorer catalog .*?ready=true unreadable=0 rows=1','initial complete catalog')
        a.event('catalogObserved')
        a.until_log(r'catalog 1 refreshed\b' if app=='S5' else r'catalog 1 ready\b','initial refresh retires')
        timed_settle(a,'catalog',7)
        a.screen('catalog')
        census(a)
        if app in ('S5','S6'):
            # Toggle only between these two disposable directories using recent-vault commands.
            for i in range(1,7):
                source,target=(vault,other) if i%2 else (other,vault)
                need(Path(a.state()['vault']['current'])==source,'unexpected active vault')
                a.vault=target
                offset=len(a.log())
                a.key('ctrl+shift+o')
                time.sleep(.25)
                if i==1:a.screen('recents')
                t=now()
                a.key('enter')
                a.wait(lambda:Path(a.state().get('vault',{}).get('current',''))==target,'new vault key')
                a.event('switched',iteration=i,elapsed=ms(t),count=n)
                a.until_log(r'catalog '+str(i)+r' retired\b','old worker release',offset)
                a.event('retired',iteration=i,elapsed=ms(t))
                a.until_log(r'Explorer catalog .*?ready=true unreadable=0 rows='+('0' if target==other else '1')+r'\b','replacement ready',offset)
                a.event('replacementObserved',iteration=i,elapsed=ms(t))
                a.until_log(r'catalog '+str(i+1)+(r' refreshed\b' if app=='S5' else r' ready\b'),'refresh settles',offset)
                timed_settle(a,'switch-'+str(i),7)
                census(a)
                if i<=2:a.screen('state-'+str(i))
            timed_settle(a,'return',60)
            census(a)
        a.close()
        need(Path(a.state()['vault']['current'])==vault and not a.state()['tabs'],'integrity: vault/session')
        after=tree_hash(vault)
        a.event('oracle',initial=before,after=after)
        need(before==after and not list(other.iterdir()),'integrity: disposable trees')
    finally:a.finish()

if lane=='directory':
    for i,n in enumerate([1,50,500,2000],start=1):
        v=distribution('n'+str(n),n)
        for app in (('S6','S5') if i%2 else ('S5','S6')):
            label=f'{app}-dirs-{n}'
            run(label,check_directory,app,n,v)
            if failed and label==failed[-1] and tree_hash(v[0])!=v[1]:break
elif lane=="rivals":
    from rivals import compare_all
    compare_all(run,root,out)
elif lane=="pilot":
    vaults([100])
    for app in ('S6','S5'):run(f'{app}-tabs-5',tabs,app,5)
    for app in ('S5','S6'):run(f'{app}-doc-plain-8',docs,app,8,'plain')
elif lane=='pump':
    for app in ('S5','S6'):run(f'{app}-doc-plain-8',docs,app,8,'plain')
    for app in ('S6','S5'):run(f'{app}-tabs-1',tabs,app,1)
elif lane=='vault':
    vaults([0,100,1000,10000,50000,100000])
elif lane=='tabs':
    for i,n in enumerate([1,5,10,25,50,100]):
        for app in (('S6','S5') if i%2 else ('S5','S6')):
            run(f'{app}-tabs-{n}',tabs,app,n)
elif lane in ['body','structure','history']:
    costs={'body':[(k,n,1) for k in (8,256,1024,4096,6144) for n in ('plain','formatted','ordinary')],
          'structure':[(256,n,1) for n in ('lists','links','code','task','rtl','unicode','heading','paragraph','unbroken','mixed')]+[(8,'images',1),(1024,'heading',1),(1024,'task',1)],
          'history':[(1024,'plain',320),(4096,'plain',32)]}
    for i,(k,n,depth) in enumerate(costs[lane]):
        for app in (('S6','S5') if i%2 else ('S5','S6')):
            run(f'{app}-doc-{n}-{k}',docs,app,k,n,depth)
else:
    raise RuntimeError('invalid lane')
save(out/'result.json',dict(failed=failed,finished=time.time(),lane=lane))
need(not failed,str(failed))

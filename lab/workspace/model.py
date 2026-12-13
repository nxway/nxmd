"""Portable session proposal. Pure model. Never reads an installation."""
import hashlib, json, math, re, sys
from pathlib import Path
DEFAULT=dict(vault=None,recent=[],tabs=[],active=0,sidebar_width=256.0,sidebar_visible=True)
LIMIT=4*1024*1024
def require(cond):
    if not cond: raise ValueError('unsupported, damaged or unsafe session')

def digest(b): return hashlib.sha256(b).hexdigest()

def pairs(xs):
    require(len(dict(xs))==len(xs))
    return dict(xs)

def encode(x):
    return json.dumps(x,ensure_ascii=False,allow_nan=False,separators=(',',':')).encode('utf-8')

def obj(**props):
    return dict(type='object',properties=props,required=list(props),additionalProperties=False)

def number(lo,hi,t='integer'):
    return dict(type=t,minimum=lo,maximum=hi)

def array(items,n):
    return dict(type='array',items=items,maxItems=n)

def s(n=1024,pattern=None):
    spec=dict(type='string',minLength=1,maxLength=n)
    if pattern: spec.update(pattern=pattern)
    return spec

u=number(0,2**53-1)
flag=dict(type='boolean')
sha=s(64,'^[0-9a-f]{64}$')
relative=s(1024,r'^(?!/)(?!.*(?:^|/)\.{1,2}(?:/|$))(?!.*//)[^\\:\x00-\x1f]+$')
root=s(1024,r'^(?:[A-Za-z]:[\\/]|/)')
window=obj(screen=s(128),left=number(-131072,131072),top=number(-131072,131072),
           width=number(1,65536),height=number(1,65536),maximized=flag)
location=obj(path=relative,identity=s(128),sha256=sha,caret=u,top=u,
             dx=number(-1e9,1e9,'number'),dy=number(-1e9,1e9,'number'),layout=sha)
scope=obj(root=root,identity=s(128),expanded=array(relative,10000),locations=array(location,1000))
SCHEMA=obj(vault={'anyOf':[root,{'type':'null'}]},recent=array(root,10),tabs=array(relative,4096),
           active=number(0,4095),sidebar_width=number(190,380,'number'),sidebar_visible=flag,
           version={'const':2},generation=u,window={'anyOf':[window,{'type':'null'}]},workspaces=array(scope,10))
SCHEMA['$schema']='https://json-schema.org/draft/2020-12/schema'
def key(path,absolute=False):
    require(type(path)==str and 0<len(path)<=1024)
    if absolute:
        require(re.match(r'^(?:[A-Za-z]:[\\/]|/)',path))
        path=path.replace('\\','/')
        rest=path[1:] if path.startswith('/') else path[3:]
    else: rest=path
    for part in rest.split('/'):
        require(part and not part.endswith(('.', ' ')) and not re.search(r'[<>:"|?*\\\x00-\x1f]',part))
        require(not re.fullmatch(r'(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])',part.split('.')[0]))
    return path.casefold()

def distinct(xs,cap,absolute=False):
    require(type(xs)==list and len(xs)<=cap and len({key(x,absolute) for x in xs})==len(xs))

def within(v,rule):
    require(type(v) in ((int,float) if rule['type']=='number' else (int,)) and
            math.isfinite(v) and rule['minimum']<=v<=rule['maximum'])

def scalar_object(x,rule,skip=()):
    require(type(x)==dict and x.keys()==rule['properties'].keys())
    for k,v in x.items():
        if k in skip: continue
        r=rule['properties'][k]
        if r['type']=='string':
            require(type(v)==str and 0<len(v)<=r['maxLength'])
            if 'pattern' in r: require(re.fullmatch(r['pattern'],v))
        elif r['type']=='boolean': require(type(v)==bool)
        else: within(v,r)

def load(b):
    require(len(b)<=LIMIT)
    x=json.loads(b.decode('utf-8'),object_pairs_hook=pairs,parse_constant=lambda _: require(False))
    require(type(x)==dict)
    legacy='version' not in x
    if legacy:
        require(x.keys()<=DEFAULT.keys())
        x={**DEFAULT,**x,'version':2,'generation':0,'workspaces':[],'window':None}
        require(type(x['tabs'])==list and all(type(t)==str for t in x['tabs']))
        x['tabs']=[t.replace('\\','/') for t in x['tabs']]
    require(type(x['version'])==int and x['version']==2)
    scalar_object(x,SCHEMA,('version','vault','recent','tabs','window','workspaces'))
    if x['vault'] is not None: key(x['vault'],True)
    distinct(x['recent'],10,True)
    distinct(x['tabs'],4096)
    require(x['active']<max(1,len(x['tabs'])) and (x['vault'] or not x['tabs']))
    if x['window'] is not None: scalar_object(x['window'],window)
    ws=x['workspaces']
    require(type(ws)==list and len(ws)<=10)
    ne=nl=0
    for w in ws:
        scalar_object(w,scope,('root','expanded','locations'))
        require(type(w['locations'])==list and len(w['locations'])<=1000)
        distinct(w['expanded'],10000)
        ne+=len(w['expanded'])
        nl+=len(w['locations'])
        require(ne<=10000 and nl<=1000)
        for loc in w['locations']:
            scalar_object(loc,location,('path',))
        distinct([l['path'] for l in w['locations']],1000)
    distinct([w['root'] for w in ws],10,True)
    require(len({w['identity'] for w in ws})==len(ws))
    require(len(encode(x))<=LIMIT)
    return x

def monitor(saved, screens):
    # Stable display ID -> physical work area and current scale. Rect is relative DIP.
    screen=saved['screen'] if saved['screen'] in screens else next(iter(screens))
    x,y,width,height,scale=screens[screen]
    w=min(width,max(round(480*scale),round(saved['width']*scale)))
    h=min(height,max(round(320*scale),round(saved['height']*scale)))
    left=max(0,min(width-w,round(saved['left']*scale)))
    top=max(0,min(height-h,round(saved['top']*scale)))
    return (screen,x+left,y+top,w,h,saved['maximized'])

class Tree:
    def __init__(self): self.epoch=0
    def begin(self,records,root,identity):
        self.epoch+=1
        self.open=set()
        self.pending=next((set(w['expanded']) for w in records if
                           w['root']==root and w['identity']==identity),set())
        self.touched=set()
        return self.epoch
    def toggle(self,path):
        self.touched.add(path)
        self.open.symmetric_difference_update([path])
    def ready(self,epoch,catalog,complete):
        if self.epoch!=epoch or not complete or self.pending is None: return
        self.open.update((self.pending & catalog)-self.touched)
        self.open.intersection_update(catalog)
        self.pending=None
        self.touched.clear()

def plan(saved,file,geometry):
    # file facts supplied by the existing vault and editor, never a custom offset mapper.
    if (not file['owned'] or file['alias'] or file['provisional'] or file['dirty']
        or file['path']!=saved['path'] or file['identity']!=saved['identity']
        or file['sha256']!=saved['sha256'] or not file['accepts'](saved['caret'])):
        return 'skip'
    if geometry!=saved['layout']: return 'caret'
    return 'exact-after-layout'

def fixture(n):
    count=min(n,5)
    src='\ufeff# Title\r\n東京 👩‍💻'.encode()
    records=[]
    for j in range(count):
        root=f'C:\\Vault {j} Ω'
        dirs=[f'Notes/東京/Section {i:05}' for i in range(10*n//count)]
        locs=[dict(path=f'{dirs[i]}/Daily.md',identity=f'vol2:doc:{i}:{j}',sha256=digest(src),
                   caret=12,top=0,dx=0.,dy=0.,layout=digest(b'geometry-key')) for i in range(n//count)]
        records.append(dict(root=root,identity=f'vol2:vault:{j}',locations=locs,expanded=dirs))
    return dict(**{**DEFAULT,'vault':records[0]['root'],'recent':[r['root'] for r in records],
                   'tabs':[records[0]['locations'][0]['path']]},version=2,generation=42,workspaces=records,
                window=dict(screen='left-monitor',left=120,top=100,width=920,height=680,maximized=True))

def selftest():
    from jsonschema import Draft202012Validator
    Draft202012Validator.check_schema(SCHEMA)
    schema=Draft202012Validator(SCHEMA)
    tests=[]
    def ok(name,cond):
        if not cond: raise AssertionError(name)
        tests.append(name)
    x=fixture(10)
    legacy=dict(vault=x['vault'],tabs=['a\\b.md'],active=0)
    for name,val in [('session.schema',SCHEMA),('legacy.example',legacy),('v2.example',fixture(1))]:
        Path(name+'.json').write_text(json.dumps(val,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
    for n in (1,10,100,1000):
        v=fixture(n)
        schema.validate(v)
        ok('schema+roundtrip-'+str(n),load(encode(v))==v)
    old=load(encode(legacy))
    schema.validate(old)
    ok('legacy',old['tabs']==['a/b.md'] and old['sidebar_width']==256)
    invalid=[b'{"active":0,"active":1}',b'null',b'{"recent":NaN}',b'\xff',b' '*LIMIT+b'{}',
             b'{"active":true}',b'{"version":3}',b'{"version":2}',b'{"future":1}',
             b'{"sidebar_width":1e999}',b'{"active":4}',b'{"vault":"\\ud800"}']
    for k,v in [('version',2.),('version',1),('extra',4),('tabs',['a','A']),('recent',['/a']*11),
                ('workspaces',x['workspaces']*2),('generation',-1),('sidebar_visible',0),
                ('window',{**x['window'],'height':0})]:
        invalid.append(encode({**x,k:v}))
    for p in ['../bad','x/y/..','./z','a\\b','Z:/foo','/x','a/b.','CON.txt','a//b','X:b','NUL','a\0']:
        invalid.append(encode({**x,'tabs':[p]}))
    for k,v in [('sha256','no'),('caret',-2),('layout',None),('path','a/../b')]:
        temp=fixture(1)
        temp['workspaces'][0]['locations'][0][k]=v
        invalid.append(encode(temp))
    for i,b in enumerate(invalid):
        try: load(b)
        except (ValueError,TypeError,OverflowError,RecursionError): tests.append('invalid-'+str(i))
        else: raise AssertionError(i)
    screens={'primary':(0,0,1366,728,1.),'left-monitor':(-1920,-120,1920,1080,1.5)}
    ok('negative',monitor(x['window'],screens)==('left-monitor',-1740,-60,1380,1020,True))
    del screens['left-monitor']
    ok('missing',monitor(x['window'],screens)==('primary',120,48,920,680,True))
    for scale in [1,1.25,1.5,2]:
        for pos in [-6000,0,9100]:
            r=monitor({**x['window'],'left':pos,'top':pos},{'primary':(0,0,1366,728,scale)})
            ok(f'clamp-{scale}-{pos}',0<=r[1]<=1366-r[3] and 0<=r[2]<=728-r[4])
    t=Tree()
    w=x['workspaces']
    a,b=w[0]['expanded'][:2]
    w[1]['expanded']=[b]
    def begin(i): return t.begin(w,w[i]['root'],w[i]['identity'])
    for j in range(500): epoch=begin(j%2)
    t.ready(epoch-1,{a,b},True)
    ok('stale',not t.open)
    t.ready(epoch,{a,b},False)
    ok('early',not t.open)
    t.ready(epoch,{a,b},True)
    ok('other vault',t.open=={b} and t.pending is None)
    epoch=begin(0)
    t.toggle(a);t.toggle(a)
    t.ready(epoch,{a,b,'renamed'},True)
    ok('touched+deleted+renamed',t.open=={b})
    epoch=t.begin(w,w[0]['root'],'replaced')
    t.ready(epoch,{a,b},True)
    ok('changed vault',not t.open)
    big=fixture(1)['workspaces'][0]
    big['expanded']=[str(i) for i in range(10000)]
    epoch=t.begin([big],big['root'],big['identity'])
    t.ready(epoch,set(big['expanded']),True)
    ok('10k tree',len(t.open)==10000)
    saved=w[0]['locations'][0]
    file=dict(saved,alias=False,owned=True,provisional=False,dirty=False,accepts=lambda _:True)
    geom=saved['layout']
    ok('unchanged',plan(saved,file,geom)=='exact-after-layout')
    for k,v in [('identity','replacement'),('path','moved'),('alias',True),('owned',False),
                ('provisional',True),('dirty',True),('sha256','changed'),('accepts',lambda _:False)]:
        ok(k,plan(saved,{**file,k:v},geom)=='skip')
    moved={**file,'path':'moved','identity':'verified-after-move'}
    ok('internalMove',plan({**saved,'path':moved['path'],'identity':moved['identity']},moved,geom)=='exact-after-layout')
    for k in ('width','dpi','font','media','style'):
        ok(k,plan(saved,file,digest(k.encode()))=='caret')
    print(json.dumps(tests,indent=2))
if __name__=='__main__': selftest()

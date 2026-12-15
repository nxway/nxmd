from pathlib import Path
import hashlib,json,sys,zipfile
from PIL import Image
from io import BytesIO

digest=lambda b:hashlib.sha256(b).hexdigest()
def pin_check(z,pins,roles):
 for role in roles:
  pin=pins[role]; a=json.loads(z.read(role+'-artifact.json')); m=json.loads(z.read(role+'-shipping.json'))
  assert pin['source']==a['workflow_run']['head_sha']==m['commit']
  assert pin['run']==a['workflow_run']['id'] and pin['artifact']==a['id'] and 'sha256:'+pin['zip']==a['digest']
  assert pin['exe']==m['executable_sha256'].lower()
  print(role,pin)
def evidence(zips):
 assert len(zips)==2
 roles=set()
 for path in zips:
  with zipfile.ZipFile(path) as z:
   assert z.testzip() is None
   ev=list(map(json.loads,z.read('events.jsonl').decode('utf-8-sig').splitlines()))
   role=ev[-1]['data']
   assert role in {'frame','migration'} and role not in roles
   roles.add(role)
   print(role, digest(Path(path).read_bytes()))
   yield {'name':role}, z, ev, None

def pins_from(*_):
 return json.loads(Path(__file__).with_name('pins.json').read_text())

def image(z,tag):
 return Image.open(BytesIO(z.read(tag+'.png'))).convert('RGB')

def line_bands(img,x0,y0,x1,y1):
 bands=[]
 for y in range(y0,y1):
  bright={x-x0 for x in range(x0,x1) if min(img.getpixel((x,y)))>125}
  if len(bright)<4:continue
  if not bands or bands[-1][-1][0]<y-2:bands.append([])
  bands[-1].append((y,bright))
 return [b for b in bands if b[-1][0]-b[0][0]>=8 and b[0][0]>y0+1 and b[-1][0]<y1-1]

def witness(z,frame):
 tag=frame['tag']
 x=frame['origin'][0]
 y=frame['top']; bottom=frame['bottom']
 assert frame['dpi']==96
 bands=[]
 for ending in ['-first','-last','']:
  im=image(z,tag+ending)
  assert len(line_bands(im,x+510,y,x+562,bottom))==1
  marker=line_bands(im,x+510,y,x+562,bottom)[0][0][0]
  assert marker==frame['marker'][0]==frame['marker'][1]
  rows=line_bands(im,x+302,y,x+491,bottom)
  assert len(rows)>=12
  top=rows[0][0][0]
  ink={(row-top,col)for row,cols in rows[0]for col in cols}
  assert len(ink)>100
  bands.append((top,marker,ink))
 assert all(b==bands[0]for b in bands)
 top,marker,ink=bands[0]
 print(tag,'first y',top,'ink',len(ink),'marker',marker)
 return bands[0]

def check(rid):
 for a,z,ev,driver in evidence(rid):
  assert ev[-1]['kind']=='finished',ev[-3:]
  get=lambda tag:[d['data']for d in ev if d['kind']==tag]
  pins=pins_from(driver,'viewport-review')
  assert pins==json.loads(z.read('pins.json'))
  pin_check(z,pins,['C','M'])
  fixture=z.read('fixture.txt')
  assert fixture.index(b'W'*16+b'X')==2270 and digest(fixture)=='788c9f90ba9e8635cb13ab7ec4cad84720553b4b1af66c7330c7037cb503578f'
  checks=get('exact')
  assert all(t['hash'].lower()==digest(fixture) for t in checks if t['file'].endswith('Alpha.md'))
  assert all(t['hash'].lower()=='d83fa3d10c6690908d6fcd96c5b8d87a0ca7e20e5f21e7b986edf0044aaeb636' for t in checks if t['file'].endswith('Beta.md'))
  assert len(checks)==15
  if a['name'].endswith('frame'):
   frames={t['tag']:t for t in get('frame')}
   assert len(frames)==9
   bands={k:witness(z,t)for k,t in frames.items()}
   results={t['tag']:t for t in get('compared')}
   assert set(results)=={'M','C','narrow'}
   for role,state in results.items():
    assert state['copied']=='W'*16+'X'
    assert state['state']['carets'][0]['offset']==2270
    assert state['state']['carets'][0]['sha256']==digest(fixture)
    restart=frames[role+'-restart']
    wheel=frames[role+'-wheel']
    assert restart['pid']!=wheel['pid']
    assert wheel['session']==restart['session']
    assert state['wheel']==bands[role+'-wheel'][1]
    assert state['restart']==bands[role+'-restart'][1]
    for tag in ('home','wheel'):
     loc=frames[role+'-'+tag]['session']['carets'][0]
     assert loc['offset']==2270
     if role!='M':
      assert 0<loc['view']['anchor']<2270
      fixture[:loc['view']['anchor']].decode()
     else:assert 'view' not in loc
    name=next(k for k in z.namelist()if k.endswith('-'+str(restart['pid'])+'.log'))
    log=z.read(name)
    assert log.count(b'workspace caret reveal Visible')==1
    if role!='M':
     assert log.count(b'workspace viewport ')==1
     assert (b'workspace viewport '+(b'Restored' if role=='C' else b'Fallback')) in log
   for x,y in [('M-wheel','C-wheel'),('C-wheel','C-restart'),('M-restart','narrow-restart')]:
    y0,row0,ink0=bands[x]
    y1,row1,ink1=bands[y]
    common=len(ink0&ink1)/len(ink0|ink1)
    print(x,y,'first-row overlap',common,'Y delta',y1-y0,'marker delta',row1-row0)
    assert abs(y1-y0)<=2 and abs(row1-row0)<=2 and common>0.95
   assert abs(bands['M-restart'][1]-bands['M-wheel'][1])>=20
  else:
   readers={d['label']:d for d in get('reader')}
   assert len(readers)==13
   for label,d in readers.items():
    assert d['exe'].lower()==pins[d['binary']]['exe']
    if label.startswith('upgrade-'):
     assert d['exit']==0 and d['binary']=='C'
     before={s[0]:s for s in json.loads(d['before'])}
     after={s[0]:s for s in json.loads(d['after'])}
     assert before['session.json'][-1]==after['session.v4.backup.json'][-1]
     if 'session.v2.backup.json' in before:
      assert before['session.v2.backup.json']==after['session.v2.backup.json']
    else:
     assert d['exit']==1 and d['before']==d['after'] and 'session.json' in d['message']
    print(label,d['binary'],d['exit'])
   for label,active in [('populated-with-anchor',True),('empty-downgrade',False)]:
    assert readers[label]['binary']=='M'
    session=json.loads(z.read(label+'.json'))
    assert session['version']==5 and bool(session['carets'])==bool(session['vault']['current'])==active
    if active:assert session['carets'][0]['view']
if __name__=='__main__':check(sys.argv[1:])

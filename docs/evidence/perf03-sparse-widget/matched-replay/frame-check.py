import json,sys,hashlib
from PIL import Image
from pathlib import Path
import numpy as np
root=Path(sys.argv[1])
def frame(p,ox=8,oy=31):
 a=np.asarray(Image.open(p).convert('RGB')).astype(int)
 area=a[oy+65:oy+640,ox+260:ox+820]
 ys,xs=np.where((area[:,:,0]>245)&(area[:,:,1]<10)&(area[:,:,2]>245))
 left,right=ox+260+xs.min(),ox+260+xs.max()
 top,bottom=oy+65+ys.min(),oy+65+ys.max()
 scale=(right-left+1)/100
 centers=[];last=-1
 for y in range(top-1,oy+64,-1):
  cs=a[y,left+2:left+45];ink=sum((cs[:,1]>130)&(cs[:,0]>115))
  if ink>=2 and last<0:last=y
  if ink<2 and last>=0:
   centers.insert(0,(last+y+1)//2);last=-1
   if len(centers)==4:break
 assert len(centers)==4
 edge=left+round(142*scale);run=0
 for y in range(bottom+2,bottom+180):
  run=run+1 if any(a[y,x,1]>a[y,x+7,1]+12 for x in range(edge-2,edge+3)) else 0
  if run==12:break
 assert run==12
 return dict(geometry=list(map(int,[right+1-ox,bottom+1-oy,edge-ox,y-oy,left-ox,centers[0]-oy,centers[2]-oy,centers[3]-oy,round(60*scale)])),crop_sha256=hashlib.sha256(a[321:418,285:565].astype('uint8').tobytes()).hexdigest())
out={}
for p in sorted((root/'data').rglob('*.png')):
 if p.name.startswith(('matched-','failed-ordinary','gesture-fixture')):out[str(p.relative_to(root/'data'))]=frame(p)
(root/'frame-check.json').write_text(json.dumps(out,indent=2)); print(json.dumps({k:[v['geometry'][3],v['crop_sha256'][:14]] for k,v in out.items()},indent=2))

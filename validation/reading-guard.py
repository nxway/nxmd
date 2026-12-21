"""Additional 96-DPI Dark reading control. Run after the original workspace case.
Consume unmodified Windows captures, no keyboard input and no image libraries.
"""
import hashlib
import json
from pathlib import Path
import struct
import sys
import zlib

# Visually established 'Q60 Ridge survey waypoint' in the original Dark frame.
# x=300..516, y=665..690. Threshold exactly as in the original reading fixture.
# Identical on S5 main and the initial S6 candidate. Only vertical movement
# inside the document is allowed. A status message, line 58 or a caret alone
# cannot satisfy this witness.
MASK = 'fb0986bce362628bcb0aa31708ab1e6b6a0b3edd62aa6e7373bad962f38c4c45'
THRESHOLD = bytes(int(x > 140) for x in range(256))
def require(condition,reason):
    if not condition: raise ValueError(reason)
def sha(data):
    return hashlib.sha256(data).hexdigest()

def red_rows(data,width,height):
    # GDI+ 8-bit RGBA with PNG filters 0..4, decoded only in red.
    require(data[:8]==b'\x89PNG\r\n\x1a\n','Bad PNG signature')
    off=8
    encoded=bytearray()
    while off<len(data):
        size,kind=struct.unpack_from('>I4s',data,off)
        end=off+8+size
        require(zlib.crc32(data[off+4:end])==struct.unpack_from('>I',data,end)[0],'PNG checksum')
        chunk=data[off+8:end]
        if off==8:
            require(kind==b'IHDR' and struct.unpack('>IIBBBBB',chunk)==(width,height,8,6,0,0,0),'Wrong PNG extent or format')
        if kind==b'IDAT': encoded.extend(chunk)
        off=end+4
    require(kind==b'IEND','Incomplete PNG')
    raw=zlib.decompress(encoded)
    stride=1+4*width
    require(len(raw)==stride*height,'Invalid scanlines')
    rows=[]
    prev=bytearray(width)
    for start in range(0,len(raw),stride):
        mode=raw[start]
        require(mode<=4,'Invalid PNG filter')
        row=bytearray(raw[start+1:start+stride:4])
        if mode:
            left=corner=0
            for x,value in enumerate(row):
                up=prev[x]
                if mode==1: pred=left
                elif mode==2: pred=up
                elif mode==3: pred=(left+up)//2
                else:
                    a,b,c=abs(up-corner),abs(left-corner),abs(left+up-2*corner)
                    pred=left if a<=b and a<=c else up if b<=c else corner
                row[x]=left=(value+pred)&255
                corner=up
        rows.append(row)
        prev=row
    return rows

def analyze(data,w,h):
    rows=red_rows(data,w,h)
    ink=[r[300:517].translate(THRESHOLD) for r in rows]
    matches=[]
    for y in range(82,h-28-26+1):
        mask=b''.join(ink[y:y+26])
        if sha(mask)!=MASK:continue
        # The independent 26-row caret is immediately left of the text.
        stroke=sum(r[299]>=250 for r in rows[y:y+26])
        matches.append(dict(x=300,top=y,bottom=y+25,ink=sum(mask),stroke=stroke))
    require(len(matches)<=1,'Ambiguous Q60')
    return dict(width=w,height=h,sha256=sha(data),matches=matches,
                pass_frame=bool(matches and matches[0]['ink']==789 and matches[0]['stroke']==26))

def run(folder):
    events=[json.loads(line) for line in (folder/'events.jsonl').read_text(encoding='utf-8-sig').splitlines()]
    targets=['before-driver-resize.png','after-driver-resize.png']
    pair=[(i,r['data']) for i,r in enumerate(events) if r['event']=='frame' and r['data']['file'] in targets]
    require([d['file'] for i,d in pair]==targets,'Resize pair missing or out of order')
    require(len({(d['pid'],d['hwnd']) for i,d in pair})==1,'Same owner required')
    middle=[row['event'] for row in events[pair[0][0]+1:pair[1][0]]]
    require(middle==['client','capture-area'],'Unexpected input between frames')
    report=dict(control='Q60 visible after native shrink',mask=MASK,frames={})
    for (_,record),(w,h) in zip(pair,[(1024,720),(998,671)]):
        require((record['width'],record['height'],record['dpi'])==(w,h,96),'Unexpected hosted geometry')
        data=(folder/record['file']).read_bytes()
        require(sha(data)==record['sha256'].lower(),'Frame digest mismatch')
        report['frames'][record['file']]=analyze(data,w,h)
    report['status']='PASS' if all(m['pass_frame'] for m in report['frames'].values()) else 'FAIL'
    return report

if __name__=='__main__':
    report=run(Path(sys.argv[1]))
    result=json.dumps(report,indent=2)
    if len(sys.argv)>2:
        with Path(sys.argv[2]).open('x',encoding='utf-8') as out:out.write(result+'\n')
    print(result)
    if report['status']!='PASS':raise SystemExit('Q60 or its full insertion caret is missing inside the editor')

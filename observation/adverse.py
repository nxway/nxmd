"""Offline-only fail-closed controls for acquisition 49364374763.

Inject hypothetical faults in temporary Python views. Never edit or copy whole
recordings, and never inject into a live observer or product execution.
"""
import csv, hashlib, json, mmap, struct, sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
from score import score

def controls(raw):
    root=raw/'product'
    wanted={'fixture.csv':'84bf74dbaaec531684ec1eeb9f4eb34e8a3aa81a032e89952a51b55fc4302ef9',
            'fixture.pml':'ea86fc579fcbd7f49170116266b698f41149149067960ea5fe9488e62be85a7a'}
    def check_raw():
        if any(hashlib.file_digest((root/k).open('rb'),'sha256').hexdigest()!=v for k,v in wanted.items()):
            raise ValueError('This test is specific to the retained product capture')
    reader=csv.DictReader
    mapper=mmap.mmap
    result={}
    check_raw()
    def test(name,expected,edits=None,binary=None,loss=False):
        spec=json.loads((root/'spec.json').read_bytes())
        out={};issues=[]
        if loss:spec['etw'][1]=1
        def overlay(f,*a,**kw):
            rows=reader(f,*a,**kw)
            for i,r in enumerate(rows,1):
                if edits and Path(f.name).name=='fixture.csv':
                    edits(i,r)
                yield r
        def cow(f,size,access):
            b=mapper(f,size,access=mmap.ACCESS_COPY)
            if binary:
                index=struct.unpack_from('<Q',b,0x248)[0]
                for i,offset in binary:
                    loc=struct.unpack_from('<I',b,index+(i-1)*5)[0]
                    b[loc+offset]^=1
            return b
        with TemporaryDirectory() as work, patch.object(csv,'DictReader',overlay),patch.object(mmap,'mmap',cow):
            score(root,spec,out,issues,Path(work))
        if set(expected)-set(issues):
            raise ValueError((name,expected,issues))
        result[name]=dict(rejected=True,issues=issues,indexGaps=out['sequenceGaps'])
        return out
    # Distinct faults per path. A single rejected row never stops subsequent checks.
    def break_stage(i,r):
        if i==207951:r['Result']='CANCELLED'     # Paging copy does not replace the real write
        if i==208266:r['Result']='CANCELLED'     # Cannot skip displacing Trace.md
        if i==217745:r['Result']='CANCELLED'     # Backup flush missing
        if i==221110:r['Detail']='FileName: C:\\outside\\session.json'
        if i==239580:r['Detail']='Offset: 0, Length: 1'
        if i==245629:r['Result']='CANCELLED'     # Latest session flush missing
        if i==222129:r['Path']='HKCU\\Unexpected\\Path'
        if i==222130:r['Operation']='UnknownMutation'
    a=test('missing staging, redirected endpoints and unknown mutation',[
        'upgrade bad journal stage','upgrade broken replacement chain',
        'upgrade unobserved write before publish','unclassified destination',
        'additional operation needs review','restart unobserved write before publish',
        'staged payload length differs'],break_stage)
    if a['classes']['unclassified']!=2:raise ValueError('Both prohibited destinations must fail')
    def break_witness(i,r):
        if r['PID']=='8940' and r['Operation']=='WriteFile' and r['Path'].endswith('denied.txt'):r['PID']='99999999'
        if r['PID']=='8316' and r['Operation']=='RegSetValue' and r['Path'].endswith('\\denied'):r['Result']='CANCELLED'
        if i==305478:r['Result']='CANCELLED'
        if i==246387:r['Operation']='Thread Exit'
    b=test('wrong PID, missing registry, terminal drain, exit and lost ETW event',[
        'pidMismatch','before missing file writes','after missing registry write',
        'after no controller drain after writer exit','restart process lifetime',
        'ETW loss, stop or buffer failure'],break_witness,loss=True)
    if b['actors']['before']['anyPidFiles'][2]!=2:raise ValueError('wrong PID control ineffective')
    c=test('break both sequence domains', ['sequenceGaps'], binary=[(100,16),(52023,16)])
    if c['sequenceGaps']!=4:raise ValueError('Both sequence streams must fail continuity')
    check_raw()
    return result
if __name__=='__main__':
    print(json.dumps(controls(Path(sys.argv[1])),indent=2))

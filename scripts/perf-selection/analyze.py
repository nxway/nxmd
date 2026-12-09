"""Reconcile monotonic observations, original first-frame verdicts, and immutable raw archives."""
import argparse
import csv
import hashlib
from io import BytesIO, StringIO
import json
from pathlib import Path
import statistics
import zipfile

from PIL import Image

SELECTED='7cd777222162c7c3188d04be1d0e58fd9d309f0277b0f50ec4b8a7bfdacc6a51'
PLAIN='c4bc0e8c4c06ea87f1149bd7ccfa8a92d9c2a21f553f726e0124223374294426'
SUBJECT='33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5'
EXE='01e67eaccef2427eafcac025dcb15bf1ad71336aeefc33c2d57bc659deb8d0fd'
SOURCE='ANCHOR-B: Привет, мир! 你好世界! café é 👩🏽‍💻.'
def read_csv(z,path):
    return list(csv.DictReader(StringIO(z.read(path).decode('utf-8-sig'))))

def inspect(z,path,origin,roi):
    x,y=origin
    bx,by=roi
    with Image.open(BytesIO(z.read(path))) as frame:
        line=frame.convert('RGB').crop((x+291-bx,y+114-by,x+804-bx,y+149-by))
        rgb=hashlib.sha256(line.tobytes()).hexdigest()
    return rgb

def trial(z, prefix):
    rec=json.loads(z.read(prefix+'trial.json').decode('utf-8-sig'))
    if 'exact_seq' not in rec or 'first_pass' not in rec or 'last_pass' not in rec:
        return {'partial':rec}
    assert rec['expected']==SOURCE
    source_ok=rec['source_before']==rec['source_after']
    owned=rec['foreground']==rec['hwnd']
    exact=rec['final_clip']==SOURCE and rec['active']=='01 Geometry.md'
    assert rec['sentinel_seq']!=rec['exact_seq']
    hz=rec['frequency']
    def ms(t): return round(1000*t/hz,3)
    trans=read_csv(z,prefix+'clipboard.csv')
    seq=[r for r in trans if int(r['seq'])==rec['exact_seq']]
    clo=rec['copy_start']; chi=rec['clip_observed']
    seq_owner=None
    if seq:
        assert len(seq)==1
        clo=max(clo,int(seq[0]['previous_start']))
        chi=min(chi,int(seq[0]['end']))
        seq_owner=int(seq[0]['owner_pid']) if int(seq[0]['owner']) else None
    assert clo<=chi
    region,=read_csv(z,prefix+'region.csv')
    xy=int(region['client_x']),int(region['client_y'])
    roi=int(region['x']),int(region['y'])
    frames=read_csv(z,prefix+'frames.csv')
    obs=[]
    def add(name,start,end,native,path,offset,focus=True):
        digest=inspect(z,prefix+path,xy,offset)
        obs.append(dict(name=name,start=int(start),end=int(end),native=bool(native),
                        visual='selected' if digest==SELECTED else 'unselected' if digest==PLAIN else 'other',
                        crop_sha256=digest,focus=focus))
    add('original',rec['first_start'],rec['first_end'],rec['first_pass'],'qa-selection-plain.png',(0,0))
    if 'exception_start' in rec:
        add('exception',rec['exception_start'],rec['exception_end'],'exception_edges' in rec,'failure.png',(0,0))
    add('settled',rec['last_start'],rec['last_end'],rec['last_pass'],'settled.png',(0,0))
    for f in frames:
        add('sample-'+f['index'],f['start'],f['end'],f['observation']=='pass','region-'+f['index'].zfill(3)+'.png',roi,int(f['foreground'])==rec['hwnd'])
    sample=[o for o in obs if o['name'].startswith('sample-')]
    scan_gaps=[ms(b['start']-a['start']) for a,b in zip(sample,sample[1:])]
    # Use the earliest definitive end among overlapping acquisitions. Unknown crops
    # (including a blinking caret) are retained but cannot supply a negative bound.
    valid=[o for o in obs if o['focus'] and o['end']>=rec['select_start']]
    correct=[o for o in valid if o['native'] and o['visual']=='selected']
    good=min(correct,key=lambda o:o['end']) if correct else None
    low=rec['select_start']
    if good:
        wrong=[o for o in valid if o['end']<=good['start'] and not o['native'] and o['visual']=='unselected']
        low=max([low]+[o['start'] for o in wrong])
    return dict(lane=rec['lane'],trial=rec['trial'],source_ok=source_ok,focus_ok=owned,exact=exact,seq_match=bool(seq),
                clipboard_owner=seq_owner,shipping_pid=rec['session_pid'],original_pass=rec['first_pass'],
                original_error=rec.get('first_error'),original_crop=obs[0]['visual'],settled=rec['last_pass'],
                seq_interval_from_copy_ms=[ms(clo-rec['copy_start']),ms(chi-rec['copy_start'])],
                exact_text_observed_from_copy_ms=ms(rec['clip_observed']-rec['copy_start']),
                original_capture_after_exact_text_ms=[ms(rec['first_start']-rec['clip_observed']),ms(rec['first_end']-rec['clip_observed'])],
                first_correct_obs=good['name'] if good else None,
                first_correct_acquisition_from_copy_ms=[ms(good['start']-rec['copy_start']),ms(good['end']-rec['copy_start'])] if good else None,
                definitive_before_final_sequence=good['end']<clo if good else None,
                source_sha256=rec['source_after'].lower(),
                clipboard_to_correct_interval_ms=[ms(low-chi),ms(good['end']-clo)] if good else None,
                correct_capture_end_after_exact_text_ms=ms(good['end']-rec['clip_observed']) if good else None,
                sample_count=len(sample),sample_gaps_ms=([min(scan_gaps),statistics.median(scan_gaps),max(scan_gaps)] if scan_gaps else None),
                observations=obs)
def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('artifacts',type=Path);args=parser.parse_args()
    rows=[]; lanes=[]
    provenance=json.loads((args.artifacts.parent/'provenance.json').read_bytes())
    expected={a['name'].removeprefix('perf01-selection-timing-').removesuffix('-'+str(provenance['run'])):a for a in provenance['artifacts']}
    for path in sorted(args.artifacts.glob('*.zip')):
        receipt=expected[path.stem]
        assert receipt['head']==provenance['driver']
        assert 'sha256:'+hashlib.sha256(path.read_bytes()).hexdigest()==receipt['digest']
        with zipfile.ZipFile(path) as z:
            assert z.testzip() is None
            meta=json.loads(z.read('meta/package.json').decode('utf-8-sig'));assert meta['commit']==SUBJECT and meta['executable_sha256']==EXE
            names=[n for n in z.namelist() if n.endswith('/trial.json')]
            for n in sorted(names): rows.append(trial(z,n.removesuffix('trial.json')))
            lanes.append(dict(artifact=path.name,sha256=hashlib.sha256(path.read_bytes()).hexdigest(),completed_receipts=len(names)))
    target=args.artifacts.parent/'measurements.json'
    target.write_text(json.dumps({'artifacts':lanes,'trials':rows},ensure_ascii=False,indent=2))
    for r in rows:
        print({k:r.get(k) for k in ('lane','trial','original_pass','original_crop','first_correct_obs','clipboard_to_correct_interval_ms','sample_count','seq_match','clipboard_owner','shipping_pid')})
    print('Trials',len(rows))
if __name__=='__main__':main()

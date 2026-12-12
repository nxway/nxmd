"""Additional positive destination checks beside the default portable assertions."""
import csv,json,sys
from pathlib import Path,PureWindowsPath as P
from collections import Counter
raw,out,root,vault,pid=sys.argv[1:]
data,fixture=P(root),P(vault)
settings=data/'settings.json'
src=fixture/'incoming.json'
exp=fixture/'explicit.json'
writes=Counter()
records=[]
success=Counter()
bad=[]
events=0
with (Path(raw)/'fixture.csv').open(encoding='utf-8-sig',newline='') as f:
    for r in csv.DictReader(f):
        events+=1
        if r['PID']!=pid or r['Result']!='SUCCESS':
            continue
        op=r['Operation']
        path=P(r['Path'])
        if op=='ReadFile' and path==src:
            success['read']+=1
            records.append(r)
        if op=='WriteFile':
            writes[path]+=1
            if path==src: bad.append(r)
            if path==fixture/'Trace.md' or path==exp:
                success[str(path)]+=1
                records.append(r)
        if op.startswith(('SetRename','SetLink')):
            dest=P(r['Detail'].partition('FileName: ')[2])
            if dest==src: bad.append(r)
            if dest in [settings,exp,fixture/'Trace.md']:
                records.append(r)
                if writes[path]>0 and path.parent==dest.parent:
                    success[str(dest)]+=1
                    del writes[path]
                else: bad.append(r)
with (Path(raw)/'fixture.pml').open('rb') as pml:
    pml.seek(0x234)
    raw_count=int.from_bytes(pml.read(4),'little')
result=dict(events=events,raw=raw_count,pid=pid,positive=success,events_of_interest=records,unexpected=bad)
(Path(out)/'settings-destinations.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
if (bad or events!=raw_count or not success['read'] or not success[str(exp)]
    or not success[str(fixture/'Trace.md')] or success[str(settings)]!=2):
    sys.exit('Incomplete source/settings/export/import capture or unexpected writes')

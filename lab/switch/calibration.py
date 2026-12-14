from datetime import datetime
import json,re,pathlib
for tag in ['2-E','3-E']:
    p=pathlib.Path('49364852334-switch-controls')/tag
    ed={x['kind']:x for x in map(json.loads,(p/'events.jsonl').read_text(encoding="utf-8-sig").splitlines())}
    t=ed['toggle']
    when=datetime.fromisoformat(t['utc']).timestamp()-t['data']['observed_ms']/1000
    done=when+t['data']['sent_ms']/1000
    partial=int(re.findall(r'intervals: (\d+).*ready=false',next(p.glob('*.log')).read_text())[0])/1e7-11644473600
    print(tag,'done before partial (ms)',1000*(partial-done),'initial before partial',1000*(partial-datetime.fromisoformat(ed['session']['utc']).timestamp()))

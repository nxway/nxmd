"""Independently verify and summarize the three process-paired shipping widget controls."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/'paired'))
from score import MIB, check_actions, compare, extract, lines, read_json, require

CASES=('peak-4096-plain','edit-100-plain','edit-dense','widget-decoded')
FIXTURE='\r\n'.join(['one','two','three','four','![asset](asset.png){width=100}',
    '<!-- table:grid cols=120,100 -->','| A | B |','| --- | --- |','| one | two |','','![late](late.png)','End'])
def digest(s):
    return hashlib.sha256(s.encode('utf-8')).hexdigest()

def widget(path, side, lane, host, pin):
    status=read_json(path/'status.json')
    require(status['case']=='widget-decoded' and status['status']=='complete','widget process incomplete')
    require(status['side']==side and status['lane']==lane and status['order']==int((side=='candidate')!=(lane==2)), 'side/lane/order')
    require(status['lab']==host['lab'] and status['machine']==host['machine'] and all(status[k]==pin[k] for k in ('exe','zip','commit','artifact')),'widget package identity')
    v=read_json(path/'widget.json')
    require(v['commit']==pin['commit'] and v['exe']==pin['exe'] and v['machine']==host['machine'] and v['exit_code']==0,'widget process provenance')
    require(v['fixture_sha']==digest(FIXTURE) and v['neutral_sha'].lower()==digest('neutral widget control'),'fixture source hashes')
    require(len(v['geometry'])==9 and v['geometry'][8]>0,'missing native grip evidence')
    require(len(v['png_hashes'])==2 and all(len(h)==64 for h in v['png_hashes']),'attachment hashes')
    gestures=(path/'gesture-results.txt').read_text(encoding='utf-8-sig').splitlines()
    expected=[FIXTURE.replace('width=100','width=160'),FIXTURE,FIXTURE.replace('cols=120,100','cols=180,100'),FIXTURE,
              FIXTURE.replace('one\r\ntwo\r\nthree','two\r\nthree\r\none'),FIXTURE,FIXTURE+'!',FIXTURE]
    require([s.rsplit('SHA256=',1)[-1].lower() for s in gestures]==[digest(s) for s in expected],'gesture receipt sequence or source hash')
    require(all((path/name).stat().st_size>1000 for name in ['gesture-fixture.png','warm-open--1.png','warm-open-19.png']),'missing original native screenshots')
    obs=lines(path/'checkpoints.jsonl')
    require([(r['index'],r['idle_s']) for r in obs]==[(-1,5),(9,5),(19,5),(19,30),(19,120)],'matched-state schedule')
    require(all(r['pid']==v['pid'] and r['drafts']==0 and r['windows']==1 for r in obs),'retirement, draft or process identity')
    require(all(r['tick']>l['tick'] for l,r in zip(obs,obs[1:])) and obs[-1]['tick']-obs[-3]['tick']>=114000,'missing matched wait')
    first3=obs[:3];flags=[]
    for name,threshold in dict(handles=8,threads=2,user=4,gdi=4).items():
        counts=[r[name] for r in first3]
        if max(counts)-counts[0]>threshold or counts[0]<counts[1]<counts[2]:
            flags.append(dict(counter=name,closes=counts,threshold=threshold))
    if first3[0]['private']<first3[1]['private']<first3[2]['private']:
        flags.append(dict(counter='private',closes=[r['private'] for r in first3]))
    return dict(status=status,widget=v,checkpoints=obs,retirement_investigations=flags,
                latency_ms=check_actions(lines(path/'actions.jsonl'),('click-to-session','click-to-both-images','widget-source-copy')))

def score(root):
    r=dict(failures=[],paired={},paired_investigations=[],retirement_investigations=[],launches={c:{} for c in CASES},pins={})
    for lane in (1,2,3):
        folders=list(root.glob(f'widget-lane-{lane}-*'))
        for case in CASES:
            pair=r['launches'][case].setdefault(str(lane),{})
            for side in ('baseline','candidate'):
                try:
                    require(len(folders)==1,'unique lane archive missing')
                    folder=folders[0];host=read_json(folder/'host.json');pin=read_json(folder/f'{side}-pin.json')
                    require(host['screen']==[1024,768] and host['lane']==lane and host['cases']==list(CASES),'desktop, case order or lane')
                    require(host['lab']==r.setdefault('lab',host['lab']) and host['memory']=='a4ae70e64e192b2a39eb23a4c4251aa82067510c' and host['initiative']=='7c76943c86e63d1e7887492a3296f5c393970188','driver/fixtures differ')
                    signature=','.join(str(pin[k]) for k in ('commit','artifact','zip','exe'))
                    require(signature==r['pins'].setdefault(side,signature) and signature==os.environ.get(side.upper(),signature),'shipping subject mismatch')
                    path=folder/case/side
                    out=widget(path,side,lane,host,pin) if case=='widget-decoded' else extract(path,case,side,lane,host,pin)
                    pair[side]=out
                    for flag in out.get('retirement_investigations',[]):r['retirement_investigations'].append(dict(side=side,lane=lane,**flag))
                except (KeyError,IndexError,OSError,ValueError,TypeError) as ex:
                    r['failures'].append(f'{case} lane {lane} {side}: {ex}')
            if case=='widget-decoded' and len(pair)==2:
                for key in ('geometry','png_hashes'):
                    if pair['baseline']['widget'][key]!=pair['candidate']['widget'][key]:
                        r['failures'].append(f'{case} lane {lane}: {key} mismatch')
    for case,lanes in r['launches'].items():
        compare(r,case,lanes,'observational')
    values=r['launches']['peak-4096-plain']
    if all(len(p)==2 for p in values.values()):
        deltas=r['paired']['peak-4096-plain']['peak_reduction_MiB']
        r['median_paired_private_reduction_MiB']=statistics.median(deltas)
        if any(p['candidate']['counter']['peak_bytes']>220*MIB for p in values.values()):
            r['failures'].append('existing plain 4 MiB process private ceiling exceeded')
    return r

if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('root',type=Path);p.add_argument('output',type=Path)
    a=p.parse_args();r=score(a.root)
    a.output.write_text(json.dumps(r,indent=2),encoding='utf-8')
    for key in ('failures','paired_investigations','retirement_investigations'):print(key,json.dumps(r[key]))
    raise SystemExit(bool(r['failures'] or r['paired_investigations']))

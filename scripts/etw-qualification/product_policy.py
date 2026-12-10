"""Checked ownership and interval witnesses for the release fixture."""
import re
from collections import Counter
from pathlib import PureWindowsPath

def file_policy(path, event, ident, canonical):
    path=canonical(path,ident)
    if not path:
        return 'unmapped'
    dest=PureWindowsPath(path)
    for field,name in [('data','portable-data'),('vault','vault')]:
        root=PureWindowsPath(ident[field])
        if dest.is_relative_to(root):
            return name
    if event==16 and re.fullmatch(r'[a-z]:\\\$(logfile|mft)',path,re.I):
        return 'ntfs-metadata'
    return 'outside'

def registry_policy(path, event, fields, ident):
    if not path:
        return 'unmapped'
    if event==11 and int(str(fields.get('InfoClass','0')),0)==5:
        return 'windows-handle-tag'
    if event==5:
        suffix=r'\\Services\\bam\\State\\UserSettings\\[^\\]+'
        machine=r'\\Registry\\Machine\\'
        control='ControlSet%03d' % ident['currentControlSet']
        bam=machine+r'SYSTEM\\(?:CurrentControlSet|'+control+r')'+suffix
        notifications=machine+r'SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications\\Data(?:\\.*)?'
        if re.fullmatch(bam,path,re.I) or re.fullmatch(notifications,path,re.I):
            return 'windows-registry'
    return 'outside'

def check_product(cases,reports,procs,ident,canonical,gate):
    pid,case=next(iter(cases.items()))
    rows=reports[pid]
    gate(case['code']==0 and ident['originalHex'].lower()==b'controlled'.hex() and
         ident['finalHex'].lower()==b'controlledx'.hex(),'product initial and durable final bytes/exit')
    gate(ident['image'].casefold()==ident['exe'].casefold() and ident['exeSha'].lower()==ident['package']['executable_sha256'].lower()
         and ident['package']['commit']==ident['head'],'packaged process identity')
    gate(len(procs[pid,1])==len(procs[pid,2])==1 and procs[pid,1][0]<procs[pid,2][0],'one product birth and exit')
    allowed={'portable-data','vault','ntfs-metadata','windows-handle-tag','windows-registry'}
    unexpected=Counter((r['family'],r['event'],p) for r in rows for p in r['policy'] if p=='unmapped' or r.get('status') is None or (r['status']==0 and p not in allowed))
    gate(not unexpected,'unmapped or prohibited product mutation destination')
    writes={r['policy'][0] for r in rows if r['family']=='file' and r['event']==16 and r['status']==0 and 0<r['bytesCompleted']<=r['bytesRequested']}
    gate({'portable-data','vault'}<=writes,'positive portable and vault WriteFile records')
    gate(any(r['family']=='file' and r['event']==27 and r['status']==0 and len(r['destinations'])==2 and
             canonical(r['destinations'][1],ident)==canonical(ident['note'],ident) and r['policy']==['vault','vault'] for r in rows),
         'vault publication rename to exact selected note')
    return [(list(k),v) for k,v in unexpected.items()]

def request_completions(rows, case_pids):
    """Join the next event(s) on a live IRP, ending at OperationEnd before reuse."""
    from collections import defaultdict
    by_irp=defaultdict(list)
    for row in rows:
        t,kind,event,pid,tid,fields=row
        if kind=='File' and fields.get('Irp'):
            by_irp[fields['Irp']].append(row)
    result={}
    for records in by_irp.values():
        for i,row in enumerate(records):
            t,_,event,pid,tid,fields=row
            if pid not in case_pids or event==24: continue
            if event==30:
                # CreateNewFile is the success notification for the completed Create IRP.
                # It does not own the following unrelated operation on a reused IRP address.
                if i>=2:
                    original,completed=records[i-2:i]
                    if (original[2:5]==(12,pid,tid) and completed[2:5]==(24,pid,tid)
                            and original[0]<completed[0]<t and original[5]==fields
                            and int(str(completed[5]['Status']),0)==0
                            and int(str(completed[5]['ExtraInformation']),0)==2):
                        result[id(fields)]=(0,2,[])
                continue
            j=i+1
            endpoints=[]
            while j<len(records) and records[j][2] in (26,27,28):
                obs=records[j];other=obs[5]
                if (obs[3:5]!=(pid,tid) or obs[0]<=t or other.get('FileObject')!=fields.get('FileObject')
                      or other.get('FileKey')!=fields.get('FileKey')): break
                endpoints.append((obs[2],other.get('FilePath'))); j+=1
            if j<len(records):
                end=records[j]
                if end[2:5]==(24,pid,tid) and end[0]>t:
                    result[id(fields)]=(int(str(end[5]['Status']),0),int(str(end[5]['ExtraInformation']),0),endpoints)
    return result

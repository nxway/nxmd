"""Generate the three figures from the raw evidence; never smooth away phase maxima."""
from pathlib import Path
import argparse
import json
import statistics
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from reduce import reduce,process_csv,objects,elapsed,MIB

p=argparse.ArgumentParser(description=__doc__);p.add_argument('raw',type=Path);p.add_argument('out',type=Path)
a=p.parse_args();a.out.mkdir(exist_ok=True,parents=True);ledger=reduce(a.raw)
def finish(fig,name):
    fig.tight_layout();fig.savefig(a.out/(name+'.png'),dpi=165,bbox_inches='tight');plt.close(fig)

fig,axes=plt.subplots(2,1,figsize=(9,5.6),sharex=True)
for ax,style in zip(axes,('plain','formatted')):
    for rep,color in zip((1,2,3),('#006a85','#dd7815','#6454a1')):
        d=a.raw/'original-replay'/str(rep)/'evidence'
        row=process_csv(d/f'4096-{style}-fast.csv');events=objects(d/'events.jsonl')
        pts={r['data']['phase']:elapsed(r['utc']) for r in events if r['kind']=='checkpoint' and r['data']['case']=='4096-'+style}
        origin=pts['before-open']
        ax.plot([(r['ms']/1000-origin) for r in row],[r['private']/MIB for r in row],lw=1,alpha=.84,color=color,label=f'process {rep}')
    ax.set_ylabel('Private commit (MiB)');ax.set_title(style.capitalize()+' · exact Windows executable',loc='left',size=11)
    for k in ('before-open','open-120','before-close','replaced'):
        ax.axvline(pts[k]-origin,ls=':',lw=.8,color='#444')
    ax.grid(axis='y',alpha=.2);ax.set_ylim(0,760)
axes[0].legend(loc='upper right',ncol=3,fontsize=8)
axes[1].set_xlabel('Seconds from click · dotted lines mark open, Ctrl+Home, close and vault replacement (process 3)')
finish(fig,'shipping-timeline')

fig,(ax,bx)=plt.subplots(1,2,figsize=(10,4))
for group,label,color in [('linux','Reference payload','#006a85'),('experiment-compact','Compact payload','#cc7015')]:
    pairs=[]
    for path,v in ledger['tagged'].items():
        if not path.startswith(group+'/'):continue
        case=path.split('/')[-1].split('+')[0]
        if case.split('-')[1]=='plain':
            pairs.append((int(case.split('-')[0]),(v['max_live']-v['checkpoints']['neutral']['live'])/MIB))
    xx,yy=zip(*sorted(pairs));ax.plot(xx,yy,'o-',label=label,color=color)
pts=[]
for path,v in ledger['native'].items():
    if not path.startswith('scaling/') or 'repeated' in path:continue
    case=Path(path).name.split('-fast')[0]
    if case.endswith('-plain'):pts.append((int(case.split('-')[0]),(v['peak']['private']-v['timeline'][0]['private'])/MIB))
pts.append((4096,statistics.median((v['peak']['private']-v['timeline'][0]['private'])/MIB for k,v in ledger['native'].items() if 'original-replay/' in k and 'plain-fast' in k)))
xx,yy=zip(*sorted(pts));ax.plot(xx,yy,'x--',label='Shipping process',color='#64459b')
ax.set_xscale('log',base=2);ax.set_yscale('log',base=2);ax.set_xlabel('Source size (KiB, log scale)');ax.set_ylabel('Increment above neutral (MiB, log scale)');ax.legend(fontsize=8);ax.set_title('Plain F4 structure')
series=[]
for k,v in ledger['native'].items():
    if not k.startswith('scaling/') or 'repeated' in k:continue
    case=Path(k).name
    if case.startswith('256-'):series.append((case.split('-')[1],(v['peak']['private']-v['timeline'][0]['private'])/MIB))
series.sort(key=lambda t:t[1]);bx.barh([t[0] for t in series],[t[1] for t in series],color='#29738a')
bx.set_xlabel('Shipping process increment (MiB)');bx.set_title('Equal 256 KiB source files')
finish(fig,'scaling')

fig,(ax,bx)=plt.subplots(1,2,figsize=(9,4))
for x,name in enumerate(('reference-plain','compact-plain','reference-formatted','compact-formatted')):
    d=a.raw/'paired-win'/name
    v=ledger['tagged'][f'paired-win/{name}'];rows=process_csv(d/'process.csv')
    ax.bar(x-.16,max(r['private'] for r in rows)/MIB,width=.31,color='#006a85',label='Private commit' if x==0 else '')
    ax.bar(x+.16,v['max_live']/MIB,width=.31,color='#df872f',label='Live Rust payload' if x==0 else '')
ax.set_xticks(range(4),['Plain\nreference','Plain\ncompact','Table\nreference','Table\ncompact']);ax.set_ylabel('Whole-workload peak (MiB)');ax.legend(fontsize=8);ax.set_title('One diagnostic Windows executable')
for case,color in [('4096-plain+edit','#006a85'),('4096-formatted+edit','#b35e18')]:
    v=ledger['tagged'][f'linux/{case}'];names=['neutral','open-return','settled','edited','closed','diagnostic-trim']
    bx.plot(range(6),[v['smaps'][n]['Anonymous']/MIB for n in names],'.--',color=color,label=case.split('-')[1].split('+')[0]+' resident anon.')
    bx.plot(range(6),[v['checkpoints'][n]['live']/MIB for n in names],'o-',color=color,label=case.split('-')[1].split('+')[0]+' live Rust')
bx.set_xticks(range(6),['Warm','Open','Redraw','Edit','Close','Trim'],rotation=30);bx.set_ylabel('MiB');bx.set_title('Linux retirement control');bx.legend(fontsize=7)
finish(fig,'causality')

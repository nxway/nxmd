"""Generate publication and restoration figures from local receipts."""
import json,re,statistics as st
from pathlib import Path
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch
from matplotlib.ticker import FixedLocator
figures=Path('figures')
figures.mkdir(exist_ok=True)
def read(s):return json.loads(Path('results/'+s+'.json').read_bytes())
red='#ba3038'
dark='#1d2938'
teal='#036866'
grey='#516073'
plt.rcParams.update({'text.color':dark,'axes.labelcolor':grey,'axes.edgecolor':'#cdd5dc','font.size':10,
                     'xtick.color':grey,'ytick.color':grey,'axes.titleweight':'bold',
                     'axes.spines.right':False,'axes.spines.top':False})
def finish(f,name):
    f.savefig(figures/(name+'.png'),dpi=190,facecolor='white',bbox_inches='tight',pad_inches=.08)
    plt.close(f)
def bars(a,x,y,title,c):
    a.bar(x,y,color=c,width=.58)
    a.set_title(title,loc='left',size=11,pad=14)
    a.spines['left'].set_visible(False)
    a.tick_params(length=0,pad=6)
    a.set_ylim(0,1.26*max(y))
    a.set_yticks([])
    for i,v in enumerate(y):a.text(i,v+max(y)*.04,format(v,'.3g') if v<100 else f'{v:,.0f}',ha='center',weight='bold')
d=read('shipping')['startup']['startup-copy']
f,ax=plt.subplots(1,2,figsize=(10,3.0),layout='constrained')
for a,k,div,title,c in zip(ax,['ready_ms','private'],[1,2**20],['First exact copy · ms','Private commit at copy · MiB'],[red,teal]):
    a.set_title(title,loc='left',size=11,pad=11)
    for i,size in enumerate([10,100,1024,4096]):
        vals=[r[k]/div for _,r in d if r['size']==size]
        a.scatter([i-.065,i,i+.065],vals,s=42,color=c,zorder=3)
        v=st.median(vals)
        a.plot([i-.23,i+.23],[v,v],color=dark,lw=2)
        a.text(i,max(vals)+(54 if k=='ready_ms' else 10),f'{v:.0f}',ha='center',weight='bold')
    a.set_xticks(range(4),['10 KiB','100 KiB','1 MiB','4 MiB'])
    a.set_ylim(0,1230 if k=='ready_ms' else 233)
    a.grid(axis='y',color='#e1e6eb')
finish(f,'startup')
r=read('metadata')['samples']
f,ax=plt.subplots(1,3,figsize=(10,2.7),layout='constrained')
for a,y,title,c in zip(ax,[[x['bytes']/1024 for x in r],[x['modelLoad']['median'] for x in r],
                          [x['modelLoad']['peak']/1048576 for x in r]],
                       ['Serialized · KiB','Validated load · ms','Peak heap · MiB'],[dark,red,teal]):
    bars(a,['10','100','1,000'],y,title,c)
    a.set_xlabel('Remembered locations',labelpad=9)
finish(f,'metadata')
def flow(name,top,bottom):
    f,a=plt.subplots(figsize=(10.5,2.8))
    a.set(xlim=(0,12),ylim=(0,4))
    a.axis('off')
    for row,texts in enumerate([top,bottom]):
        for i,words in enumerate(texts):
            x=i*3+.08
            y=2.56 if not row else .06
            c=([dark,red,teal,teal] if not row else [grey,grey,grey,grey])[i]
            a.add_patch(FancyBboxPatch((x,y),2.52,1.24,boxstyle='round,pad=.045,rounding_size=.05',
                          facecolor=(c if not row else '#e9eef2'),edgecolor='none'))
            a.text(x+1.26,y+.62,words,ha='center',va='center',fontsize=10,color='white' if not row else dark,weight='bold' if not row else 'normal')
            if not row:
                if i<3:a.annotate('',(x+2.96,y+.62),(x+2.56,y+.62),arrowprops={'color':grey,'arrowstyle':'->'})
                a.annotate('',(x+1.26,1.35),(x+1.26,y-.04),arrowprops={'color':grey,'arrowstyle':'->'})
    finish(f,name)
flow('publish',['Capture latest\ngeneration','Stage one file\nand sync','Compare owner\nand replace','Acknowledge\nthat generation'],
     ['Replace pending\nintent in place','Retry on a timer\nor block visibly','Conflict or stale\nDiscard temp','Still newer state?\nKeep pending'])
flow('restore',['Load and\ncheck version','Confirm vault\nand file identity','Validate saved\nsource digest','Use Stage 3\nafter layout'],
     ['Unknown or invalid\nProtect original','Missing or redirected\nSkip restoration','Changed or provisional\nSkip old offsets','Incompatible geometry\nReveal caret only'])
flow('retry',['Consume one\ntimer ticket','Stage latest\nsnapshot','Recheck and\nreplace','Acknowledge\npublished intent'],
     ['Only one\nactive writer','Superseded?\nSpend retry slot','No slots left and\nstill denied? Block','Newer pending?\nKeep its wake'])

"""Generate the owner PDF from the repository report using ReportLab."""
import re,sys,html
from pathlib import Path
from reportlab.pdfgen import canvas
from reportlab.lib import colors
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph,Table,TableStyle,Image,Spacer
from reportlab.lib.utils import ImageReader
from urllib.parse import urljoin

root='https://github.com/nxway/nxmd/blob/research/workspace-state-and-session-reliability/docs/'
for name,s in [('Norm',''),('Bold','-Bold'),('Mono','Mono')]:
    pdfmetrics.registerFont(TTFont(name,'/usr/share/fonts/truetype/dejavu/DejaVuSans'+s+'.ttf'))
pdfmetrics.registerFontFamily('Norm',normal='Norm',bold='Bold')
ink='#1D2938'
muted='#465B70'
red='#B32C38'
teal='#00665F'
def para(line,pt,lead=1.42,font='Norm',c=ink,bullet=False):
    a=html.escape(line)
    a=re.sub(r'\*\*(.*?)\*\*',r'<b>\1</b>',a)
    a=re.sub(r'`([^`]+)`',lambda m:'<font name="Mono" size="'+str(pt*.90)+'">'+m[1]+'</font>',a)
    a=re.sub(r'\[([^]]+)\]\(([^)]+)\)',lambda m:'<link href="'+urljoin(root,m[2])+'" color="'+teal+'"><u>'+m[1]+'</u></link>',a)
    style=ParagraphStyle('p',fontName=font,fontSize=pt,leading=pt*lead,textColor=colors.HexColor(c),
                         leftIndent=13 if bullet else 0,bulletFontName='Bold',bulletFontSize=pt,bulletColor=colors.HexColor(red))
    return Paragraph(a,style,bulletText='•' if bullet else None)
W,H=620,858
margin=44
w=W-margin*2
p=canvas.Canvas(sys.argv[1],pagesize=(W,H))
p.setTitle('NXMD   /   Workspace reliability and independent S5.2 review')
p.setAuthor('NXMD engineering')
def label(x,y,t,col=ink,font='Norm',sz=10):
    p.setFillColor(colors.HexColor(col))
    p.setFont(font,sz)
    p.drawString(x,y,t)
source=Path('../../docs/workspace-state-and-session-reliability.md').read_text()
chapters=source.split('\n## ')[1:]
groups=[('ACCEPTANCE',1),('PERSISTENCE',5),('RELIABILITY',7),('RESTORATION',10),('MEASUREMENTS',15),('DECISIONS',17)]
def contents(ls,pt):
    result=[]
    while ls:
        l=ls.pop(0)
        if not l:continue
        if l.startswith('|'):
            rows=[]
            while True:
                if not l.startswith('|---'):rows.append([s.strip() for s in l.strip('|').split('|')])
                if not ls or not ls[0].startswith('|'):break
                l=ls.pop(0)
            n=len(rows[0])
            widths={2:[.32,.68],3:[.26,.32,.42],4:[.35,.20,.225,.225],5:[.24,.17,.22,.21,.16],
                    6:[.18,.13,.14,.17,.15,.23],7:[.30,.135,.13,.105,.115,.10,.115]}[n]
            fs=min(10,pt*.87)
            t=Table([[para(z,fs,1.30,'Norm' if i else 'Bold',ink if i else '#FFFFFF') for z in row] for i,row in enumerate(rows)],colWidths=[v*w for v in widths])
            t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),colors.HexColor(ink)),('VALIGN',(0,0),(-1,-1),'TOP'),
                ('ROWBACKGROUNDS',(0,1),(-1,-1),[colors.HexColor('#EFF3F6'),colors.HexColor('#F9FAFB')]),
                ('TOPPADDING',(0,0),(-1,-1),5),('BOTTOMPADDING',(0,0),(-1,-1),5)]))
            result.append(t)
        elif l.startswith('!['):
            path=Path('../../docs')/l.split('](')[1][:-1]
            iw,ih=ImageReader(str(path)).getSize()
            result.append(Image(str(path),width=w,height=w*ih/iw))
        else:
            result.append(para(l[2:] if l.startswith('- ') else l,pt,bullet=l.startswith('- ')))
        result.append(Spacer(w,pt*.78))
    return result
for i,ch in enumerate(chapters,1):
    title,body=ch.split('\n',1)
    group=next(g for g,k in groups[::-1] if i>=k)
    p.bookmarkPage('page'+str(i))
    p.addOutlineEntry(title,'page'+str(i),level=0)
    p.setFillColor(colors.HexColor(red))
    p.rect(margin,H-44,5,15,stroke=0,fill=1)
    label(margin+12,H-41,'NXMD',ink,'Bold',13)
    label(margin+78,H-40,'WORKSPACE RELIABILITY    /    '+group,muted,'Bold',8.4)
    label(W-123,H-40,'13 DEC 2026',muted,'Bold',9)
    sz=min(24,527/pdfmetrics.stringWidth(title,'Bold',1))
    label(margin,H-92,title,ink,'Bold',sz)
    p.setStrokeColor(colors.HexColor('#D6DCE2'));p.line(margin,52,W-margin,52)
    label(margin,31,'ENGINEERING RESEARCH     /     ACCEPTED MAIN   fb2ab66',muted,'Bold',8.3)
    label(W-101,30,f'{i:02}   /   {len(chapters)}',red,'Bold',10)
    for delta in range(19):
        pt=11.4-delta*.15
        items=contents(body.strip().splitlines(),pt)
        sizes=[v.wrap(w,H)[1] for v in items]
        if sum(sizes)<H-170:break
    print(i,round(pt,2),round(sum(sizes)))
    y=H-113
    for v,h in zip(items,sizes):
        y-=h
        v.drawOn(p,margin,y)
    assert y>55
    p.showPage()
p.save()

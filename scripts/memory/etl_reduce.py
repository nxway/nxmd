"""Summarize provider events, field schemas and allocation-size histograms from tracerpt XML."""
import collections
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
src,out=map(Path,sys.argv[1:])
tags=collections.Counter();sizes=collections.defaultdict(collections.Counter);examples={}
for _,e in ET.iterparse(src,events=['end']):
    if e.tag.rsplit('}',1)[-1]!='Event':continue
    def tag(t):return t.tag.rsplit('}',1)[-1]
    sub={tag(x):x for x in e.iter()}
    sysel=next((x for x in e if tag(x)=='System'),None)
    if sysel is None:continue
    sx={tag(x):x for x in sysel}
    key='/'.join([sx['Provider'].get('Name',sx['Provider'].get('Guid','?'))]+[(sx[k].text or '') if k in sx else '-' for k in ('EventID','Task','Opcode')])
    tags[key]+=1
    fields={x.get('Name',''):x.text for x in e.iter() if tag(x)=='Data'}
    if key not in examples:examples[key]={'fields':fields,'sample_xml':ET.tostring(e,encoding='unicode')[:2200]}
    for k,v in fields.items():
        if k.lower() not in ('size','allocsize','allocationsize','newsize','oldsize','requestedsize','reallocsize') or not v:continue
        try:n=int(v,0)
        except ValueError:continue
        sizes[(key,k)][n]+=1
    e.clear()
result={'events':dict(tags),'examples':examples,'sizes':{key+':'+field:{'events':sum(c.values()),'gross_size':sum(k*v for k,v in c.items()),'frequent':c.most_common(24),'2944':c[2944]} for (key,field),c in sizes.items()}}
out.write_text(json.dumps(result,indent=2))

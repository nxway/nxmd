from pathlib import Path
import re
for scope in ['normal','normal,build']:
    entries={}
    chain=[]
    for line in Path('results/tree-'+scope+'.txt').read_text(encoding="utf-8").splitlines():
        depth,name,version=re.match(r"^(\d+)([a-zA-Z0-9_-]+) v(\S+)",line).groups()
        chain=chain[:int(depth)]+[name]
        if name in ['serde_json','url','zbus','zvariant','serde_core','serde','serde_derive','pin-project-lite','heapless','chrono','rustybuzz','ttf-parser']:
            rec=entries.setdefault((name,version),[set(),set()])
            rec[0].add(chain[-2])
            rec[1].update(re.findall(r"\[([^\]]*)\]",line))
    for k,(parents,features) in sorted(entries.items()):
        print('GRAPH',scope,*k,'parents=',','.join(sorted(parents)),'features=',sorted(features))

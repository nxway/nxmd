"""Observations for the separate timed Windows diagnostic build."""
from pathlib import Path
src=Path('vendor/zorite-editor/src')
p=src/'element.rs';s=p.read_text()
# Only the timings inserted by profile.py use these prefixes.
for label in ('SHAPE','VISIBLE','PUBLISH'):
 s=s.replace(f'eprintln!("{label} ',f'rslog(format_args!("{label} ')
 ls=s.splitlines(keepends=True)
 for i,l in enumerate(ls):
  if f'rslog(format_args!("{label} ' in l:ls[i]=l.replace(');', '));',1) if l.strip().startswith('rslog(') else l.replace('retire_us={}",swap.as_micros(),drop_start.elapsed().as_micros());','retire_us={}",swap.as_micros(),drop_start.elapsed().as_micros()));')
 s=''.join(ls)
p.write_text(s)
p=src/'lib.rs';s=p.read_text().replace('eprintln!("TIME {} {}",self.0,self.1.elapsed().as_micros())','rslog(format_args!("TIME {} {}",self.0,self.1.elapsed().as_micros()))')
a='self.write_clipboard(text, cx);\n        self.rsstate("copy");'
assert s.count(a)==1
s=s.replace(a,'let ok=self.write_clipboard(text, cx); rslog(format_args!("clipboard_written ok={}",ok));\n        self.rsstate("copy");')
p.write_text(s)
p=Path('src/config.rs'); s=p.read_text();i=s.index('    pub fn save_to(');j=s.index('    }\n}',i)
for marker,name in [('temp.write_all(&serde_json::to_vec_pretty(self)?)?;', 'serialized-written'),('temp.as_file().sync_all()?;','synced'),('temp.persist(p).map_err(|e| e.error)?;', 'published')]:
 a=s.index(marker,i)
 if name=='published':
  s=s.replace(marker,'let publish=temp.persist(p).map_err(|e|e.error); crate::ui::rslog(format_args!("session-publish {:?}",publish.as_ref().err())); publish?;')
 else:s=s.replace(marker,marker+' crate::ui::rslog(format_args!("session-phase '+name+'"));')
# config is shared by the library, so use its own diagnostic logger instead.
log=Path('src/ui.rs').read_text().split("fn rslog(data: std::fmt::Arguments<'_>) {")[-1]
s=s.replace('crate::ui::rslog','rslog')+"\nfn rslog(data: std::fmt::Arguments<'_>) {"+log
p.write_text(s)

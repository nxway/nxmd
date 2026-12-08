"""Private dependency copy, capacity-only experiment. Never edit the user's Cargo registry."""
import argparse
from pathlib import Path
import shutil
import re

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('checkout',type=Path);p.add_argument('registry_source',type=Path)
a=p.parse_args();root=a.checkout.resolve()
assert root!=Path(__file__).resolve().parents[2] and (root/'vendor/zorite-editor/src/memdiag.rs').exists()
dep=root/'private-gpui'
assert a.registry_source.name=='gpui-pre-0.3.12'
shutil.copytree(a.registry_source,dep)
p=dep/'src/text_system.rs';s=p.read_text()
old='let mut decoration_runs = <Vec<DecorationRun>>::with_capacity(32);'
assert s.count(old)==1
p.write_text(s.replace(old,'''static COMPACT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let compact=*COMPACT.get_or_init(||std::env::var_os("NXMD_EXPERIMENT_COMPACT").is_some());
            let mut decoration_runs = <Vec<DecorationRun>>::with_capacity(if compact {usize::from(line_end > line_start)} else {32});'''))
p=dep/'src/text_system/line.rs';s=p.read_text()
s=s.replace('impl WrappedLine {','''impl WrappedLine {
    pub fn experiment_run_payload(&self)->(usize, usize, usize){
        (self.decoration_runs.len(), self.decoration_runs.capacity(),std::mem::size_of::<DecorationRun>())
    }
''',1);p.write_text(s)
# The diagnostic source uses a local path with the same version and upstream content.
p=root/'Cargo.toml';p.write_text(p.read_text().replace('[patch.crates-io]','[patch.crates-io]\ngpui-pre = {path="private-gpui"}'))
# Prepare an exact lockfile with only gpui-pre switched from registry to path.
p=root/'Cargo.lock';s=p.read_text();q=r'(\[\[package\]\]\nname = "gpui-pre"\nversion = "0.3.12"\n)source = "[^"]+"\nchecksum = "[^"]+"\n'
s,n=re.subn(q,r'\1',s);assert n==1;p.write_text(s)
p=root/'vendor/zorite-editor/src/element.rs';s=p.read_text()
marker='let fields=[cap!(out.wrapped)'
assert s.count(marker)==1
s=s.replace(marker,'''{
             let mut u=std::collections::HashSet::new(); let(mut used,mut available,mut elem)=(0,0,0);
             for r in &out.wrapped {if u.insert(std::rc::Rc::as_ptr(r)){let (n,c,e)=r.experiment_run_payload();used+=n;available+=c;elem=e;}}
             crate::memdiag::line(format_args!("{{\\"unique_rows\\":{},\\"runs_used\\":{used},\\"runs_capacity\\":{available},\\"run_size\\":{elem}}}",u.len()));
          }
          '''+marker);p.write_text(s)
# The projection integration test includes the editor's syntax module by source path.
# Re-export the same owner API when this module is compiled inside that test crate.
with (root/'tests/editor_projection.rs').open('a') as f:f.write('\nuse zorite_editor::memdiag;\n')

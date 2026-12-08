"""Install measurement hooks into a DISPOSABLE checkout of accepted main."""
import argparse
import re
import shutil
import subprocess
from pathlib import Path
src=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__);p.add_argument('checkout',type=Path);p.add_argument('--compact',action='store_true');a=p.parse_args()
root=a.checkout.resolve()
assert root!=src.parents[1] and root.is_dir()
def change(path,func):
    path=root/path
    path.write_text(func(path.read_text(encoding="utf-8")),encoding="utf-8")
def replace(p,old,new):
    def edit(s):
        assert s.count(old)==1,(p,old,s.count(old))
        return s.replace(old,new)
    change(p,edit)
def hook(path,name,index,stage=None,external=False):
    def edit(s):
        pat=r'(?m)^([ \t]*(?:pub(?:\([^)]*\))? )?fn '+name+r'(?:<[^\n]*?>)?\s*\([^{]*?\{)'
        hits=list(re.finditer(pat,s))
        assert len(hits)==1,(path,name,len(hits))
        m=hits[0]; prefix='zorite_editor' if external else 'crate'
        code=f'\n        let _owner = {prefix}::memdiag::scope({index});\n'
        if stage: code+=f'        {prefix}::memdiag::stamp("{stage}-begin"); let _end={prefix}::memdiag::End("{stage}-end");\n'
        return s[:m.end()]+code+s[m.end():]
    change(path,edit)

ed='vendor/zorite-editor/src/'
lib,el=ed+'lib.rs',ed+'element.rs'
shutil.copy(src/'tagged.rs',root/ed/'memdiag.rs')
with (root/lib).open('a') as f:f.write('\npub mod memdiag;\n')
for name,i in [('shape_runs',8),('with_text',2),('set_text',2),('snapshot',15),('undo',16),('redo',16),('commit_replacement',16),('copy',18),('line_starts',4),('scan_data',3)]:
    hook(lib,name,i)
for name,i in [('styled_runs',7),('hidden_runs',7),('cell_runs',7),('table_regions',3)]:hook(ed+'markdown_syntax.rs',name,i)
for name,i in [('measure_table_columns',11),('project_cell',10),('shape_cell',8)]:hook(ed+'tables.rs',name,i)
for name,i,stage in [('shape_document',5,'shape'),('prepaint',13,'prepaint'),('paint',14,'paint'),('seal_grid',12,None),('append_grid',6,None),('position_rows',6,None)]:
    hook(el,name,i,stage)
hook(lib,'push_placeholder',6)
replace(el,'let wl = std::rc::Rc::new(line);','let _glyph_owner=crate::memdiag::scope(9); let wl = std::rc::Rc::new(line);')
replace(el,'out.wrap_rows.push(span);','let _row_owner=crate::memdiag::scope(6); out.wrap_rows.push(span);')
for path,name,i,stage in [('src/ui/navigation.rs','open_destination',1,'open'),('src/ui.rs','make_tab',2,'make-tab'),('src/ui.rs','checkpoint_now',17,'checkpoint'),('src/ui.rs','save_tab',17,'save'),('src/ui/find.rs','open_find',19,'find')]:hook(path,name,i,stage,True)
replace(el,'out.position_rows(base_font_size * LINE_HEIGHT_RATIO)','''{
        macro_rules! cap {($x:expr)=>{{$x.capacity()*std::mem::size_of_val($x.as_slice()).checked_div($x.len()).unwrap_or(0)}}}
        if out.wrapped.len()>30 && std::env::var_os("NXMD_HEAP_TRACE").is_some(){
          let fields=[cap!(out.wrapped),cap!(out.heights),cap!(out.widgets),cap!(out.backgrounds),cap!(out.tables),cap!(out.maps),cap!(out.marks),cap!(out.inline_maths),cap!(out.wrap_rows),cap!(out.rtl_rows)];
          crate::memdiag::line(format_args!("{{\\"rows\\":{},\\"row_capacity\\":{},\\"channel_bytes\\":{:?},\\"glyph_rc_size\\":{},\\"grid_input\\":{}}}",out.wrapped.len(),out.wrapped.capacity(),fields,std::mem::size_of::<WrappedLine>(),region_cols.len()));
        }
        out.position_rows(base_font_size * LINE_HEIGHT_RATIO)
    }''')
probe=root/'src/ui/navigation_tests.rs'
with probe.open('a') as f:f.write((src/'workspace-probe.rs').read_text())

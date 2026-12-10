"""Apply the widget-only prototype to a disposable PERF-02 editor checkout."""
import argparse
from pathlib import Path

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('subject',type=Path)
p.add_argument('--instrumented',action='store_true')
p.add_argument('--lazy',action='store_true')
a=p.parse_args()
base=a.subject/'vendor/zorite-editor/src'

def apply(name, changes):
    path=base/name
    text=path.read_text()
    for old,new,n in changes:
        assert text.count(old)==n,(name,old,text.count(old),n)
        text=text.replace(old,new)
    path.write_text(text)

code=(Path(__file__).parent/('lazy.rs' if a.lazy else 'widgets.rs')).read_text()
apply('lib.rs', [('/// Per-logical-line shaping output',code+'/// Per-logical-line shaping output',1),('widgets: Vec<Option<Block>>,','widgets: WidgetRows,',1)])
apply('element.rs', [('widgets: Vec<Option<Block>>,','widgets: WidgetRows,',1),('widgets: vec![None; n]','widgets: WidgetRows::empty(n)',1),('    out.widgets.reserve_exact(row_count);\n','    out.widgets.expected = row_count;\n' if a.lazy else '',1),('for (i, w) in widgets.iter().enumerate()','for (i, w) in widgets.occupied()',2),('if let Some(Block::Image(img)) = w\n','if let Block::Image(img) = w\n',1),('if let Some(Block::Properties(p)) = w.as_ref()','if let Block::Properties(p) = w',1)])
if a.instrumented:
    # Count the physical directory capacity in the former growth slot, then report
    # actual boxed page allocations/count/bytes separately once per publication.
    apply('element.rs',[('cap!(out.widgets)','out.widgets.backing_bytes()',1)])
    apply('publication.rs',[('d.widgets.capacity()','d.widgets.dense.capacity()' if a.lazy else 'd.widgets.pages.capacity()',1),('doc.widgets.len(),','doc.widgets.len,',1)])
    if a.lazy:
        (base/'lib.rs').open('a').write('\nimpl WidgetRows { fn backing_bytes(&self) -> usize { self.dense.capacity()*std::mem::size_of::<Option<Block>>() } }\n')
    else: (base/'lib.rs').open('a').write('''\nimpl WidgetRows {\n    fn backing_bytes(&self) -> usize {\n        self.pages.capacity() * std::mem::size_of::<Option<Box<[Option<Block>; Self::PAGE]>>>()\n            + self.pages.iter().flatten().count() * Self::PAGE * std::mem::size_of::<Option<Block>>()\n    }\n}\n''')

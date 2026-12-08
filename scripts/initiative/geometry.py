"""Install a read-only layout census in the disposable, already instrumented checkout.
Run separately from timing measurements. Never include pointer values in equivalence hashes.
"""

import sys
from pathlib import Path

root = Path(sys.argv[1])
gpui = root / "vendor/gpui-pre/src/text_system/line.rs"
s = gpui.read_text()
pivot = "impl WrappedLine {"
assert s.count(pivot) == 1
gpui.write_text(
    s.replace(
        pivot,
        pivot
        + """
    pub fn experiment_decoration_bytes(&self) -> usize {
        self.decoration_runs.capacity() * std::mem::size_of::<DecorationRun>()
    }
""",
    )
)
p = root / "vendor/zorite-editor/src/element.rs"
s = p.read_text()
a = "        self.layout_height = y.max(needed);"
assert s.count(a) == 1
p.write_text(
    s.replace(
        a,
        a
        + r"""
        if std::env::var_os("NXMD_GEOMETRY_PROBE").is_some() {
            use std::hash::{Hash,Hasher};
            let mut h=std::collections::hash_map::DefaultHasher::new();
            let mut off=0usize; let mut solo=0usize; let mut bytes=0usize;
            let n=self.heights.len();
            assert!([self.wrapped.len(),self.line_tops.len(),self.widgets.len(),self.backgrounds.len(),
                self.maps.len(),self.marks.len(),self.tables.len(),self.inline_maths.len(),self.rtl_rows.len(),
                self.wrap_rows.len()].iter().all(|v| *v==n));
            for i in 0..n {
                let w=&self.wrapped[i];
                let simple=self.tables[i].is_none() && self.widgets[i].is_none()
                    && self.marks[i].is_none() && self.rtl_rows[i].is_none() && self.backgrounds[i].is_none()
                    && self.inline_maths[i].is_empty() && !w.text.is_empty();
                if self.line_tops[i]>px(720.) && simple {
                    off+=1;
                    if std::rc::Rc::strong_count(w)==1 {
                        solo+=1;
                        bytes+=std::mem::size_of::<WrappedLine>()+2*std::mem::size_of::<usize>()+w.experiment_decoration_bytes();
                    }
                }
                if n<=5000 {
                    format!("{:?}",**w).hash(&mut h);
                    format!("{:?}",(self.line_tops[i],self.heights[i],self.wrap_rows[i],&self.maps[i])).hash(&mut h);
                    (self.widgets[i].is_some(),self.marks[i].is_some(),self.rtl_rows[i].is_some()).hash(&mut h);
                    if let Some(b)=self.backgrounds[i] {format!("{:?}",(b.color,b.width,b.top,b.bottom)).hash(&mut h);}
                    if let Some(t)=&self.tables[i] {
                        format!("{:?}",(&t.col_widths,&t.cell_ranges,t.pad,t.is_header,t.is_separator,t.is_last)).hash(&mut h);
                        for c in t.projected.iter(){ format!("{:?}",(&c.text,&c.runs,&c.map)).hash(&mut h); }
                    }
                    for m in &self.inline_maths[i]{format!("{:?}",(m.display_off,m.len,&m.source,m.width,m.height)).hash(&mut h);}
                }
            }
            crate::memdiag::line(format_args!("{{\"geometry_rows\":{n},\"digest\":{},\"simple_below_720\":{off},\"sole_wrappers\":{solo},\"wrapper_and_dec_bytes\":{bytes}}}",h.finish()));
        }""",
    )
)

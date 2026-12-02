from pathlib import Path
import sys
src=Path(sys.argv[1])/'vendor/zorite-editor/src'
def rep(p,a,b):
 s=p.read_text(); assert s.count(a)==1,(a,s.count(a));p.write_text(s.replace(a,b))
def append(p,s):
 with p.open('a') as f:f.write(s)
e=src/'element.rs';l=src/'lib.rs'
rep(l,'        let lines: Vec<&str> = self.content.split(\'\\n\').collect();\n        let mut fence_odd', '        let _scan=Phase("scan",std::time::Instant::now());\n        let lines: Vec<&str> = self.content.split(\'\\n\').collect();\n        let mut fence_odd')
append(l,'''
struct Phase(&'static str,std::time::Instant);
impl Drop for Phase {fn drop(&mut self){eprintln!("TIME {} {}",self.0,self.1.elapsed().as_micros())}}
''')
rep(e,'    let mut out = ShapedDoc::default();','''    let pass=std::time::Instant::now();
    use std::time::{Instant,Duration};
    let mut ns=[Duration::ZERO;9]; let mut n=[0usize;5];
    let mut out = ShapedDoc::default();''')
rep(e,'    let region_cols = {','    let col_clock=Instant::now(); let region_cols = {')
rep(e,'                            let widths = measure_table_columns(', '                            let met=Instant::now(); n[0]+=1; let widths = measure_table_columns(')
rep(e,'                            metrics.entries.entry(source.into())','                            ns[0]+=met.elapsed(); metrics.entries.entry(source.into())')
rep(e,'                        m.allocate(available, |col| {','                        let al=Instant::now(); n[1]+=1; let result=m.allocate(available, |col| {')
rep(e,'r.col_widths_attr.as_ref()?.get(col).copied()\n                        })','r.col_widths_attr.as_ref()?.get(col).copied()\n                        });ns[1]+=al.elapsed();result')
rep(e,'    let table_row_h = base_font_size', '    ns[2]=col_clock.elapsed(); let table_row_h = base_font_size')
rep(e,'        let table = region\n', '        let tc=Instant::now(); let table = region\n')
rep(e,'                let (ranges, projected) = cached.unwrap_or_else(|| {','                let (ranges, projected) = cached.unwrap_or_else(|| { n[2]+=1;')
rep(e,'        // A line shows full source','        ns[3]+=tc.elapsed();\n        // A line shows full source')
rep(e,'        let (shaped_text, runs, bg, map) = if','        let pc=Instant::now(); let (shaped_text, runs, bg, map) = if')
rep(e,'        let line_wrap = if table.is_some()', '        ns[4]+=pc.elapsed(); let gc=Instant::now(); let line_wrap = if table.is_some()')
rep(e,'            let line = shape_runs(window, &shaped_text','            n[3]+=1; let line = shape_runs(window, &shaped_text')
rep(e,'        if let Some(wl) = wrapped_line {','        ns[5]+=gc.elapsed(); let rc=Instant::now(); if let Some(wl) = wrapped_line {')
rep(e,'                                let r = table_row_wrap_rows(', '                                n[4]+=1; let r = table_row_wrap_rows(')
rep(e,'    }\n    // A code block running to the end', '        ns[6]+=rc.elapsed();\n    }\n    // A code block running to the end')
rep(e,'    out.position_rows(base_font_size * LINE_HEIGHT_RATIO)','''    let pos=Instant::now();let out=out.position_rows(base_font_size*LINE_HEIGHT_RATIO);ns[7]=pos.elapsed();ns[8]=pass.elapsed();
    eprintln!("SHAPE rows={} tables={} us={:?} counts={:?}",out.wrapped.len(),regions.len(),ns.map(|v|v.as_micros()),n);out''')
rep(e,'    ) -> PrepaintState {','    ) -> PrepaintState {\n        let _phase=Phase("prepaint",std::time::Instant::now());')
rep(e,'        let focus = self.editor.read(cx).focus_handle.clone();','        let _paint=Phase("paint",std::time::Instant::now()); let focus = self.editor.read(cx).focus_handle.clone();')
rep(e,'        PrepaintState {\n            stamp:', '        eprintln!("VISIBLE rows={} grid={}",visible.len(),tables[visible.clone()].iter().flatten().count());\n        PrepaintState {\n            stamp:')
rep(e,'            editor.layout = PublishedLayout {','            let start=std::time::Instant::now(); let old=std::mem::replace(&mut editor.layout,PublishedLayout {')
rep(e,'                paint_font: Some(font.clone()),\n            };','                paint_font: Some(font.clone()),\n            }); let swap=start.elapsed(); let drop_start=std::time::Instant::now();drop(old);eprintln!("PUBLISH swap_us={} retire_us={}",swap.as_micros(),drop_start.elapsed().as_micros());')
append(src/'responsive_span_tests.rs','''
#[gpui::test]
fn decision_work(cx:&mut gpui::TestAppContext){
 use std::time::Instant;
 let text=std::fs::read_to_string(std::env::var("RS_DOC").unwrap()).unwrap();
 let v=editor(&text,740.,cx);
 for action in ["cold","warm1","warm2","warm3","end","q","left","copy","undo","settled"] {
   eprintln!("BEGIN {action}");
   v.update(cx,|e,w,cx| {
     let clock=Instant::now();match action {
      "end"=>e.doc_end(&DocEnd,w,cx),
      "q"=>e.replace_text_in_range(None,"q",w,cx),
      "left"=>e.select_left(&SelectLeft,w,cx),
      "copy"=>{assert_eq!(&e.content[e.selected_range.clone()],"q");e.copy(&Copy,w,cx)},
      "undo"=>{e.undo(&Undo,w,cx);assert_eq!(e.content.as_bytes(),text.as_bytes())},
      _=>()
     };eprintln!("ACTION {} {} rev={} selection={:?}",action,clock.elapsed().as_micros(),e.content_gen,e.selected_range);
   }).unwrap();
   draw(v,cx);eprintln!("END {action}");
 }
}
''')

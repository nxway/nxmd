"""Disposable cold ownership counterfactual, strictly for the top-open 780x360 GPUI fixture.
Keep the actual shape/height computation and all unsupported contexts. Never install in a product.
"""

import sys
from pathlib import Path

d = Path(sys.argv[1])
p = d / "vendor/zorite-editor/src/element.rs"
s = p.read_text()
a = "    let mut grid_lines = std::collections::HashMap::new();"
assert s.count(a) == 1
s = s.replace(
    a,
    a
    + """
    let cold_trial=std::env::var_os("NXMD_COLD_TRIAL").is_some() && band.is_none();
    let mut measured_placeholder: Option<std::rc::Rc<WrappedLine>>=None;
""",
)
a = "            out.wrapped.push(wl);\n            out.heights.push(h);"
assert s.count(a) == 1
s = s.replace(
    a,
    """            // The test window starts at the top. Two complete fixture viewport heights of overscan.
            // Only confirmed plain rows whose exact line heights have just been cached.
            let keep_metric_only=cold_trial && y_acc>px(720.) && plain_hkey.is_some()
                && out.rtl_rows.last().is_some_and(Option::is_none) && widget.is_none()
                && bg.is_none() && table.is_none() && wl.text.as_ref()==line && mark.is_none() && line_inline_math.is_empty()
                && caret_row!=Some(idx) && selection.0==selection.1;
            let stored=if keep_metric_only {
                measured_placeholder.get_or_insert_with(|| std::rc::Rc::new(
                    shape_runs(window,&SharedString::default(),base_font_size,&[],wrap_width).pop().unwrap_or_default()
                )).clone()
            } else {wl};
            out.wrapped.push(stored);
            out.heights.push(h);""",
)
p.write_text(s)
p = d / "src/ui/navigation_tests.rs"
s = p.read_text()
a = '    point("settled");'
assert s.count(a) == 1
p.write_text(
    s.replace(
        a,
        a
        + """
    if std::env::var_os("NXMD_JUMP_PROBE").is_some() {
        let (live,len)=lab.view.update(cx,|s,_,cx|{
            let e=s.tabs[index].editor().unwrap().read(cx);
            (s.live_document(index,cx).unwrap(),e.text().len())
        }).unwrap();
        for dest in [len,0,len,0,len,0] {
            let at=std::time::Instant::now();
            let receipt=lab.jump(live.clone().at(dest),cx);
            lab.frames(cx,&receipt);
            assert_eq!(receipt.status(),JumpStatus::Visible);
            let (caret,bounds)=lab.view.update(cx,|s,_,cx|{
                let e=s.tabs[index].editor().unwrap().read(cx);(e.cursor(),e.caret_screen_bounds().unwrap())
            }).unwrap();
            assert_eq!(caret,dest);
            assert!(bounds.top()<px(360.0) && bounds.bottom()>px(0.0),"{bounds:?}");
            m::line(format_args!("{{\\"anchor\\":{dest},\\"jump_ns\\":{},\\"top\\":{},\\"bottom\\":{}}}",at.elapsed().as_nanos(),f32::from(bounds.top()),f32::from(bounds.bottom())));
        }
    }
""",
    )
)

"""Install a second isolated experiment after diagnose.py. No change to a receipt or tolerance."""
from pathlib import Path
import sys

subject = Path(sys.argv[1])
p = subject / "src/ui/navigation_tests.rs"
s = p.read_text()
a = '    let path=lab.dir.path().join("vault/left/A.md");'
assert s.count(a) == 1
p.write_text(s.replace(a, '''    if let Ok(value)=std::env::var("NXMD_EOF_SCALE") {
        cx.simulate_window_scale_factor_change(lab.view.into(),value.parse::<f32>().unwrap());
    }
''' + a))
# Independently observe ordinary keyboard follow through explicit, unforced and forced frames.
p = subject / "src/ui/navigation_tests.rs"
s = p.read_text()
anchor = '    if std::env::var_os("NXMD_JUMP_PROBE").is_some() {'
assert s.count(anchor) == 1
p.write_text(s.replace(anchor, r'''    if std::env::var_os("NXMD_EOF_KEYBOARD").is_some() {
        lab.view.update(cx,|s,w,cx| {
            assert!(s.tabs[index].editor().unwrap().read(cx).focus_handle(cx).is_focused(w));
            w.dispatch_action(Box::new(zorite_editor::DocStart),cx);
        }).unwrap();
        draw(cx);
        lab.view.update(cx,|_,w,cx| w.dispatch_action(Box::new(zorite_editor::DocEnd),cx)).unwrap();
        for frame in 0..5 {
            if frame>0 {draw(cx);}
            lab.view.update(cx,|s,_,cx|{
                let e=s.tabs[index].editor().unwrap().read(cx);
                eprintln!("KEYBOARD frame={} cursor={} bounds={:?} offset={:?}",frame,e.cursor(),e.bounds_for_offset(e.cursor()),s.document_scroll.offset());
            }).unwrap();
        }
        return;
    }
''' + anchor))
p = subject / "vendor/zorite-editor/src/source_navigation.rs"
s = p.read_text()
a = '            let phase = if caret.is_some() {'
assert s.count(a) == 1
p.write_text(s.replace(a, '''            // Compare actual framework snapping before and after the requested correction.
            let expected = old.y + grid.step(dy);
            let before = window.pixel_snap(old.y);
            let after = window.pixel_snap(expected);
            eprintln!("SNAP actual={} proposed={} painted={} proposed_paint={} old_f64={} proposed_f64={}",
                f32::from(old.y), f32::from(expected), f32::from(before), f32::from(after),
                window.pixel_snap_f64(f32::from(old.y) as f64), window.pixel_snap_f64(f32::from(expected) as f64));
            // Counterfactual for this one collision. A following current paint must pass
            // the unchanged full rectangle and progress checks before Visible is reported.
            let dy=if std::env::var_os("NXMD_EOF_SNAP_TRIAL").is_some() && before == after {
                dy + px(1.0f32.copysign(f32::from(dy)) / window.scale_factor())
            } else {dy};
''' + a))

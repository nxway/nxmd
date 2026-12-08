"""Install the unchanged strict assertions plus non-mutating geometry observers into a disposable subject."""
import ast
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
subject = Path(sys.argv[1])
tree = ast.parse((here.parent / "initiative/cold.py").read_text())
strict = next(node.value for node in ast.walk(tree) if isinstance(node, ast.Constant)
              and isinstance(node.value, str) and "for dest in [len,0,len,0,len,0]" in node.value)
# Replace only the optional timer output; print actual receipt plus signed edges before assertions.
strict = strict.replace('m::line(format_args!', 'eprintln!').replace('f32::from(bounds.bottom())));','f32::from(bounds.bottom()));')
pos = '            assert_eq!(receipt.status(),JumpStatus::Visible);'
assert strict.count(pos) == 1
strict = strict.replace(pos, '''
            lab.view.update(cx,|s,_,cx|{
                let e=s.tabs[index].editor().unwrap().read(cx);
                let v=s.document_scroll.bounds();
                eprintln!("RECEIPT {:?} byte={} cursor={} caret={:?} viewport=({},{},{},{}) scroll={:?} limit={:?}",
                    receipt.status(),dest,e.cursor(),e.caret_screen_bounds(),f32::from(v.left()),f32::from(v.top()),f32::from(v.right()),f32::from(v.bottom()),s.document_scroll.offset(),s.document_scroll.max_offset());
            }).unwrap();
''' + pos)
start = '''
#[gpui::test]
fn perf04_strict_eof(cx: &mut TestAppContext) {
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        crate::ui::bind_workspace_keys(cx);
    });
    let lab = Fixture::new(cx);
    let path=lab.dir.path().join("vault/left/A.md");
    std::fs::copy(std::env::var_os("NXMD_PROFILE_NOTE").unwrap(), &path).unwrap();
    let draw = |cx: &mut TestAppContext| {
        cx.update_window(lab.view.into(), |_, w, cx| {
            w.refresh(); w.draw(cx).clear(cx);
        }).unwrap();
    };
    draw(cx);
    let index=lab.view.update(cx,|s,w,cx|s.navigate(s.document("left/A.md".into()),w,cx).unwrap().tab).unwrap();
    draw(cx); draw(cx); draw(cx);
'''
assert 'NXMD_JUMP_PROBE' in strict
with (subject / 'src/ui/navigation_tests.rs').open('a') as f:
    f.write(start + strict + '}\n')
nav = subject / 'vendor/zorite-editor/src/source_navigation.rs'
prefix, section = nav.read_text().split('    fn reveal_position(', 1)
section, suffix = section.split('\n#[cfg(test)]', 1)
p = '        let dy = if let Some(caret) = caret {'
assert section.count(p) == 1
section = section.replace(p, '''        eprintln!("FRAME byte={} row={} row_h={} caret={:?} viewport=({},{},{},{}) offset={} limit={} scale={}", offset, row,
            f32::from(self.line_h(row)), caret, f32::from(viewport.left()), f32::from(viewport.top()), f32::from(viewport.right()),
            f32::from(viewport.bottom()), f32::from(scroll.offset().y), f32::from(scroll.max_offset().y),window.scale_factor());
''' + p)
p = '        if !grid.within(dy) {'
section = section.replace(p, '''        eprintln!("DELTA y={}",f32::from(dy));
''' + p)
section = section.replace('return RevealResult::Unavailable;', 'eprintln!("REJECT reveal_position line {}", line!()); return RevealResult::Unavailable;')
nav.write_text(prefix + '    fn reveal_position(' + section + '\n#[cfg(test)]' + suffix)

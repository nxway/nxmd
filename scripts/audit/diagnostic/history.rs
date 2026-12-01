
#[gpui::test]
fn f4_snapshot_payload(cx: &mut gpui::TestAppContext) {
    for formatted in [false, true] {
        let mut row = if formatted { "**東京** note " } else { "xx東京xx note " }.to_owned();
        row.push_str(&" ".repeat(63-row.len()));
        row.push('\n');
        let source = row.repeat(4096);
        let win = editor(&source, 900., cx);
        win.update(cx, |e, _, cx| {
            for i in 1..=320 {
                let end=e.text().len();
                e.replace_range(end..end,"xy",cx);
                if i%32==0 {
                    let bytes:usize=e.undo_stack.iter().map(|s|s.content.len()).sum();
                    let capacity:usize=e.undo_stack.iter().map(|s|s.content.capacity()).sum();
                    eprintln!("F4 snapshots formatted={formatted} edit={i} depth={} length={bytes} capacity={capacity}",e.undo_stack.len());
                    assert!(e.undo_stack.len()<=256 && capacity as f64 <= 1.25*bytes as f64+1048576.);
                }
            }
        }).unwrap();
    }
}

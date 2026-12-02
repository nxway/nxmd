#[gpui::test]
fn rs01_glyph_work(cx: &mut gpui::TestAppContext) {
    let source = std::fs::read_to_string(std::env::var("RS01_NOTE").unwrap()).unwrap();
    let view = editor(&source, 740., cx);
    draw(view, cx);
    eprintln!("PHASE warm");
    for _ in 0..3 {
        draw(view, cx);
    }
    eprintln!("PHASE local reveal");
    view.update(cx, |e, _, cx| {
        let byte = e.text().find("dimensions").unwrap_or(e.text().len());
        e.move_to(byte, cx);
    }).unwrap();
    draw(view, cx);
    eprintln!("PHASE tail edit");
    view.update(cx, |e, _, cx| e.replace_range(e.text().len()..e.text().len(), "x", cx)).unwrap();
    draw(view, cx);
    view.update(cx, |e, w, cx| {
        e.undo(&Undo, w, cx);
        assert_eq!(e.content.as_bytes(), source.as_bytes());
    }).unwrap();
}

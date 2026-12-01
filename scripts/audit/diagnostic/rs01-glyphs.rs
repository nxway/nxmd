#[gpui::test]
fn rs01_glyph_work(cx: &mut gpui::TestAppContext) {
    let source = std::fs::read_to_string(std::env::var("RS01_NOTE").unwrap()).unwrap();
    let view = editor(&source, 740., cx);
    draw(view, cx);
    eprintln!("PHASE warm");
    for _ in 0..3 {
        draw(view, cx);
    }
    eprintln!("PHASE edit");
    view.update(cx, |e, _, cx| e.replace_range(0..0, "x", cx)).unwrap();
    draw(view, cx);
    view.update(cx, |e, w, cx| {
        e.undo(&Undo, w, cx);
        assert_eq!(e.content.as_bytes(), source.as_bytes());
    }).unwrap();
}

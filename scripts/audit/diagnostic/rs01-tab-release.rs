#[gpui::test]
fn rs01_tab_releases_published_glyphs(cx: &mut TestAppContext) {
    let lab = Fixture::new(cx);
    fs::write(lab.dir.path().join("vault/left/A.md"), "intro\n| H |\n|---|\n| 同 |\n| 同 |").unwrap();
    for _ in 0..10 {
        let tab = lab.view.update(cx, |ws, w, cx| {
            ws.navigate(ws.document("left/A.md".into()), w, cx).unwrap().tab
        }).unwrap();
        cx.update_window(lab.view.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); }).unwrap();
        let released = lab.view.update(cx, |ws, w, cx| {
            let released = ws.tabs[tab].editor().unwrap().read(cx).rs01_glyph_released();
            assert!(!released());
            ws.close_index(tab, w, cx);
            released
        }).unwrap();
        cx.update_window(lab.view.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); }).unwrap();
        cx.run_until_parked();
        assert!(released());
    }
}

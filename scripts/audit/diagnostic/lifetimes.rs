
#[gpui::test]
fn f4_destroyed_editor_owners(cx: &mut TestAppContext) {
    let lab = Fixture::new(cx);
    let mut retired = Vec::new();
    for cycle in 0..50 {
        let weak = lab.view.update(cx, |ws, window, cx| {
            let item = ws.navigate(ws.document("left/A.md".into()), window, cx).unwrap();
            let editor = ws.tabs[item.tab].editor().unwrap().downgrade();
            ws.close_index(item.tab, window, cx);
            assert!(ws.tabs.is_empty());
            editor
        }).unwrap();
        retired.push(weak);
        cx.update_window(lab.view.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); }).unwrap();
        cx.run_until_parked();
        let live = retired.iter().filter(|e| e.upgrade().is_some()).count();
        eprintln!("F4 editor-close cycle={} remaining={live}", cycle + 1);
        assert_eq!(live, 0);
    }
}

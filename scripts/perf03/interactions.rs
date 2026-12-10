#[gpui::test]
fn perf03_widget_interactions(cx: &mut TestAppContext) {
    use std::time::Instant;
    use std::io::Write;
    cx.update(|cx| { zorite_editor::bind_keys(cx); crate::ui::bind_workspace_keys(cx); });
    let f=Fixture::new(cx);
    let file=f.dir.path().join("vault/left/A.md");
    let fixture=fs::read_to_string(std::env::var_os("PERF03_ACTION_FIXTURE").unwrap()).unwrap();
    fs::write(&file, &fixture).unwrap();
    let index=f.view.update(cx,|s,w,cx|s.navigate(s.document("left/A.md".into()),w,cx).unwrap().tab).unwrap();
    let editor=f.view.update(cx,|s,_,cx| {
        let ed=s.tabs[index].editor().unwrap().clone();
        ed.update(cx,|e,_|e.set_clipboard_writer(Rc::new(|text,cx|cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned())))));
        ed
    }).unwrap();
    let draw=|cx: &mut TestAppContext| cx.update_window(f.view.into(),|_,w,cx|{ w.refresh(); w.draw(cx).clear(cx); }).unwrap();
    draw(cx);
    let anchors=[fixture.find("Alpha").unwrap(),fixture.find("Zulu").unwrap()];
    let mut log=fs::File::create(std::env::var_os("PERF03_ACTION_LOG").unwrap()).unwrap();
    for i in 0..22 {
        let pos=anchors[i%2];
        let target=f.view.update(cx,|s,_,cx|s.live_document(index,cx).unwrap().at(pos)).unwrap();
        let start=Instant::now();
        let receipt=f.jump(target,cx); f.frames(cx,&receipt); assert_eq!(receipt.status(),JumpStatus::Visible);
        let reveal=start.elapsed().as_nanos();
        f.view.update(cx,|s,w,cx|editor.update(cx,|e,cx| {
            let geom=e.bounds_for_offset(pos).unwrap();
            assert!(s.document_scroll.bounds().contains(&geom.center()));
            assert_eq!(e.character_index_for_point(point(geom.left(),geom.center().y),w,cx), Some(fixture[..pos].encode_utf16().count()));
        })).unwrap();
        let start=Instant::now();
        cx.simulate_keystrokes(f.view.into(),"shift-right ctrl-c"); draw(cx);
        cx.update(|cx|assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(),&fixture[pos..pos+1]));
        let select=start.elapsed().as_nanos();
        let start=Instant::now();
        f.view.update(cx,|_,_,cx|editor.update(cx,|e,cx|e.replace_range(pos..pos+1,"x",cx))).unwrap(); draw(cx);
        let edit=start.elapsed().as_nanos();
        assert_eq!(f.view.update(cx,|_,_,cx|editor.read(cx).committed_text()[pos..pos+1].to_owned()).unwrap(),"x");
        let start=Instant::now();
        cx.simulate_keystrokes(f.view.into(),"ctrl-z"); draw(cx);
        let undo=start.elapsed().as_nanos();
        f.view.update(cx,|_,_,cx|assert_eq!(editor.read(cx).committed_text(),fixture)).unwrap();
        writeln!(log,"{{\"i\":{i},\"reveal\":{reveal},\"select\":{select},\"edit\":{edit},\"undo\":{undo}}}").unwrap();
    }
    f.view.update(cx,|s,_,cx|{ s.checkpoint_now(index,cx).unwrap(); assert!(s.save_tab(index,cx)); }).unwrap();
    assert_eq!(fs::read(file).unwrap(),fixture.as_bytes());
}

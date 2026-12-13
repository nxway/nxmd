// Loaded exclusively inside ui::navigation::navigation_tests in a throwaway worktree.
fn lab_case(cx: &mut TestAppContext, shape: &str, src: String, offset: usize, deferred: bool, resize: bool) {
    let f = Fixture::new(cx);
    let path = f.dir.path().join("vault/restore.md");
    fs::write(&path, &src).unwrap();
    let t = std::time::Instant::now();
    let file = f.view.update(cx, |s,w,cx| {
        let saved=s.snapshot_reader().unwrap().read(Path::new("restore.md")).unwrap();
        assert_eq!(saved.text().as_bytes(),src.as_bytes());
        s.navigate(s.document("restore.md".into()).restore(),w,cx).unwrap();
        saved
    }).unwrap();
    let opened = t.elapsed().as_micros();
    let draw = |cx: &mut TestAppContext| cx.update_window(f.view.into(), |_,w,cx| {
        w.refresh(); w.draw(cx).clear(cx);
    }).unwrap();
    if deferred { draw(cx); }
    let (rc,rev) = f.view.update(cx, |s,w,cx| {
        let rev=s.tabs[0].editor().unwrap().read(cx).source_revision().unwrap();
        // Existing Stage 3 implementation without the history-staging wrapper.
        let result=s.open_destination(file.at(offset),None,RevealTarget::Caret,w,cx).unwrap();
        assert!(result.reused);
        if resize { w.resize(size(px(560.),px(320.))); w.bounds_changed(cx); }
        (result.jump.unwrap(),rev)
    }).unwrap();
    f.frames(cx,&rc);
    assert_eq!(rc.status(),JumpStatus::Visible);
    let visible=t.elapsed().as_micros();
    let inspect = |cx:&mut TestAppContext| f.view.update(cx,|s,_,cx|{
        let e=s.tabs[0].editor().unwrap().read(cx);
        assert!(e.has_source_caret_at(offset));
        assert_eq!(e.source_revision(),Some(rev));
        assert_eq!(e.committed_text(),src);
        assert_eq!(s.tabs[0].generation,0);
        assert!(!s.history.available(false) && !s.history.available(true));
        let center=e.bounds_for_offset(offset).unwrap().center();
        assert!(s.document_scroll.bounds().contains(&center));
        (s.document_scroll.offset(),center)
    }).unwrap();
    let (scroll,center)=inspect(cx);
    assert!(scroll.y<px(-100.));
    if !resize {
        f.view.update(cx,|s,_,_|s.document_scroll.set_offset(point(px(0.),px(0.)))).unwrap();
        draw(cx);
        f.view.update(cx,|s,_,_|{
            assert_eq!(s.document_scroll.offset().y,px(0.));
            s.document_scroll.set_offset(scroll);
        }).unwrap();
        draw(cx);
        assert_eq!(inspect(cx),(scroll,center));
    }
    assert_eq!(fs::read(path).unwrap(),src.as_bytes());
    let recovery=f.dir.path().join("config/recovery-v1");
    if recovery.exists(){assert_eq!(fs::read_dir(recovery).unwrap().count(),0);}
    eprintln!("LAB {shape} {} {offset} {deferred} {resize} {opened} {visible} {:?} {:?}",src.len(),scroll,center);
}

#[gpui::test]
fn ws_lab_shapes(cx: &mut TestAppContext) {
    for (name,block,target) in [
        ("bom","\u{feff}line\r\n東京 e\u{301} 👩‍💻\r\n","東京"),
        ("rtl","عربي **שלום** English\n\n","שלום"),
        ("grid","| A | B |\n| --- | --- |\n| A | hello |\n\n","hello"),
        ("image","![small](pic.png)\n\nrow\n\n","row"),
        ("tail","last line\n","")
    ] {
        let src=block.repeat(48);
        let at=src.rfind(target).unwrap();
        for resize in [false,true] {lab_case(cx,name,src.clone(),at,true,resize);}
    }
}

#[gpui::test]
fn ws_lab_load(cx: &mut TestAppContext) {
    let unit="Some ordinary text, **markup**, 日本 and [link](#x).\n\n";
    for size in [10240,102400,1048576] {
        let src=unit.repeat(size/unit.len());
        let at=src.rfind("ordinary").unwrap();
        for i in 0..6 {lab_case(cx,"body",src.clone(),at,matches!(i,1|2|5),false);}
    }
}

include!("restart.rs");

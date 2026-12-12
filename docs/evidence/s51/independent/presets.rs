
fn review_preset(cx:&mut TestAppContext,theme:crate::theme::Preset) {
    cx.update(|cx| theme.install(cx));
    let source="# 東京\r\n\r\nММММ **μέλι**\n| key | value |\n|---|---|\n| Д | **needle** |";
    let f=Fixture::new(cx,source);
    let p=theme.palette();
    let contents=|cx:&mut TestAppContext| cx.update(|cx|f.doc.read(cx).committed_text().to_owned());
    let clip=|cx:&mut TestAppContext| cx.update(|cx|cx.read_from_clipboard().unwrap().text().unwrap());
    f.keys(cx,"ctrl-a ctrl-c");
    f.draw(cx);
    assert_eq!(clip(cx),source);
    let (generation,revision,selection)=f.view.update(cx,|s,w,cx|{
        let e=f.doc.read(cx);
        assert!(w.painted_quads().iter().any(|q|q.background==gpui::Background::from(rgb(p.canvas))));
        assert!(w.painted_quads().iter().any(|q|q.background==gpui::Background::from(rgba(p.selection_rgba))));
        (s.tabs[s.active].generation,e.source_revision(),e.selection_generation())
    }).unwrap();
    f.keys(cx,"ctrl-f");
    f.paste(cx,"needle");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    f.view.update(cx,|s,w,cx|{
        assert_eq!(s.find.as_ref().unwrap().matches.len(),1);
        assert!(s.find.as_ref().unwrap().field.read(cx).focus_handle(cx).is_focused(w));
        assert!(w.painted_quads().iter().any(|q|q.background==gpui::Background::from(rgb(p.find_active))));
    }).unwrap();
    f.keys(cx,"escape ctrl-c");
    assert_eq!(clip(cx),source);
    f.view.update(cx,|s,w,cx|{
        let e=f.doc.read(cx);
        assert!(s.find.is_none());
        assert!(e.focus_handle(cx).is_focused(w));
        assert_eq!((s.tabs[s.active].generation,e.source_revision(),e.selection_generation()),(generation,revision,selection));
    }).unwrap();
    f.keys(cx,"ctrl-x");
    assert_eq!(clip(cx),source);
    assert_eq!(contents(cx),"");
    f.keys(cx,"ctrl-z");
    assert_eq!(contents(cx),source);
    f.keys(cx,"ctrl-y");
    assert_eq!(contents(cx),"");
    f.keys(cx,"ctrl-z");
    assert_eq!(contents(cx),source);
    assert_eq!(std::fs::read(f.root.join("note.md")).unwrap(),source.as_bytes());
}
#[gpui::test] fn s51_review_graphite(cx:&mut TestAppContext){review_preset(cx,crate::theme::Preset::Graphite)}
#[gpui::test] fn s51_review_dark(cx:&mut TestAppContext){review_preset(cx,crate::theme::Preset::Dark)}
#[gpui::test] fn s51_review_bright(cx:&mut TestAppContext){review_preset(cx,crate::theme::Preset::Bright)}

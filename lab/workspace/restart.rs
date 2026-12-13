// Validation-only open / close / fresh Workspace. Uses the existing Session loader
// to demonstrate what an older binary can read and what it drops on rewrite.
#[gpui::test]
fn ws_lab_restart(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    let profile = dir.path().join("data");
    fs::create_dir(&root).unwrap();
    let path=root.join("one.md");
    let src="本文 \r\n\r\nabc def\r\n".repeat(90);
    let at=src.rfind("def").unwrap();
    fs::write(&path,&src).unwrap();
    fs::write(root.join("two.md"),"second").unwrap();
    let owner=test_profile(profile);
    let seed=serde_json::json!({"version":2,"generation":42,"workspaces":[],"window":null,
        "vault":root,"recent":[root],"tabs":["two.md","one.md"],"active":1,
        "sidebar_width":207.0,"sidebar_visible":false});
    fs::write(owner.session_path(),serde_json::to_vec(&seed).unwrap()).unwrap();
    let mut previous=None;
    let mut negative:Option<DocumentRequest>=None;
    let archived=nxmd::recovery::fingerprint(src.as_bytes());
    for iteration in 0..3 {
        let session=Session::load(&owner.session_path()).unwrap();
        assert_eq!(session.tabs.len(),2);
        let view=cx.open_window(size(px(780.),px(360.)),|w,cx| {
            Workspace::from_session(w,cx,session,Some(Vault::open(&root).unwrap()),owner.clone())
        });
        let config:serde_json::Value=serde_json::from_slice(&fs::read(owner.session_path()).unwrap()).unwrap();
        assert!(config.get("workspaces").is_none());
        let target=view.update(cx,|s,w,cx|{
            assert_eq!(s.active,1);
            assert_eq!(s.tabs.len(),2);
            assert_eq!(s.sidebar_width,207.);
            assert!(!s.sidebar);
            let fresh=s.snapshot_reader().unwrap().read(Path::new("one.md")).unwrap();
            if let Some(old)=negative.clone() {
                assert!(matches!(s.open_destination(old,None,RevealTarget::Caret,w,cx),Err(NavigationError::PreviousVault)));
                assert_eq!(s.tabs[1].editor().unwrap().read(cx).cursor(),0);
            } else {negative=Some(fresh.at(at));}
            // Build inside the new vault lifetime. The revision is saved data,
            // never replaced by a newer digest to force a stale offset through.
            let mut req=s.document("one.md".into());
            req.intent=Intent::Jump { revision:Revision::File(archived.clone()),offset:at };
            let result=s.open_destination(req,None,RevealTarget::Caret,w,cx);
            if iteration==2 {
                assert!(matches!(result,Err(NavigationError::Stale)));
                assert_eq!(s.tabs[1].editor().unwrap().read(cx).cursor(),0);
                return None
            }
            result.unwrap().jump
        }).unwrap();
        if let Some(rc)=target {
            let paint=|cx:&mut TestAppContext| cx.update_window(view.into(),|_,w,cx| {
                w.refresh(); w.draw(cx).clear(cx);
            }).unwrap();
            for _ in 0..6 { if rc.status()!=JumpStatus::AwaitingLayout {break;} paint(cx); }
            assert_eq!(rc.status(),JumpStatus::Visible);
            if let Some(offset)=previous {
                view.update(cx, |s,_,_| s.document_scroll.set_offset(offset)).unwrap();
                paint(cx);
            } else {
                // Deliberately save a nearby non-default viewport.
                view.update(cx,|s,_,_|{
                    let p=s.document_scroll.offset();
                    s.document_scroll.set_offset(point(p.x,p.y+px(3.)));
                }).unwrap();
                paint(cx);
            }
            let p=view.update(cx, |s,_,cx|{
                let editor=s.tabs[1].editor().unwrap().read(cx);
                assert!(editor.has_source_caret_at(at));
                assert!(s.document_scroll.bounds().contains(&editor.bounds_for_offset(at).unwrap().center()));
                assert_eq!(editor.committed_text(),src);
                s.document_scroll.offset()
            }).unwrap();
            if let Some(offset)=previous { assert_eq!(p,offset); }
            previous=Some(p);
        }
        view.update(cx,|s,w,_|{
            assert!(!s.history.available(false) && !s.history.available(true));
            assert!(s.tabs.iter().all(|t|t.generation==0 && t.slot.is_none() && t.dirty.is_none()));
            w.remove_window();
        }).unwrap();
        cx.run_until_parked();
        let data=fs::read(&path).unwrap();
        if iteration==2 { assert_eq!(data,src.replacen("abc","xyz",1).as_bytes()); }
        else { assert_eq!(data,src.as_bytes()); }
        if iteration==1 { fs::write(&path,src.replacen("abc","xyz",1)).unwrap(); }
        eprintln!("RECREATE iteration={iteration} at={at} viewport={previous:?} version_retained=false");
    }
}

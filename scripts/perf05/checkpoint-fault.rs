// Append inside the workspace fixture in a second test binary on Unix.
#[cfg(unix)]
#[gpui::test]
fn perf05_checkpoint_permission_fault(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(cx, "origin\r\n");
    let path = f.root.join("note.md");
    f.view
        .update(cx, |_, w, cx| {
            f.doc.update(cx, |e, cx| {
                e.focus(w, cx);
                e.replace_range(0..6, "first", cx);
            });
        })
        .unwrap();
    let draft = f
        .view
        .update(cx, |s, _, cx| {
            let i = s.active;
            assert_eq!(s.tabs[i].generation, 1);
            s.checkpoint_now(i, cx).unwrap();
            std::fs::read_dir(s.recovery_root())
                .unwrap()
                .map(|r| r.unwrap().path().join("draft.json"))
                .find(|p| p.is_file())
                .unwrap()
        })
        .unwrap();
    let first = std::fs::read(&draft).unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[s.active].generation, 2);
            assert_eq!(f.doc.read(cx).committed_text(), "origin\r\n");
            f.doc
                .update(cx, |e, cx| e.replace_range(0..6, "branch界", cx));
        })
        .unwrap();
    let dir = draft.parent().unwrap();
    let permissions = std::fs::metadata(dir).unwrap().permissions();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let failed = f
        .view
        .update(cx, |s, _, cx| {
            let i = s.active;
            assert_eq!(s.tabs[i].generation, 3);
            let saved = s.save_tab(i, cx);
            (saved, s.tabs[i].checkpoint, s.tabs[i].issue.clone())
        })
        .unwrap();
    std::fs::set_permissions(dir, permissions).unwrap();
    assert!(!failed.0);
    assert_eq!(failed.1, 1);
    assert!(
        failed
            .2
            .as_deref()
            .unwrap()
            .contains("cannot protect editor draft")
    );
    assert_eq!(std::fs::read(&draft).unwrap(), first);
    assert_eq!(std::fs::read(&path).unwrap(), b"origin\r\n");
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.save_tab(s.active, cx));
            assert_eq!(s.tabs[s.active].checkpoint, 3);
            assert!(s.tabs[s.active].dirty.is_none());
        })
        .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), "branch界\r\n".as_bytes());
    assert!(!draft.exists());
    println!(
        "P5 unprivileged checkpoint denial retained generation=1, blocked note write, then saved generation=3 on retry"
    );
}

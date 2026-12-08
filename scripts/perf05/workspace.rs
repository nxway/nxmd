// Append inside the existing Find test fixture module in an isolated checkout.
#[gpui::test]
fn perf05_durable_history(cx: &mut TestAppContext) {
    let source = "\u{feff}原文\r\n";
    let edited = "\u{feff}原文\r\n界";
    let branch = "\u{feff}原文\r\n枝";
    let external = "\u{feff}外部\r\n";
    let f = Fixture::new(cx, source);
    let path = f.root.join("note.md");
    f.view
        .update(cx, |_, w, cx| {
            f.doc.update(cx, |e, cx| {
                e.focus(w, cx);
                e.set_cursor(source.len(), cx);
                e.replace_and_mark_text_in_range(None, "未", None, w, cx);
                assert_eq!(e.committed_text(), source);
            });
        })
        .unwrap();
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[s.active].generation, 0);
            f.doc.update(cx, |e, cx| {
                e.unmark_text(w, cx);
                e.replace_and_mark_text_in_range(None, "み", None, w, cx);
                e.replace_text_in_range(None, "界", w, cx);
            });
        })
        .unwrap();
    f.view
        .update(cx, |s, _, cx| {
            let i = s.active;
            assert_eq!(s.tabs[i].generation, 1);
            assert!(s.tabs[i].dirty.is_some());
            // Make the production tick's real-time deadline due deterministically.
            s.tabs[i].dirty = Some(Instant::now() - Duration::from_secs(2));
            s.tick(cx);
            assert!(s.tabs[i].dirty.is_none());
            assert_eq!(s.tabs[i].checkpoint, 1);
        })
        .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), edited.as_bytes());
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[s.active].generation, 2);
            assert_eq!(f.doc.read(cx).committed_text(), source);
        })
        .unwrap();
    f.keys(cx, "ctrl-y");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[s.active].generation, 3);
            assert_eq!(f.doc.read(cx).committed_text(), edited);
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[s.active].generation, 4);
            f.doc.update(cx, |e, cx| {
                e.replace_range(source.len()..source.len(), "枝", cx)
            });
        })
        .unwrap();
    f.keys(cx, "ctrl-y");
    std::fs::write(&path, external).unwrap();
    let root = f
        .view
        .update(cx, |s, _, cx| {
            let i = s.active;
            assert_eq!(s.tabs[i].generation, 5);
            assert_eq!(f.doc.read(cx).committed_text(), branch);
            assert!(!s.save_tab(i, cx));
            assert!(s.tabs[i].issue.is_some());
            assert_eq!(s.tabs[i].checkpoint, 5);
            s.recovery_root()
        })
        .unwrap();
    // An obsolete checkpoint worker may still own an Arc to an earlier slot.
    cx.run_until_parked();
    f.view
        .update(cx, |s, _, _| drop(s.tabs[s.active].slot.take()))
        .unwrap();
    let (drafts, errors) = nxmd::recovery::discover(&root).unwrap();
    assert!(errors.is_empty());
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].draft.generation, 5);
    assert_eq!(drafts[0].draft.text, branch);
    assert_eq!(
        drafts[0].draft.baseline,
        nxmd::recovery::fingerprint(edited.as_bytes())
    );
    assert_eq!(std::fs::read(&path).unwrap(), external.as_bytes());
    println!(
        "P5 durable clean=0 autosaved=1 undo=2 redo=3 undo=4 branch=5 recovered=5 conflict-preserved"
    );
}

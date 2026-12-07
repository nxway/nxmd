use super::*;

#[gpui::test]
fn result_activation_keeps_input_and_respects_later_focus(cx: &mut TestAppContext) {
    for destination in ["query", "editor", "workspace"] {
        let f = Fixture::new(cx);
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("dense.md".into()), w, cx).unwrap();
            })
            .unwrap();
        f.check(cx, "strasse", 3);
        f.view
            .update(cx, |s, w, cx| {
                let t = s.vault_search.as_ref().unwrap().ticket.clone();
                s.activate_search(&t, 2, w, cx);
                assert!(s.search_open.is_some());
                assert!(s.vault_query_focused(w, cx));
                match destination {
                    "editor" => s.focus_active(w, cx),
                    "workspace" => w.focus(&s.focus, cx),
                    _ => {}
                }
            })
            .unwrap();
        cx.run_until_parked();
        for _ in 0..4 {
            f.draw(cx);
            cx.run_until_parked();
        }
        f.view
            .update(cx, |s, w, cx| {
                assert!(s.search_open.is_none());
                assert_eq!(s.history.available(false), destination == "query");
                let tab = &s.tabs[s.active];
                if destination != "query" {
                    assert_eq!(tab.path, Path::new("dense.md"));
                    assert_eq!(s.tabs.len(), 1);
                    let focused = if destination == "editor" {
                        tab.editor().unwrap().read(cx).focus_handle(cx)
                    } else {
                        s.focus.clone()
                    };
                    assert!(focused.is_focused(w));
                    assert!(s.vault_search.as_ref().unwrap().decorated.is_none());
                } else {
                    assert!(
                        s.vault_query_focused(w, cx),
                        "opening a result stole query focus"
                    );
                    assert_eq!(tab.path, Path::new("right/A.md"));
                    assert!(
                        tab.editor()
                            .unwrap()
                            .read(cx)
                            .has_source_caret_at(RIGHT.find("Straße").unwrap())
                    );
                    assert_eq!(
                        s.vault_search
                            .as_ref()
                            .unwrap()
                            .decorated
                            .as_ref()
                            .unwrap()
                            .2
                            .status(),
                        JumpStatus::Visible
                    );
                }
            })
            .unwrap();
    }
}

#[gpui::test]
fn query_editing_after_activation_preserves_dirty_note_history_and_checkpoint(
    cx: &mut TestAppContext,
) {
    let f = Fixture::new(cx);
    let note = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let ed = s.tabs[i].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.replace_range(0..0, "draft ", cx));
            ed
        })
        .unwrap();
    f.check(cx, "strasse", 3);
    let (generation, draft_path, draft_bytes) = f
        .view
        .update(cx, |s, _, cx| {
            s.checkpoint_now(0, cx).unwrap();
            let path = fs::read_dir(s.recovery_root())
                .unwrap()
                .map(|d| d.unwrap().path().join("draft.json"))
                .find(|p| p.is_file())
                .unwrap();
            (s.tabs[0].generation, path.clone(), fs::read(path).unwrap())
        })
        .unwrap();
    f.keys(cx, "enter down enter");
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.vault_query_focused(w, cx));
            assert!(
                note.read(cx)
                    .has_source_caret_at(6 + LEFT.rfind("Straße").unwrap())
            );
        })
        .unwrap();
    cx.simulate_input(f.view.into(), "q");
    let query_text = |cx: &mut TestAppContext| {
        f.view
            .update(cx, |s, _, cx| {
                s.vault_search
                    .as_ref()
                    .unwrap()
                    .field
                    .read(cx)
                    .committed_text()
                    .to_owned()
            })
            .unwrap()
    };
    assert_eq!(query_text(cx), "strasseq");
    f.keys(cx, "ctrl-z");
    assert_eq!(query_text(cx), "strasse");
    f.keys(cx, "ctrl-y");
    assert_eq!(query_text(cx), "strasseq");
    f.keys(cx, "backspace home delete");
    assert_eq!(query_text(cx), "trasse");
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("東京".into())));
    f.keys(cx, "ctrl-a ctrl-v");
    assert_eq!(query_text(cx), "東京");
    assert_eq!(fs::read(&draft_path).unwrap(), draft_bytes);
    assert_eq!(fs::read(f.root.join("left/A.md")).unwrap(), LEFT.as_bytes());
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[0].generation, generation);
            assert_eq!(s.tabs[0].checkpoint, generation);
            assert_eq!(note.read(cx).committed_text(), format!("draft {LEFT}"));
        })
        .unwrap();
    f.keys(cx, "escape");
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.vault_search.is_none() && note.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |_, _, cx| {
            assert_eq!(note.read(cx).committed_text(), LEFT)
        })
        .unwrap();
}

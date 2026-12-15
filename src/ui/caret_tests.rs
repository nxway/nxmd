use super::*;

fn reopen(f: &Fixture, cx: &mut TestAppContext) -> WindowHandle<Workspace> {
    let owner = f.view.update(cx, |s, _, _| s.portable.clone()).unwrap();
    let (session, publisher) = Publisher::load(&owner).unwrap();
    let v = owner.open_vault(session.vault.as_ref().unwrap()).unwrap();
    cx.open_window(size(px(780.), px(360.)), |w, cx| {
        Workspace::start(w, cx, session, Some(v), owner, publisher)
    })
}

fn remember(f: &Fixture, cx: &mut TestAppContext) {
    f.view
        .update(cx, |s, w, cx| {
            for (name, offset) in [("left/A.md", 7), ("right/A.md", 2)] {
                s.navigate(s.document(name.into()), w, cx).unwrap();
                let e = s.tabs[s.active].editor().unwrap().clone();
                assert!(e.update(cx, |e, cx| e.place_source_caret(offset, cx)));
            }
            assert!(s.request_close(w, cx));
            assert!(s.publisher.saved());
        })
        .unwrap();
}

#[gpui::test]
fn active_then_lazy_committed_only(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    remember(&f, cx);
    let view = reopen(&f, cx);
    view.update(cx, |s, w, cx| {
        assert_eq!(s.active, 1);
        assert!(s.tabs[1].editor().unwrap().read(cx).has_source_caret_at(2));
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0));
        assert!(!s.history.available(false) && !s.history.available(true));
        s.navigate(s.document("left/A.md".into()).focus_existing(), w, cx)
            .unwrap();
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(7));
        assert!(s.history.available(false));
        assert!(!s.history.available(true));
        assert!(
            s.tabs
                .iter()
                .all(|t| t.generation == 0 && t.slot.is_none() && t.dirty.is_none())
        );
        assert!(!s.capture_all_carets(cx));
        assert_eq!(
            fs::read(f.dir.path().join("vault/left/A.md")).unwrap(),
            "one\r\n**東京**\ne\u{301} 👩‍💻".as_bytes()
        );
        assert!(s.request_close(w, cx));
    })
    .unwrap();
}

#[gpui::test]
fn deliberate_input_owns_caret_and_reveal(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    remember(&f, cx);
    let view = reopen(&f, cx);
    let pending = view
        .update(cx, |s, w, cx| {
            let old = s.tabs[0].editor().unwrap().clone();
            old.update(cx, |e, cx| {
                e.set_cursor(2, cx);
                e.set_cursor(0, cx);
            });
            s.navigate(s.document("left/A.md".into()).focus_existing(), w, cx)
                .unwrap();
            assert!(old.read(cx).has_source_caret_at(0));
            assert!(s.navigation.is_none());
            s.close_index(1, w, cx);
            s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
            let pending = JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
            let next = s.tabs[s.active].editor().unwrap().clone();
            next.update(cx, |e, cx| {
                e.set_cursor(0, cx);
                e.set_cursor(2, cx);
            });
            pending
        })
        .unwrap();
    for _ in 0..3 {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx)
        })
        .unwrap();
    }
    assert_eq!(pending.status(), JumpStatus::Cancelled);
    view.update(cx, |s, w, cx| {
        s.close_index(1, w, cx);
        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
        let pending = JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
        s.install_vault(Vault::open(f.dir.path().join("vault")).unwrap(), w, cx);
        assert_eq!(pending.status(), JumpStatus::Cancelled);
        assert!(s.tabs.is_empty());
    })
    .unwrap();
}

#[gpui::test]
fn rejected_external_and_invalid_locations(cx: &mut TestAppContext) {
    for case in [
        "bytes",
        "file",
        "missing",
        "grapheme",
        "crlf",
        "utf8",
        "unavailable",
    ] {
        let f = Fixture::new(cx);
        remember(&f, cx);
        let path = f.dir.path().join("vault/left/A.md");
        let view = reopen(&f, cx);
        view.update(cx, |s, w, cx| {
            let text = fs::read_to_string(&path).unwrap();
            match case {
                "file" => {
                    fs::rename(&path, path.with_extension("prior")).unwrap();
                    fs::write(&path, &text).unwrap();
                }
                "bytes" => fs::write(&path, text.replace("one", "two")).unwrap(),
                "missing" => fs::remove_file(&path).unwrap(),
                "unavailable" => s.tabs[0].issue = Some("test conflict".into()),
                _ => {
                    let key = s.explorer.identity.as_deref().unwrap();
                    let mut record = s
                        .publisher
                        .caret(key, Path::new("left/A.md"))
                        .unwrap()
                        .clone();
                    record.offset = match case {
                        "crlf" => 4,
                        "utf8" => 8,
                        _ => text.find('\u{301}').unwrap(),
                    };
                    assert!(s.publisher.remember_caret(record, None));
                }
            }
            s.navigate(s.document("left/A.md".into()).focus_existing(), w, cx)
                .unwrap();
            assert!(
                s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0),
                "{case}"
            );
            assert!(s.navigation.is_none());
        })
        .unwrap();
    }
}

#[gpui::test]
fn jump_cancel_preedit_and_unavailable_never_publish(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
            let ed = s.tabs[0].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.set_cursor(1, cx));
            let target = s.live_document(0, cx).unwrap().at(4);
            let pending = s.navigate(target, w, cx).unwrap().jump.unwrap();
            assert!(!s.capture_all_carets(cx));
            ed.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "か", Some(1..1), w, cx)
            });
            assert!(!s.capture_all_carets(cx));
            ed.update(cx, |e, cx| e.unmark_text(w, cx));
            s.navigation.take();
            assert_eq!(pending.status(), JumpStatus::Cancelled);
            assert!(!s.capture_all_carets(cx));
            let key = s.explorer.identity.clone().unwrap();
            assert_eq!(
                s.publisher
                    .caret(&key, Path::new("right/A.md"))
                    .unwrap()
                    .offset,
                1
            );
            let target = s.live_document(0, cx).unwrap().at(4);
            s.navigate(target, w, cx).unwrap();
            s.navigation
                .take()
                .unwrap()
                .result
                .set(JumpStatus::Unavailable);
            assert!(!s.capture_all_carets(cx));
            ed.update(cx, |e, cx| {
                e.set_cursor(1, cx);
                e.set_cursor(4, cx);
            });
            assert!(s.capture_all_carets(cx));
            assert_eq!(
                s.publisher
                    .caret(&key, Path::new("right/A.md"))
                    .unwrap()
                    .offset,
                4
            );
            assert_eq!(s.tabs[0].generation, 0);
        })
        .unwrap();
}

#[gpui::test]
fn saved_before_upgrade_then_move_and_reopen(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let owner = test_profile(f.dir.path().join("legacy"));
    let root = f.dir.path().join("vault");
    let session = Session {
        vault: Some(root.clone()),
        tabs: vec!["right/A.md".into()],
        ..Default::default()
    };
    fs::write(owner.session_path(), serde_json::to_vec(&session).unwrap()).unwrap();
    let view = cx.open_window(size(px(780.), px(360.)), |w, cx| {
        Workspace::from_session(
            w,
            cx,
            session,
            Some(Vault::open(&root).unwrap()),
            owner.clone(),
        )
    });
    let e = view
        .update(cx, |s, _, cx| {
            let e = s.tabs[0].editor().unwrap().clone();
            e.update(cx, |e, cx| e.replace_range(0..0, "abc", cx));
            e
        })
        .unwrap();
    cx.run_until_parked();
    view.update(cx, |s, w, cx| {
        assert!(s.save_tab(0, cx));
        assert!(s.publisher.legacy());
        s.publisher.upgrade(&owner, &s.session, None).unwrap();
        e.update(cx, |e, cx| e.set_cursor(4, cx));
        let old = Path::new("right/A.md");
        let new = Path::new("renamed.md");
        s.vault.as_ref().unwrap().move_note(old, new).unwrap();
        s.retarget_moved_note(0, new.to_owned(), w, cx).unwrap();
        assert_eq!(s.tabs[0].editor().unwrap(), &e);
        let key = s.explorer.identity.as_deref().unwrap();
        assert!(s.publisher.caret(key, old).is_none());
        assert_eq!(s.publisher.caret(key, new).unwrap().offset, 4);
        s.close_index(0, w, cx);
        s.navigate(s.document(new.into()), w, cx).unwrap();
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(4));
        assert_eq!(fs::read(root.join(new)).unwrap(), b"abcsecond");
    })
    .unwrap();
}

#[gpui::test]
fn restored_source_geometry_keeps_exact_bytes_and_no_history(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let note = f.dir.path().join("vault/left/A.md");
    let text = "\u{feff}أهلا e\u{301} 👩‍💻\r\n\r\n".to_owned()
        + &"line\r\n\r\n".repeat(75)
        + "| head | col |\r\n| --- | --- |\r\n| one | **東京** |\r\n";
    fs::write(&note, &text).unwrap();
    let offset = text.find("東京").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            let ed = s.tabs[0].editor().unwrap().clone();
            assert!(ed.update(cx, |e, cx| e.place_source_caret(offset, cx)));
            assert!(s.request_close(w, cx));
        })
        .unwrap();
    let view = reopen(&f, cx);
    for _ in 0..8 {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx)
        })
        .unwrap();
    }
    view.update(cx, |s, _, cx| {
        let e = s.tabs[0].editor().unwrap().read(cx);
        assert!(e.has_source_caret_at(offset));
        assert!(s.navigation.is_none());
        assert!(
            s.document_scroll
                .bounds()
                .contains(&e.caret_screen_bounds().unwrap().center())
        );
        assert_eq!(e.committed_text(), text);
        assert_eq!(s.tabs[0].generation, 0);
        assert!(s.tabs[0].slot.is_none() && s.tabs[0].dirty.is_none());
        assert!(!s.history.available(false) && !s.history.available(true));
    })
    .unwrap();
    assert_eq!(fs::read(&note).unwrap(), text.as_bytes());
}

#[gpui::test]
fn repeated_activations_and_same_names_across_vaults(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let a = f.dir.path().join("vault");
    let b = f.dir.path().join("other");
    fs::create_dir_all(b.join("right")).unwrap();
    fs::write(b.join("right/A.md"), "second").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            for (root, expected, next) in
                [(&a, 0, 1), (&b, 0, 3), (&a, 1, 2), (&b, 3, 4), (&a, 2, 5)]
            {
                if s.vault.as_ref().unwrap().root != *root {
                    s.install_vault(Vault::open(root).unwrap(), w, cx);
                    s.persist();
                }
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                let e = s.tabs[0].editor().unwrap().clone();
                assert!(e.read(cx).has_source_caret_at(expected));
                e.update(cx, |e, cx| e.set_cursor(next, cx));
            }
            let start = Instant::now();
            let p = s.publisher.generation();
            for n in 0..14 {
                let e = s.tabs[0].editor().unwrap().clone();
                e.update(cx, |e, cx| e.set_cursor(1 + (n % 4) as usize, cx));
                s.tick_caret(start + Duration::from_millis(n * 100), cx);
            }
            assert_eq!(p, s.publisher.generation());
            s.tick_caret(start + Duration::from_millis(1700), cx);
            // The first burst ended at the previously saved offset 2.
            assert_eq!(p, s.publisher.generation());
            let e = s.tabs[0].editor().unwrap().clone();
            for n in 0..15 {
                e.update(cx, |e, cx| e.set_cursor(1 + (n % 4) as usize, cx));
                s.tick_caret(start + Duration::from_millis(2000 + n * 100), cx);
            }
            assert_eq!(p, s.publisher.generation());
            s.tick_caret(start + Duration::from_millis(3800), cx);
            assert_eq!(p + 1, s.publisher.generation());
            let again = Publisher::load(&s.portable).unwrap().1;
            for (root, at) in [(&a, 3), (&b, 4)] {
                let k = Vault::open(root).unwrap().explorer_identity().unwrap();
                assert_eq!(again.caret(&k, Path::new("right/A.md")).unwrap().offset, at);
            }
        })
        .unwrap();
}

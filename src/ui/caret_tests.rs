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

#[gpui::test]
fn move_refuses_identical_replacement_before_save_and_in_picker(cx: &mut TestAppContext) {
    for timing in [
        "before-dirty",
        "during",
        "external-edit",
        "stale-editor",
        "cancel",
        "vault",
    ] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        let src = root.join("right/A.md");
        let dest = root.join("Moved.md");
        let original = root.join("original.md");
        let editor = f
            .view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                let editor = s.tabs[0].editor().unwrap().clone();
                if timing == "before-dirty" {
                    editor.update(cx, |e, cx| e.replace_range(0..0, "dirty", cx));
                } else {
                    s.move_note(w, cx);
                    assert!(s.dialog_busy);
                }
                editor
            })
            .unwrap();
        cx.run_until_parked();
        match timing {
            "during" | "before-dirty" => {
                fs::rename(&src, &original).unwrap();
                fs::write(&src, "second").unwrap();
            }
            "external-edit" => fs::write(&src, "third").unwrap(),
            "stale-editor" => f
                .view
                .update(cx, |_, _, cx| {
                    editor.update(cx, |e, cx| e.replace_range(0..0, "dirty", cx));
                })
                .unwrap(),
            "vault" => f
                .view
                .update(cx, |s, w, cx| {
                    s.install_vault(Vault::open(&root).unwrap(), w, cx);
                })
                .unwrap(),
            _ => {}
        }
        if timing == "before-dirty" {
            f.view
                .update(cx, |s, w, cx| {
                    s.move_note(w, cx);
                    assert!(!s.dialog_busy);
                    assert!(!s.request_close(w, cx));
                    assert!(s.tabs[0].slot.is_some());
                })
                .unwrap();
        } else {
            cx.simulate_new_path_selection(|_| (timing != "cancel").then(|| dest.clone()));
            cx.run_until_parked();
        }
        f.view
            .update(cx, |s, _, cx| {
                assert!(!s.dialog_busy);
                assert!(!dest.exists(), "{timing}");
                assert_eq!(
                    fs::read_to_string(&src).unwrap(),
                    if timing == "external-edit" {
                        "third"
                    } else {
                        "second"
                    }
                );
                if timing == "before-dirty" || timing == "during" {
                    assert_eq!(fs::read(&original).unwrap(), b"second");
                    assert!(s.tabs[0].move_block == Some(MoveBlock::Source));
                }
                if timing != "vault" {
                    assert_eq!(s.tabs[0].path, Path::new("right/A.md"));
                    assert_eq!(s.tabs[0].editor(), Some(&editor));
                    assert_eq!(
                        editor.read(cx).committed_text(),
                        if matches!(timing, "before-dirty" | "stale-editor") {
                            "dirtysecond"
                        } else {
                            "second"
                        }
                    );
                }
                assert!(!s.session.tabs.contains(&PathBuf::from("Moved.md")));
            })
            .unwrap();
        if timing == "during" {
            f.view
                .update(cx, |s, w, cx| {
                    assert_eq!(
                        s.status,
                        "Source file was replaced while choosing the destination"
                    );
                    s.move_note(w, cx);
                    assert!(!s.dialog_busy, "identical replacement still present");
                    fs::rename(&src, root.join("winner.md")).unwrap();
                    fs::rename(&original, &src).unwrap();
                    fs::write(&src, "changed").unwrap();
                    s.move_note(w, cx);
                    assert!(!s.dialog_busy, "right file, wrong bytes");
                    fs::write(&src, "second").unwrap();
                    s.move_note(w, cx);
                    assert!(s.dialog_busy, "{}", s.status);
                })
                .unwrap();
            cx.simulate_new_path_selection(|_| Some(dest.clone()));
            cx.run_until_parked();
            f.view
                .update(cx, |s, _, _| {
                    assert_eq!(s.tabs[0].editor(), Some(&editor));
                    assert_eq!(s.tabs[0].path, Path::new("Moved.md"));
                    assert!(s.tabs[0].move_block.is_none());
                    assert_eq!(fs::read(root.join("winner.md")).unwrap(), b"second");
                    assert_eq!(fs::read(&dest).unwrap(), b"second");
                    assert!(!src.exists());
                })
                .unwrap();
        }
    }
}

#[gpui::test]
fn move_unverified_preserves_editor_draft_and_vetoes_writes(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let path = Path::new("right/A.md");
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document(path.into()), w, cx).unwrap();
            let editor = s.tabs[0].editor().unwrap().clone();
            editor.update(cx, |e, cx| e.set_cursor(2, cx));
            fs::rename(root.join(path), root.join("Moved.mdQ")).unwrap();
            s.protect_unverified_move(0, cx);
            assert!(s.tabs[0].slot.is_some());
            assert_eq!(s.tabs[0].checkpoint, s.tabs[0].generation);
            assert_eq!(s.tabs[0].path, path);
            assert!(editor.read(cx).has_source_caret_at(2));
            assert!(!s.save_tab(0, cx));
            assert!(!root.join(path).exists());
            fs::write(root.join(path), "second").unwrap();
            s.move_note(w, cx);
            assert!(!s.dialog_busy);
            assert!(s.tabs[0].move_block == Some(MoveBlock::Unverified));
            editor.update(cx, |e, cx| e.replace_range(0..0, "new ", cx));
        })
        .unwrap();
    cx.run_until_parked();
    f.view
        .update(cx, |s, w, cx| {
            assert!(!s.request_close(w, cx));
            s.reload_disk(w, cx);
            assert_eq!(
                s.tabs[0].editor().unwrap().read(cx).committed_text(),
                "new second"
            );
            assert_eq!(s.session.tabs, vec![path.to_owned()]);
            assert!(!s.history.available(false));
            assert!(
                nxmd::recovery::discover(&s.recovery_root())
                    .unwrap()
                    .0
                    .is_empty()
            );
            s.keep_close(w, cx);
            assert!(s.tabs.is_empty());
            assert_eq!(fs::read(root.join(path)).unwrap(), b"second");
            assert_eq!(fs::read(root.join("Moved.mdQ")).unwrap(), b"second");
            assert!(!root.join("Moved.md").exists());
        })
        .unwrap();
}

#[gpui::test]
fn move_picker_rebinds_only_verified_tab_location_and_history(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let src = Path::new("Beta.md");
    let path = Path::new("right/筆記📚.md");
    let text = "Qe\u{301}α東京Xyz\r\n\r\n**שלום**\r\n\r\n| one | two |\r\n| --- | --- |\r\n| foo | bar |\r\n";
    fs::write(root.join(src), text).unwrap();
    let (editor, selection, original) = f
        .view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            s.navigate(s.document(src.into()), w, cx).unwrap();
            let editor = s.tabs[1].editor().unwrap().clone();
            editor.update(cx, |e, cx| e.set_cursor(12, cx));
            assert!(s.capture_caret(1, None, cx));
            s.persist();
            let key = s.explorer.identity.as_deref().unwrap();
            let old = s.publisher.caret(key, src).unwrap().clone();
            s.move_note(w, cx);
            let selection = editor.read(cx).selection_generation();
            (editor, selection, old)
        })
        .unwrap();
    cx.simulate_new_path_selection(|_| Some(root.join(path)));
    cx.run_until_parked();
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.session.tabs[1], path, "{}", s.status);
            assert_eq!(s.active, 1);
            assert_eq!(s.tabs[1].editor(), Some(&editor));
            assert!(editor.read(cx).has_source_caret_at(12));
            assert_eq!(editor.read(cx).selection_generation(), selection);
            let key = s.explorer.identity.as_deref().unwrap();
            assert!(s.publisher.caret(key, src).is_none());
            let new = s.publisher.caret(key, path).unwrap();
            assert_eq!(new.file, original.file);
            assert_eq!(new.sha256, original.sha256);
            assert_eq!(new.offset, 12);
            assert_eq!(fs::read(root.join(path)).unwrap(), text.as_bytes());
            assert!(!root.join(src).exists());
            assert!(s.tabs[1].dirty.is_none() && s.tabs[1].slot.is_none());
        })
        .unwrap();
    f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));
    f.visible(cx, |s, w, cx| s.travel_history(true, w, cx));
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs.len(), 2);
            assert_eq!(s.tabs[s.active].editor(), Some(&editor));
            assert!(editor.read(cx).has_source_caret_at(12));
        })
        .unwrap();
}

fn paint_view(view: WindowHandle<Workspace>, cx: &mut TestAppContext) {
    for _ in 0..8 {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx)
        })
        .unwrap();
    }
}

fn save_view(
    f: &Fixture,
    text: &str,
    offset: usize,
    y: f32,
    cx: &mut TestAppContext,
) -> (ViewAnchor, Pixels) {
    fs::write(f.dir.path().join("vault/Rows.md"), text).unwrap();
    f.visible(cx, |s, w, cx| {
        s.navigate(s.document("Rows.md".into()), w, cx).unwrap();
        s.navigate(s.live_document(s.active, cx).unwrap().at(offset), w, cx)
            .unwrap();
    });
    f.view
        .update(cx, |s, _, cx| {
            let e = s.tabs[s.active].editor().unwrap().read(cx);
            let top = e.caret_screen_bounds().unwrap().top();
            let scroll = &s.document_scroll;
            scroll.set_offset(point(
                px(0.),
                scroll.offset().y + scroll.bounds().top() + px(y) - top,
            ));
            s.tabs[s.active].caret.scrolled(Instant::now());
        })
        .unwrap();
    paint_view(f.view, cx);
    f.view
        .update(cx, |s, w, cx| {
            let e = s.tabs[s.active].editor().unwrap().read(cx);
            let top = e.caret_screen_bounds().unwrap().top();
            let saved = e.view_anchor().expect("eligible top row");
            assert!(saved.anchor > 0 && saved.anchor < offset);
            assert!(s.request_close(w, cx));
            let c = s
                .publisher
                .caret(
                    s.explorer.identity.as_deref().unwrap(),
                    Path::new("Rows.md"),
                )
                .unwrap();
            assert_eq!(c.view.unwrap().anchor, saved.anchor);
            (saved, top)
        })
        .unwrap()
}

#[gpui::test]
fn viewport_independent_placement_partial_rows_and_fallback(cx: &mut TestAppContext) {
    for text in [
        "\u{feff}# Intro\r\n".to_string() + &"one e\u{301} 東京 👩‍💻\r\n".repeat(155),
        "text 한글 über hello ".repeat(600),
        "مرحبا English כאן\r\n".repeat(140),
    ] {
        let offset = text.match_indices(' ').nth(140).unwrap().0;
        let mut prior = None;
        for y in [45.25, 141.75] {
            let f = Fixture::new(cx);
            let (saved, top) = save_view(&f, &text, offset, y, cx);
            assert_ne!(prior, Some(saved.anchor));
            prior = Some(saved.anchor);
            let view = reopen(&f, cx);
            paint_view(view, cx);
            view.update(cx, |s, w, cx| {
                let editor = s.tabs[0].editor().unwrap().clone();
                let e = editor.read(cx);
                assert!(e.has_source_caret_at(offset));
                assert!(
                    e.view_matches(saved, w),
                    "{saved:?} observed {:?}, top {top:?} -> {:?}",
                    e.view_anchor(),
                    e.caret_screen_bounds()
                );
                assert!((e.caret_screen_bounds().unwrap().top() - top).abs() <= px(1.));
                assert!(s.navigation.is_none());
                assert!(!s.history.available(false) && !s.history.available(true));
                assert_eq!(s.tabs[0].generation, 0);
                assert!(s.tabs[0].slot.is_none() && s.tabs[0].dirty.is_none());
                let before = s.document_scroll.offset();
                for bad in [
                    ViewAnchor {
                        geometry: saved.geometry ^ 1,
                        ..saved
                    },
                    ViewAnchor {
                        anchor: offset + 1,
                        ..saved
                    },
                    ViewAnchor {
                        clip: -15000,
                        ..saved
                    },
                    ViewAnchor {
                        clip: 10000,
                        ..saved
                    },
                ] {
                    assert!(!editor.update(cx, |e, cx| e.refine_view(bad, w, cx)));
                    assert_eq!(before, s.document_scroll.offset());
                }
                s.document_scroll.set_offset(point(px(0.), px(0.)));
                s.tabs[0].caret.scrolled(Instant::now());
            })
            .unwrap();
            paint_view(view, cx);
            view.update(cx, |s, _, cx| {
                assert!(s.capture_all_carets(cx));
                let c = s
                    .publisher
                    .caret(
                        s.explorer.identity.as_deref().unwrap(),
                        Path::new("Rows.md"),
                    )
                    .unwrap();
                assert_eq!(c.offset, offset);
                assert!(c.view.is_none());
            })
            .unwrap();
            assert_eq!(
                fs::read(f.dir.path().join("vault/Rows.md")).unwrap(),
                text.as_bytes()
            );
        }
    }
}

#[gpui::test]
fn viewport_pending_ownership(cx: &mut TestAppContext) {
    let text = "line e\u{301} 日本語\r\n".repeat(145);
    let offset = text.match_indices("e\u{301}").nth(70).unwrap().0;
    for action in [
        "wheel",
        "selection",
        "replace",
        "edit",
        "ime",
        "tabs",
        "vault",
        "find",
        "grapheme",
        "crlf",
        "scale",
    ] {
        let f = Fixture::new(cx);
        let (saved, _) = save_view(&f, &text, offset, 112.5, cx);
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                assert!(s.request_close(w, cx));
            })
            .unwrap();
        let view = reopen(&f, cx);
        let receipt = cx
            .update_window(view.into(), |_, w, cx| {
                let root = w.root::<Workspace>().flatten().unwrap();
                let receipt = root.update(cx, |s, cx| {
                    assert_eq!(s.active, 1);
                    assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0));
                    s.navigate(s.document("Rows.md".into()), w, cx).unwrap();
                    let p = s.navigation.as_mut().unwrap();
                    assert_eq!(p.viewport, Some(saved));
                    let r = JumpReceipt(p.result.clone());
                    let e = s.tabs[0].editor().unwrap().clone();
                    match action {
                        "selection" => e.update(cx, |e, cx| {
                            e.set_cursor(0, cx);
                            e.set_cursor(offset, cx)
                        }),
                        "replace" => {
                            let path = f.dir.path().join("vault/Rows.md");
                            fs::rename(&path, path.with_extension("before")).unwrap();
                            fs::write(&path, &text).unwrap();
                        }
                        "edit" => e.update(cx, |e, cx| e.replace_range(0..0, "user", cx)),
                        "ime" => e.update(cx, |e, cx| {
                            e.replace_and_mark_text_in_range(None, "未", None, w, cx)
                        }),
                        "tabs" => {
                            for path in ["right/A.md", "Rows.md"] {
                                s.navigate(s.document(path.into()), w, cx).unwrap();
                            }
                        }
                        "vault" => {
                            s.install_vault(Vault::open(f.dir.path().join("vault")).unwrap(), w, cx)
                        }
                        "find" => s.open_find(&OpenFind, w, cx),
                        "grapheme" => {
                            p.viewport.as_mut().unwrap().anchor = text.find("e\u{301}").unwrap() + 1
                        }
                        "crlf" => p.viewport.as_mut().unwrap().anchor = text.find('\n').unwrap(),
                        "scale" => p.viewport.as_mut().unwrap().geometry ^= 1,
                        "wheel" => (),
                        _ => unreachable!(),
                    }
                    r
                });
                if action == "wheel" {
                    assert_eq!(receipt.status(), JumpStatus::AwaitingLayout);
                    w.dispatch_event(
                        gpui::PlatformInput::Scroll(ScrollEvent {
                            position: point(px(435.), px(161.)),
                            delta: ScrollDelta::Pixels(point(px(0.), px(-60.))),
                            ..Default::default()
                        }),
                        cx,
                    );
                }
                receipt
            })
            .unwrap();
        paint_view(view, cx);
        view.update(cx, |s, w, cx| {
            assert!(s.navigation.is_none(), "{action}");
            if ["replace", "grapheme", "crlf", "scale"].contains(&action) {
                assert_eq!(receipt.status(), JumpStatus::Visible);
            } else {
                assert_eq!(receipt.status(), JumpStatus::Cancelled, "{action}");
            }
            if let Some(t) = s.tabs.first() {
                let e = t.editor().unwrap().read(cx);
                assert!(!e.view_matches(saved, w), "{action}");
                if action == "wheel" {
                    assert!(s.document_scroll.offset().y < px(0.));
                }
                if action == "edit" {
                    assert!(e.committed_text().starts_with("user"));
                }
            }
        })
        .unwrap();
    }
}

#[gpui::test]
fn restored_visible_caret_survives_move_and_shrink_before_the_next_frame(cx: &mut TestAppContext) {
    // The Windows driver places the restored client and takes 49 px off
    // its height in one MoveWindow. Both messages can precede a paint.
    let f = Fixture::new(cx);
    let text = (0..100)
        .map(|n| format!("Q{n} Ridge survey waypoint"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let offset = text.find("Q60").unwrap();
    let (anchor, _) = save_view(&f, &text, offset, 223., cx);
    let view = reopen(&f, cx);
    paint_view(view, cx);
    let before = view
        .update(cx, |s, w, cx| {
            let editor = s.tabs[s.active].editor().unwrap().clone();
            let e = editor.read(cx);
            assert!(e.view_matches(anchor, w));
            assert!(e.focus_handle(cx).is_focused(w));
            let bounds = s.document_scroll.bounds();
            let caret = e.caret_screen_bounds().unwrap();
            assert!(caret.top() >= bounds.top() && caret.bottom() <= bounds.bottom() + px(0.5));
            assert!(caret.top() > bounds.bottom() - px(49.));
            let before = e.selection_generation();
            assert!(!s.history.available(false) && !s.history.available(true));
            w.bounds_changed(cx);
            w.resize(size(px(754.), px(311.)));
            w.bounds_changed(cx);
            before
        })
        .unwrap();
    paint_view(view, cx);
    view.update(cx, |s, _, cx| {
        let e = s.tabs[s.active].editor().unwrap().read(cx);
        let bounds = s.document_scroll.bounds();
        let caret = e.caret_screen_bounds().unwrap();
        assert!(
            caret.top() >= bounds.top() && caret.bottom() <= bounds.bottom() + px(0.5),
            "restored caret {caret:?} clipped by resized document {bounds:?}"
        );
        assert_eq!(before, e.selection_generation());
        assert!(!s.history.available(false) && !s.history.available(true));
        assert!(e.has_source_caret_at(offset));
        assert_eq!(e.committed_text(), text);
        assert!(s.tabs[s.active].dirty.is_none());
    })
    .unwrap();
}

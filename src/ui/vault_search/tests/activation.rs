use super::*;

#[gpui::test]
fn ia_newer_result_activation_while_first_disk_read_pending(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.check(cx, "strasse", 3);
    f.view
        .update(cx, |s, w, cx| {
            let p = s.vault_search.as_ref().unwrap();
            let token = p.ticket.clone();
            assert_eq!(&*p.hits[0].path, Path::new("left/A.md"));
            assert_eq!(&*p.hits[2].path, Path::new("right/A.md"));
            s.activate_search(&token, 0, w, cx);
            assert!(s.search_open.is_some());
            // Both normal row click handlers call this method. Queue gesture B while A's read is pending.
            s.activate_search(&token, 2, w, cx);
        })
        .unwrap();
    cx.run_until_parked();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(
                s.tabs[s.active].path,
                Path::new("right/A.md"),
                "The second result was the last explicit activation"
            );
        })
        .unwrap();
}

/// Run a burst without advancing the executor. Only the in-flight and latest
/// intents may survive. In particular, reactivating a row is a new intent.
#[gpui::test]
fn vault_search_replaces_intermediate_intents_and_retires_reads(cx: &mut TestAppContext) {
    for rows in [[2, 0, 1], [1, 2, 0], [2, 2, 2]] {
        let f = Fixture::new(cx);
        f.check(cx, "strasse", 3);
        let (tokens, path, start) = f
            .view
            .update(cx, |s, w, cx| {
                let p = s.vault_search.as_ref().unwrap();
                let ticket = p.ticket.clone();
                let final_hit = &p.hits[rows[2]];
                let expected = ((*final_hit.path).clone(), final_hit.range.start);
                let tokens = rows.map(|row| {
                    s.activate_search(&ticket, row, w, cx);
                    Rc::downgrade(
                        s.vault_search
                            .as_ref()
                            .unwrap()
                            .activation
                            .as_ref()
                            .unwrap(),
                    )
                });
                assert!(s.search_open.is_some());
                assert!(tokens[0].upgrade().is_some() && tokens[2].upgrade().is_some());
                assert!(tokens[1].upgrade().is_none());
                assert!(!tokens[0].ptr_eq(&tokens[2]));
                assert!(s.tabs.is_empty());
                (tokens, expected.0, expected.1)
            })
            .unwrap();
        cx.run_until_parked();
        f.draw(cx);
        f.view
            .update(cx, |s, w, cx| {
                let tab = &s.tabs[s.active];
                assert_eq!(s.tabs.len(), 1);
                assert_eq!(tab.path, path);
                assert_eq!(tab.generation, 0);
                let ed = tab.editor().unwrap().read(cx);
                assert!(ed.has_source_caret_at(start));
                assert!(s.vault_query_focused(w, cx));
                // Pair the test clipboard reader with a test writer on every OS.
                // The packaged Windows control separately checks CF_UNICODETEXT.
                tab.editor().unwrap().update(cx, |ed, _| {
                    ed.set_clipboard_writer(Rc::new(|text, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                    }));
                });
                let session = Session::load(&s.portable.session_path()).unwrap();
                assert_eq!(session.tabs, [path.clone()]);
                assert_eq!(session.active, 0);
                assert!(s.search_open.is_none());
                assert!(tokens.iter().all(|t| t.upgrade().is_none()));
            })
            .unwrap();
        f.keys(cx, "escape shift-right ctrl-c");
        cx.update(|cx| assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), "S"));
        assert_eq!(fs::read(f.root.join("left/A.md")).unwrap(), LEFT.as_bytes());
        assert_eq!(
            fs::read(f.root.join("right/A.md")).unwrap(),
            RIGHT.as_bytes()
        );
    }
}

#[gpui::test]
fn vault_search_keyboard_selection_requires_activation(cx: &mut TestAppContext) {
    for activate in [false, true] {
        let f = Fixture::new(cx);
        f.check(cx, "strasse", 3);
        f.draw(cx);
        for key in ["enter", "down", "down"] {
            cx.dispatch_keystroke(f.view.into(), Keystroke::parse(key).unwrap());
        }
        f.view
            .update(cx, |s, _, _| {
                assert!(s.search_open.is_some());
                let p = s.vault_search.as_ref().unwrap();
                assert_eq!(p.selected, 2);
                assert!(p.activation.is_none());
            })
            .unwrap();
        if activate {
            cx.dispatch_keystroke(f.view.into(), Keystroke::parse("enter").unwrap());
        }
        cx.run_until_parked();
        f.view
            .update(cx, |s, _, cx| {
                if activate {
                    assert_eq!(s.tabs.len(), 1);
                    assert_eq!(s.tabs[0].path, Path::new("right/A.md"));
                    assert!(
                        s.tabs[0]
                            .editor()
                            .unwrap()
                            .read(cx)
                            .has_source_caret_at(RIGHT.find("Straße").unwrap())
                    );
                } else {
                    assert!(s.tabs.is_empty());
                }
                assert!(s.search_open.is_none());
            })
            .unwrap();
    }
}

#[gpui::test]
fn vault_search_live_and_disk_replacements_share_navigation_ownership(cx: &mut TestAppContext) {
    for live_last in [true, false] {
        let f = Fixture::new(cx);
        let ed = f
            .view
            .update(cx, |s, w, cx| {
                let i = s
                    .navigate(s.document("left/A.md".into()), w, cx)
                    .unwrap()
                    .tab;
                s.tabs[i].editor().unwrap().clone()
            })
            .unwrap();
        f.view
            .update(cx, |_, _, cx| {
                ed.update(cx, |e, cx| e.replace_range(0..0, "draft ", cx))
            })
            .unwrap();
        f.check(cx, "strasse", 3);
        let (draft, before) = f
            .view
            .update(cx, |s, _, cx| {
                assert!(s.checkpoint_now(0, cx).is_ok());
                let path = fs::read_dir(s.recovery_root())
                    .unwrap()
                    .map(|d| d.unwrap().path().join("draft.json"))
                    .find(|p| p.is_file())
                    .unwrap();
                let bytes = fs::read(&path).unwrap();
                (path, bytes)
            })
            .unwrap();
        let receipt = f
            .view
            .update(cx, |s, w, cx| {
                let p = s.vault_search.as_ref().unwrap();
                assert!(!p.hits[0].disk && p.hits[2].disk);
                let t = p.ticket.clone();
                if live_last {
                    s.activate_search(&t, 2, w, cx);
                }
                s.activate_search(&t, 0, w, cx);
                let receipt = s
                    .vault_search
                    .as_ref()
                    .unwrap()
                    .decorated
                    .as_ref()
                    .unwrap()
                    .2
                    .clone();
                if !live_last {
                    s.activate_search(&t, 2, w, cx);
                }
                assert!(s.search_open.is_some());
                receipt
            })
            .unwrap();
        cx.run_until_parked();
        for _ in 0..6 {
            f.draw(cx);
            cx.run_until_parked();
        }
        f.view
            .update(cx, |s, _, cx| {
                let p = s.vault_search.as_ref().unwrap();
                let tab = &s.tabs[s.active];
                assert_eq!(
                    tab.path,
                    Path::new(if live_last { "left/A.md" } else { "right/A.md" })
                );
                assert!(
                    tab.editor()
                        .unwrap()
                        .read(cx)
                        .has_source_caret_at(if live_last {
                            6
                        } else {
                            RIGHT.find("Straße").unwrap()
                        })
                );
                assert_eq!(
                    receipt.status(),
                    if live_last {
                        JumpStatus::Visible
                    } else {
                        JumpStatus::Cancelled
                    }
                );
                assert_eq!(
                    p.decorated.as_ref().unwrap().2.status(),
                    JumpStatus::Visible
                );
                assert!(p.message.is_none() && p.activation.is_none() && s.search_open.is_none());
                let sess = Session::load(&s.portable.session_path()).unwrap();
                assert_eq!(sess.tabs[sess.active], tab.path);
                assert_eq!(s.tabs[0].generation, 1);
                assert_eq!(s.tabs[0].editor(), Some(&ed));
            })
            .unwrap();
        assert_eq!(fs::read(draft).unwrap(), before);
        assert_eq!(fs::read(f.root.join("left/A.md")).unwrap(), LEFT.as_bytes());
        if live_last {
            f.keys(cx, "escape ctrl-z");
            assert_eq!(
                f.view
                    .update(cx, |_, _, cx| ed.read(cx).committed_text().to_owned())
                    .unwrap(),
                LEFT
            );
        }
    }
}

#[gpui::test]
fn vault_search_stale_latest_target_never_falls_back(cx: &mut TestAppContext) {
    for remove in [false, true] {
        let f = Fixture::new(cx);
        f.check(cx, "strasse", 3);
        f.view
            .update(cx, |s, w, cx| {
                let t = s.vault_search.as_ref().unwrap().ticket.clone();
                s.activate_search(&t, 0, w, cx);
                s.activate_search(&t, 2, w, cx);
                let path = f.root.join("right/A.md");
                if remove {
                    fs::remove_file(path).unwrap();
                } else {
                    fs::write(path, "different bytes").unwrap();
                }
            })
            .unwrap();
        cx.run_until_parked();
        f.view
            .update(cx, |s, w, cx| {
                let p = s.vault_search.as_ref().unwrap();
                assert!(s.tabs.is_empty() && s.navigation.is_none());
                assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
                assert_eq!(
                    p.message.as_deref(),
                    Some("Result unavailable · refresh search")
                );
                assert!(p.decorated.is_none() && p.activation.is_none() && s.search_open.is_none());
                assert!(
                    Session::load(&s.portable.session_path())
                        .unwrap()
                        .tabs
                        .is_empty()
                );
            })
            .unwrap();
    }
}

#[gpui::test]
fn vault_search_replacement_cannot_outlive_its_context(cx: &mut TestAppContext) {
    for cancel in [
        "query",
        "refresh",
        "cancel",
        "dismiss/reopen",
        "vault",
        "tab round trip",
    ] {
        let f = Fixture::new(cx);
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("dense.md".into()), w, cx).unwrap();
            })
            .unwrap();
        f.check(cx, "strasse", 3);
        let other = f.temp.path().join("another");
        fs::create_dir(&other).unwrap();
        let latest = f
            .view
            .update(cx, |s, w, cx| {
                let p = s.vault_search.as_ref().unwrap();
                let ticket = p.ticket.clone();
                let field = p.field.clone();
                s.activate_search(&ticket, 0, w, cx);
                s.activate_search(&ticket, 1, w, cx);
                let latest = Rc::downgrade(
                    s.vault_search
                        .as_ref()
                        .unwrap()
                        .activation
                        .as_ref()
                        .unwrap(),
                );
                assert!(s.search_open.is_some());
                match cancel {
                    "query" => {
                        field.update(cx, |e, cx| e.set_text("東京", cx));
                        s.sync_vault_search(false, cx);
                    }
                    "refresh" => s.sync_vault_search(true, cx),
                    "cancel" => s.stop_search(cx),
                    "dismiss/reopen" => {
                        s.dismiss_vault_search(cx);
                        s.open_vault_search(&OpenVaultSearch, w, cx);
                    }
                    "vault" => s.install_vault(Vault::open(&other).unwrap(), w, cx),
                    "tab round trip" => {
                        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                        s.navigate(s.document("dense.md".into()), w, cx).unwrap();
                    }
                    _ => unreachable!(),
                }
                latest
            })
            .unwrap();
        cx.run_until_parked();
        f.settle(cx);
        f.view
            .update(cx, |s, _, _| {
                assert!(
                    latest.upgrade().is_none() && s.search_open.is_none(),
                    "{cancel}"
                );
                assert!(s.navigation.is_none());
                assert!(s.tabs.iter().all(|t| t.path != Path::new("left/A.md")));
                if cancel == "vault" {
                    assert!(s.tabs.is_empty());
                } else {
                    assert_eq!(s.tabs[s.active].path, Path::new("dense.md"));
                }
            })
            .unwrap();
    }
}

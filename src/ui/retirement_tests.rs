//! Exercise the real close action and asynchronous Trash prompt on disposable v5 workspaces.
use super::*;

const NOTE: &str = "left/A.md";
const EMBED: &str = "Preview\r\n\r\n![image](pic.png)\r\n";

fn answer(cx: &mut TestAppContext, choice: &str) {
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer(choice);
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
}

fn assert_recovered(root: &Path, bytes: &[u8]) {
    assert!(!root.join(NOTE).exists());
    let mut entries = fs::read_dir(root.join(".nxmd-trash")).unwrap();
    let slot = entries.next().unwrap().unwrap().path();
    assert!(entries.next().is_none());
    assert_eq!(fs::read(slot.join("A.md")).unwrap(), bytes);
}

// Drawing must request the image itself. Reading known_paths cannot create a request.
fn decoded(f: &Fixture, cx: &mut TestAppContext) {
    let path = dunce::canonicalize(f.dir.path().join("vault/pic.png")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        cx.update_window(f.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        let done = f
            .view
            .update(cx, |s, _, cx| {
                s.poll_images(cx);
                s.images.borrow().known_paths().contains(&path)
            })
            .unwrap();
        if done {
            return;
        }
        assert!(Instant::now() < deadline, "successor image did not decode");
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn successor(cx: &mut TestAppContext, survivor: &str, trash: bool) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let bytes = fs::read(root.join(NOTE)).unwrap();
    let png = fs::read(root.join("pic.png")).unwrap();
    fs::write(root.join("inline.md"), EMBED).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            // Restore the inactive tab without activating it or starting a decode.
            s.navigate(s.document(survivor.into()).restore(), w, cx)
                .unwrap();
            s.navigate(s.document(NOTE.into()), w, cx).unwrap();
            assert_eq!(s.active, 1);
            assert!(s.image_task.is_none() && s.images.borrow().known_paths().is_empty());
            if trash {
                s.trash_note(w, cx);
            } else {
                s.close_tab(&CloseTab, w, cx);
            }
        })
        .unwrap();
    if trash {
        answer(cx, "Move to trash");
        assert_recovered(&root, &bytes);
    } else {
        assert_eq!(fs::read(root.join(NOTE)).unwrap(), bytes);
    }
    let path = Path::new(survivor);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!((s.active, s.tabs.len()), (0, 1));
            assert_eq!(s.tabs[0].path, path);
            if let Some(editor) = s.tabs[0].editor() {
                assert!(editor.read(cx).focus_handle(cx).is_focused(w));
                assert_eq!(editor.read(cx).committed_text(), EMBED);
            } else {
                assert!(s.focus.is_focused(w));
            }
            let saved = Session::load(&s.portable.session_path()).unwrap();
            assert_eq!(saved.active, 0);
            assert_eq!(saved.tabs, [path]);
        })
        .unwrap();
    decoded(&f, cx);
    let owner = f
        .view
        .update(cx, |s, w, cx| {
            assert!(s.request_close(w, cx));
            w.remove_window();
            s.portable.clone()
        })
        .unwrap();
    cx.run_until_parked();
    let (session, publisher) = Publisher::load(&owner).unwrap();
    assert!(publisher.remembers_views());
    let vault = owner.open_vault(session.vault.as_ref().unwrap()).unwrap();
    let reopened = cx.open_window(size(px(780.), px(360.)), |w, cx| {
        Workspace::start(w, cx, session, Some(vault), owner, publisher)
    });
    reopened
        .update(cx, |s, _, _| {
            assert_eq!(s.tabs.len(), 1);
            assert_eq!(s.tabs[s.active].path, path);
        })
        .unwrap();
    assert_eq!(fs::read(root.join("pic.png")).unwrap(), png);
    assert_eq!(fs::read(root.join("inline.md")).unwrap(), EMBED.as_bytes());
}

#[gpui::test]
fn close_to_cold_viewer(cx: &mut TestAppContext) {
    successor(cx, "pic.png", false);
}
#[gpui::test]
fn trash_to_cold_viewer(cx: &mut TestAppContext) {
    successor(cx, "pic.png", true);
}
#[gpui::test]
fn close_to_cold_embed(cx: &mut TestAppContext) {
    successor(cx, "inline.md", false);
}
#[gpui::test]
fn trash_to_cold_embed(cx: &mut TestAppContext) {
    successor(cx, "inline.md", true);
}

#[gpui::test]
fn failed_cancelled_and_conflicted_trash_preserve_the_editor(cx: &mut TestAppContext) {
    for action in ["cancel", "failed", "before", "during"] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        let note = root.join(NOTE);
        let bytes = fs::read(&note).unwrap();
        let blocked = root.join(".nxmd-trash");
        let editor = f
            .view
            .update(cx, |s, w, cx| {
                s.navigate(s.document(NOTE.into()), w, cx).unwrap();
                let e = s.tabs[0].editor().unwrap().clone();
                if action == "before" {
                    e.update(cx, |e, cx| e.replace_range(0..0, "dirty ", cx));
                }
                e
            })
            .unwrap();
        if action == "failed" {
            fs::write(&blocked, b"obstruction").unwrap();
        }
        if action == "before" {
            fs::write(&note, b"external").unwrap();
        }
        f.view.update(cx, |s, w, cx| s.trash_note(w, cx)).unwrap();
        if action == "during" {
            fs::write(&note, b"external").unwrap();
        }
        if action == "before" {
            assert!(!cx.has_pending_prompt());
        } else {
            answer(
                cx,
                if action == "cancel" {
                    "Cancel"
                } else {
                    "Move to trash"
                },
            );
        }
        f.view
            .update(cx, |s, _, cx| {
                assert!(!s.dialog_busy);
                assert_eq!(s.tabs[s.active].editor(), Some(&editor));
                assert_eq!(
                    Session::load(&s.portable.session_path()).unwrap().tabs,
                    [Path::new(NOTE)]
                );
                if matches!(action, "during" | "before") {
                    assert_eq!(fs::read(&note).unwrap(), b"external");
                    assert!(s.tabs[0].issue.is_some());
                } else {
                    assert_eq!(fs::read(&note).unwrap(), bytes);
                }
                if action == "before" {
                    assert!(s.tabs[0].dirty.is_some() && s.tabs[0].slot.is_some());
                    assert_eq!(s.tabs[0].generation, s.tabs[0].checkpoint);
                    let draft = fs::read_dir(s.recovery_root())
                        .unwrap()
                        .flatten()
                        .map(|e| e.path())
                        .find(|p| p.join("draft.json").is_file())
                        .unwrap();
                    let saved: serde_json::Value =
                        serde_json::from_slice(&fs::read(draft.join("draft.json")).unwrap())
                            .unwrap();
                    assert_eq!(
                        saved["draft"]["text"],
                        format!("dirty {}", String::from_utf8_lossy(&bytes))
                    );
                    assert_eq!(
                        editor.read(cx).committed_text(),
                        saved["draft"]["text"].as_str().unwrap()
                    );
                    assert_eq!(
                        saved["text_sha256"],
                        nxmd::recovery::fingerprint(editor.read(cx).committed_text().as_bytes())
                    );
                    assert!(draft.join("lease").is_file());
                    assert!(
                        nxmd::recovery::discover(&s.recovery_root())
                            .unwrap()
                            .0
                            .is_empty()
                    );
                }
            })
            .unwrap();
        if action == "failed" {
            assert_eq!(fs::read(blocked).unwrap(), b"obstruction");
        } else {
            assert!(!blocked.exists());
        }
    }
}

#[gpui::test]
fn last_tab_and_history_distinguish_close_from_trash(cx: &mut TestAppContext) {
    for trash in [false, true] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        let original = fs::read(root.join(NOTE)).unwrap();
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document(NOTE.into()), w, cx).unwrap();
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                // Keep only the NOTE entry in Back, then close the other document.
                s.close_index(1, w, cx);
                assert!(s.history.available(false));
                if trash {
                    s.trash_note(w, cx);
                } else {
                    s.close_tab(&CloseTab, w, cx);
                }
            })
            .unwrap();
        if trash {
            answer(cx, "Move to trash");
            assert_recovered(&root, &original);
        }
        f.view
            .update(cx, |s, w, _| {
                assert_eq!(s.history.available(false), !trash);
                assert!(!s.history.available(true));
                assert!(s.tabs.is_empty() && s.navigation.is_none());
                assert!(s.focus.is_focused(w));
                let saved = Session::load(&s.portable.session_path()).unwrap();
                assert!(saved.tabs.is_empty() && saved.active == 0);
            })
            .unwrap();
    }
}

#[gpui::test]
fn late_decode_cannot_satisfy_reopened_key(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let key = ImageKey {
        note: "pic.png".into(),
        source: String::new(),
    };
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document(key.note.clone()), w, cx).unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while !s.catalog.as_ref().unwrap().snapshot().ready {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
            s.poll_images(cx);
            s.images.borrow_mut().request(key.clone());
            s.poll_images(cx);
            assert!(s.image_task.is_some());
            assert!(matches!(
                s.images.borrow_mut().request(key.clone()),
                ImageState::Loading
            ));
            // The outstanding task cannot deliver its result inside this same update.
            s.close_tab(&CloseTab, w, cx);
            s.navigate(s.document(key.note.clone()), w, cx).unwrap();
            assert!(matches!(
                s.images.borrow_mut().request(key.clone()),
                ImageState::Queued
            ));
        })
        .unwrap();
    cx.run_until_parked();
    f.view
        .update(cx, |s, _, _| {
            assert!(s.image_task.is_none());
            assert!(matches!(
                s.images.borrow_mut().request(key),
                ImageState::Queued
            ));
        })
        .unwrap();
    decoded(&f, cx);
}

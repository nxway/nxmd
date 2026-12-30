use super::*;
use core::prelude::v1::test;
use std::fs;

fn setup(cx: &mut TestAppContext, vault: bool) -> (tempfile::TempDir, WindowHandle<Workspace>) {
    let dir = tempfile::tempdir().unwrap();
    let owner = Rc::new(nxmd::portable::Portable::acquire(dir.path().join("data")).unwrap());
    owner.prepare().unwrap();
    let root = dir.path().join("Vault");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("Same.md"), "inside").unwrap();
    fs::write(root.join("Other.md"), "other").unwrap();
    fs::write(dir.path().join("Same.md"), "outside\r\n").unwrap();
    let mut session = Session::default();
    session.vault = Some(root.clone());
    session.tabs = vec!["Same.md".into(), "Other.md".into()];
    session.active = 1;
    let v = vault.then(|| Vault::open(root).unwrap());
    let view = cx.open_window(size(px(780.), px(360.)), |w, cx| {
        Workspace::from_session(w, cx, session, v, owner)
    });
    (dir, view)
}

#[gpui::test]
fn external_and_in_vault_reuse_dirty_editors_without_serializing_external_paths(
    cx: &mut TestAppContext,
) {
    let (dir, view) = setup(cx, true);
    let path = dir.path().join("Same.md");
    let (inside, outside) = view
        .update(cx, |s, w, cx| {
            let inside = s.tabs[1].editor().unwrap().clone();
            inside.update(cx, |ed, cx| ed.replace_range(0..0, "changed ", cx));
            s.open_file(&path, w, cx).unwrap();
            assert_eq!(s.active, 2);
            let outside = s.tabs[2].editor().unwrap().clone();
            outside.update(cx, |ed, cx| ed.replace_range(0..0, "外 ", cx));
            (inside, outside)
        })
        .unwrap();
    view.update(cx, |s, w, cx| {
        assert!(s.tabs[1].dirty.is_some() && s.tabs[2].dirty.is_some());
        s.open_file(&path, w, cx).unwrap();
        assert_eq!(s.tabs.len(), 3);
        assert!(s.is_single());
        assert_eq!(s.tabs[2].editor().unwrap(), &outside);
        assert_eq!(s.session.active, 1);
        assert_eq!(
            s.session.tabs,
            vec![PathBuf::from("Same.md"), "Other.md".into()]
        );
        assert!(s.current_session());
        let (_, draft) = s.snapshot(2, cx).unwrap();
        assert_eq!(draft.text, "外 outside\r\n");
        assert_eq!(
            draft.vault.join(draft.note),
            dunce::canonicalize(&path).unwrap()
        );
        s.open_file(&dir.path().join("Vault/Other.md"), w, cx)
            .unwrap();
        assert_eq!(s.active, 1);
        assert_eq!(s.tabs.len(), 3);
        assert_eq!(s.tabs[1].editor().unwrap(), &inside);
        assert_eq!(inside.read(cx).committed_text(), "changed other");
        assert!(s.save_tab(2, cx), "{}", s.status);
        assert_eq!(fs::read(&path).unwrap(), "外 outside\r\n".as_bytes());
        assert_eq!(
            fs::read(dir.path().join("Vault/Other.md")).unwrap(),
            b"other"
        );
    })
    .unwrap();
}

#[gpui::test]
fn direct_launch_conflict_keeps_previous_workspace_and_protects_draft(cx: &mut TestAppContext) {
    let (dir, view) = setup(cx, false);
    let path = dir.path().join("Same.md");
    view.update(cx, |s, w, cx| {
        assert!(s.tabs.is_empty());
        let file = SingleFile::select(&s.portable, &path).unwrap();
        let doc = file.load(&s.portable).unwrap();
        // Exercise the cold launch without binding the process-level IPC endpoint.
        s.file_launch = true;
        s.append_file(file, doc, w, cx).unwrap();
        assert!(s.catalog.is_none() && s.vault.is_none());
        s.tabs[0]
            .editor()
            .unwrap()
            .update(cx, |ed, cx| ed.replace_range(0..0, "mine ", cx));
    })
    .unwrap();
    view.update(cx, |s, w, cx| {
        fs::write(&path, "theirs").unwrap();
        assert!(!s.request_close(w, cx));
        assert!(s.tabs[0].slot.is_some() && s.tabs[0].dirty.is_some());
        let copy = dir.path().join("Copy.md");
        let stamp = (s.tabs[0].id, s.tabs[0].generation);
        s.copy_file(&copy, stamp, cx).unwrap();
        assert!(s.copy_file(&copy, stamp, cx).is_err());
        assert_eq!(fs::read(copy).unwrap(), b"mine outside\r\n");
        assert_eq!(fs::read(&path).unwrap(), b"theirs");
        assert_eq!(s.session.active, 1);
        assert_eq!(s.session.tabs.len(), 2);
        assert!(s.current_session());
        assert!(s.catalog.is_none());
        assert_eq!(s.tabs.len(), 1);
    })
    .unwrap();
}

#[gpui::test]
fn closing_standalone_returns_to_vault_selection_instead_of_physical_neighbor(
    cx: &mut TestAppContext,
) {
    let (dir, view) = setup(cx, true);
    view.update(cx, |s, w, cx| {
        let path = dir.path().join("Same.md");
        s.open_file(&dir.path().join("Vault/Same.md"), w, cx)
            .unwrap();
        assert_eq!(s.active, 0);
        let id = s.tabs[0].id;
        s.open_file(&path, w, cx).unwrap();
        assert_eq!(s.active, 2);
        s.close_index(2, w, cx);
        assert_eq!(s.tabs[s.active].id, id);
        assert_eq!(s.session.active, 0);
        assert_eq!(s.tabs.len(), 2);
    })
    .unwrap();
}

#[cfg(unix)]
#[gpui::test]
fn redirected_portable_profile_blocks_standalone_checkpoint_and_close(cx: &mut TestAppContext) {
    let (dir, view) = setup(cx, false);
    let path = dir.path().join("Same.md");
    view.update(cx, |s, w, cx| {
        s.file_launch = true;
        s.open_file(&path, w, cx).unwrap();
        s.tabs[0]
            .editor()
            .unwrap()
            .update(cx, |ed, cx| ed.replace_range(0..0, "mine ", cx));
    })
    .unwrap();
    let profile = dir.path().join("data/profile");
    let other = dir.path().join("elsewhere");
    fs::create_dir(&other).unwrap();
    fs::rename(&profile, dir.path().join("saved")).unwrap();
    std::os::unix::fs::symlink(&other, &profile).unwrap();
    view.update(cx, |s, w, cx| {
        assert!(!s.request_close(w, cx));
        assert!(s.tabs[0].dirty.is_some() && s.tabs[0].issue.is_some());
        assert_eq!(fs::read(path).unwrap(), b"outside\r\n");
        assert!(fs::read_dir(&other).unwrap().next().is_none());
    })
    .unwrap();
}

#[gpui::test]
fn pointer_file_actions_restore_editor_after_refusal_cancel_and_success(cx: &mut TestAppContext) {
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        super::super::bind_workspace_keys(cx);
    });
    let (dir, view) = setup(cx, false);
    let note = dir.path().join("Same.md");
    let other = dir.path().join("Vault/Other.md");
    let copy = dir.path().join("Copy.md");
    let editor = view
        .update(cx, |s, w, cx| {
            s.file_launch = true;
            s.open_file(&note, w, cx).unwrap();
            s.tabs[0].editor().unwrap().clone()
        })
        .unwrap();
    let draw = |cx: &mut TestAppContext| {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
    };
    for (offset, dest, submit) in [
        (64., Some(&other), false),
        (146., None, false),
        (64., Some(&copy), true),
    ] {
        draw(cx);
        view.update(cx, |_, w, cx| {
            assert!(editor.read(cx).focus_handle(cx).is_focused(w))
        })
        .unwrap();
        gpui::VisualTestContext::from_window(view.into(), cx)
            .simulate_click(point(px(780. - offset), px(63.)), Modifiers::default());
        draw(cx);
        view.update(cx, |s, w, cx| {
            let p = s
                .file_prompt
                .as_ref()
                .expect("path prompt opened from breadcrumb");
            assert_eq!(p.copy.is_some(), offset == 64.);
            assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
        if let Some(path) = dest {
            cx.update(|cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(path.display().to_string()))
            });
            cx.simulate_keystrokes(view.into(), "ctrl-v enter");
            draw(cx);
            if !submit {
                view.update(cx, |s, _, _| {
                    assert!(s.file_prompt.as_ref().unwrap().error.is_some())
                })
                .unwrap();
                assert_eq!(fs::read(path).unwrap(), b"other");
            }
        }
        if !submit {
            cx.simulate_keystrokes(view.into(), "escape");
        }
        draw(cx);
        view.update(cx, |s, w, cx| {
            assert!(s.file_prompt.is_none());
            assert!(
                editor.read(cx).focus_handle(cx).is_focused(w),
                "editor must own input after pointer action offset {offset}, submit {submit}"
            );
        })
        .unwrap();
        cx.simulate_keystrokes(view.into(), "ctrl-a ctrl-c");
        cx.update(|cx| {
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().unwrap(),
                "outside\r\n"
            )
        });
    }
    assert_eq!(fs::read(copy).unwrap(), fs::read(note).unwrap());
}

#[gpui::test]
fn inspecting_changed_disk_leaves_dirty_editor_focused(cx: &mut TestAppContext) {
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        super::super::bind_workspace_keys(cx);
    });
    let (dir, view) = setup(cx, false);
    let note = dir.path().join("Same.md");
    let editor = view
        .update(cx, |s, w, cx| {
            s.file_launch = true;
            s.sidebar = false;
            w.resize(size(px(998.), px(671.)));
            w.bounds_changed(cx);
            s.open_file(&note, w, cx).unwrap();
            let editor = s.tabs[0].editor().unwrap().clone();
            editor.update(cx, |ed, cx| ed.replace_range(0..0, "mine ", cx));
            editor
        })
        .unwrap();
    fs::write(&note, b"theirs").unwrap();
    view.update(cx, |s, w, cx| {
        assert!(!s.save_tab(0, cx));
        assert!(editor.read(cx).focus_handle(cx).is_focused(w));
    })
    .unwrap();
    cx.update_window(view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    gpui::VisualTestContext::from_window(view.into(), cx)
        .simulate_click(point(px(45.), px(671. - 49.)), Modifiers::default());
    let aux = cx
        .windows()
        .into_iter()
        .find(|win| *win != view.into())
        .expect("inspection must open");
    cx.update_window(aux, |_, w, _| w.remove_window()).unwrap();
    view.update(cx, |s, w, cx| {
        assert!(s.tabs[0].dirty.is_some() && s.tabs[0].slot.is_some());
        assert_eq!(editor.read(cx).committed_text(), "mine outside\r\n");
        assert!(
            editor.read(cx).focus_handle(cx).is_focused(w),
            "inspection lost editor focus"
        );
    })
    .unwrap();
    assert_eq!(fs::read(note).unwrap(), b"theirs");
}

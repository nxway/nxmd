use super::*;
use core::prelude::v1::test;
use std::fs;

struct Fixture {
    temp: tempfile::TempDir,
    view: WindowHandle<Workspace>,
    root: PathBuf,
    other: PathBuf,
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("vault");
        let other = temp.path().join("other");
        fs::create_dir_all(root.join("00Draft/Field")).unwrap();
        fs::create_dir(root.join("Target")).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(root.join("00Draft/Task.md"), b"Text\r\n").unwrap();
        fs::write(
            root.join("00Draft/Field/ridge.png"),
            include_bytes!("../../../tests/fixtures/sample.png"),
        )
        .unwrap();
        fs::write(root.join("00Draft/Field/Legend.md"), b"![Ridge](ridge.png)").unwrap();
        fs::write(root.join("Inbox.md"), b"Unrelated").unwrap();
        let root = dunce::canonicalize(root).unwrap();
        let other = dunce::canonicalize(other).unwrap();
        let profile =
            Rc::new(nxmd::portable::Portable::acquire(temp.path().join("profile")).unwrap());
        profile.prepare().unwrap();
        cx.update(|cx| {
            zorite_editor::bind_keys(cx);
            bind_workspace_keys(cx);
        });
        let view = cx.open_window(size(px(860.), px(540.)), |w, cx| {
            let session = Session {
                vault: Some(root.clone()),
                recent: vec![root.clone(), other.clone()],
                tabs: vec!["Inbox.md".into()],
                ..Session::default()
            };
            Workspace::from_session(w, cx, session, Some(Vault::open(&root).unwrap()), profile)
        });
        let f = Self {
            temp,
            view,
            root,
            other,
        };
        f.until(cx, |s| s.catalog.as_ref().unwrap().snapshot().ready);
        f
    }
    fn until(&self, cx: &mut TestAppContext, check: impl Fn(&Workspace) -> bool) {
        let start = Instant::now();
        loop {
            cx.run_until_parked();
            let done = self
                .view
                .update(cx, |s, _, cx| {
                    if !s.folder_busy() {
                        s.poll_images(cx);
                    }
                    assert!(
                        start.elapsed() < Duration::from_secs(8),
                        "Explorer timeout. {}. {:?} {:?}",
                        s.status,
                        s.entries,
                        s.explorer.selected
                    );
                    !s.folder_busy() && check(s)
                })
                .unwrap();
            if done {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn frame(&self, cx: &mut TestAppContext) {
        cx.update_window(self.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
    }
    fn keys(&self, cx: &mut TestAppContext, keys: &str) {
        for key in keys.split(' ') {
            self.frame(cx);
            cx.simulate_keystrokes(self.view.into(), key);
            cx.run_until_parked();
        }
    }
    fn name(&self, cx: &mut TestAppContext, value: &str) {
        self.view
            .update(cx, |s, w, cx| {
                let Some(p) = s.explorer.inline.as_ref() else {
                    panic!("no inline field: {}", s.status)
                };
                assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
                cx.write_to_clipboard(ClipboardItem::new_string(value.to_owned()));
            })
            .unwrap();
        self.keys(cx, "ctrl-v enter");
    }
}

#[gpui::test]
fn keyboard_folder_move_remaps_closed_paths_expansion_and_preserves_images(
    cx: &mut TestAppContext,
) {
    let f = Fixture::new(cx);
    let task = Path::new("00Draft/Task.md");
    f.keys(cx, "ctrl-shift-e home right right right");
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.expanded.contains(Path::new("00Draft/Field")));
            s.navigate(s.document(task.into()), w, cx).unwrap();
            s.tabs[s.active]
                .editor()
                .unwrap()
                .update(cx, |e, cx| e.set_cursor(2, cx));
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-e home f2");
    f.view
        .update(cx, |s, _, _| {
            assert!(s.explorer.inline.is_none());
            assert!(s.status.contains("Close"), "{}", s.status);
        })
        .unwrap();
    f.keys(cx, "ctrl-w ctrl-shift-e home f2");
    f.name(cx, "01書稿");
    f.until(cx, |s| {
        s.entries
            .iter()
            .any(|(e, _)| e.path == Path::new("01書稿/Field/Legend.md"))
    });
    f.keys(cx, "ctrl-m");
    f.name(cx, "Target/Fieldwork");
    f.until(cx, |s| {
        s.entries
            .iter()
            .any(|(e, _)| e.path == Path::new("Target/Fieldwork/Field/Legend.md"))
    });
    f.view
        .update(cx, |s, w, _| {
            assert!(s.tree_focus.is_focused(w));
            let key = s.explorer.identity.as_deref().unwrap();
            let expansion = s.publisher.expansion(&f.root, key).unwrap();
            assert!(expansion.contains(&"Target/Fieldwork/Field".into()));
            assert!(!expansion.contains(&"00Draft".into()));
            assert_eq!(
                s.publisher
                    .caret(key, Path::new("Target/Fieldwork/Task.md"))
                    .unwrap()
                    .offset,
                2
            );
            assert!(s.publisher.caret(key, task).is_none());
            assert_eq!(s.tabs.len(), 1);
        })
        .unwrap();
    f.keys(cx, "home delete");
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert!(f.root.join("Target/Fieldwork/Task.md").is_file());
    f.keys(cx, "delete");
    cx.simulate_prompt_answer("Move to trash");
    f.until(cx, |s| {
        !s.dialog_busy && !s.entries.iter().any(|(e, _)| e.path == Path::new("Target"))
    });
    let dir = fs::read_dir(f.root.join(".nxmd-trash"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        fs::read(dir.join("Target/Fieldwork/Task.md")).unwrap(),
        b"Text\r\n"
    );
    assert_eq!(
        fs::read(dir.join("Target/Fieldwork/Field/ridge.png")).unwrap(),
        include_bytes!("../../../tests/fixtures/sample.png")
    );
    assert_eq!(fs::read(f.root.join("Inbox.md")).unwrap(), b"Unrelated");
}

#[gpui::test]
fn inline_fields_scope_paste_cancel_and_keep_live_note_on_rename(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.keys(cx, "ctrl-shift-e home shift-insert");
    f.name(cx, "../escape");
    f.view
        .update(cx, |s, _, _| {
            assert!(s.explorer.inline.as_ref().unwrap().error.is_some())
        })
        .unwrap();
    assert!(!f.root.join("escape").exists());
    f.keys(cx, "escape shift-insert");
    f.name(cx, "Projects");
    f.until(cx, |s| {
        s.entries
            .iter()
            .any(|(e, _)| e.path == Path::new("00Draft/Projects"))
    });
    f.keys(cx, "insert");
    f.name(cx, "Hello");
    let editor = f
        .view
        .update(cx, |s, _, _| {
            assert_eq!(
                s.tabs[s.active].path,
                Path::new("00Draft/Projects/Hello.md")
            );
            s.tabs[s.active].editor().cloned().unwrap()
        })
        .unwrap();
    f.keys(cx, "x ctrl-s");
    f.until(cx, |s| {
        s.entries
            .iter()
            .any(|(e, _)| e.path == Path::new("00Draft/Projects/Hello.md"))
    });
    f.keys(cx, "ctrl-shift-e f2");
    f.name(cx, "World");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.tabs[s.active].editor(), Some(&editor));
            assert_eq!(
                s.tabs[s.active].path,
                Path::new("00Draft/Projects/World.md")
            );
        })
        .unwrap();
    assert_eq!(
        fs::read(f.root.join("00Draft/Projects/World.md")).unwrap(),
        b"x"
    );
    f.keys(cx, "ctrl-z");
    cx.update(|cx| assert_eq!(editor.read(cx).text(), ""));
}

#[gpui::test]
fn recent_vault_switch_obeys_conflict_veto_and_resets_explorer_focus(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.keys(cx, "ctrl-shift-o escape");
    f.view
        .update(cx, |s, w, cx| {
            assert!(
                s.tabs[0]
                    .editor()
                    .unwrap()
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w)
            )
        })
        .unwrap();
    f.keys(cx, "x");
    fs::write(f.root.join("Inbox.md"), "external").unwrap();
    f.keys(cx, "ctrl-shift-o enter");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.vault.as_ref().unwrap().root, f.root);
            assert!(s.tabs[0].dirty.is_some());
            assert!(s.explorer.recents.as_ref().unwrap().error.is_some());
        })
        .unwrap();
    assert_eq!(fs::read(f.root.join("Inbox.md")).unwrap(), b"external");
    fs::write(f.root.join("Inbox.md"), b"Unrelated").unwrap();
    f.keys(cx, "escape ctrl-s ctrl-shift-e home ctrl-shift-o enter");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.vault.as_ref().unwrap().root, f.other);
            assert_eq!(s.session.recent[0], f.other);
            assert!(s.tabs.is_empty());
            assert!(s.explorer.selected.is_none());
        })
        .unwrap();
    assert_eq!(fs::read(f.root.join("Inbox.md")).unwrap(), b"xUnrelated");
    assert!(f.temp.path().join("profile/profile/session.json").is_file());
}

#[gpui::test]
fn pointer_drag_requires_confirmation_and_preserves_selection_on_cancel(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.frame(cx);
    let send = |cx: &mut TestAppContext, e: PlatformInput| {
        cx.update_window(f.view.into(), |_, w, cx| {
            w.dispatch_event(e, cx);
        })
        .unwrap();
        cx.run_until_parked();
        f.frame(cx);
    };
    let from = point(px(85.), px(119.));
    let to = point(px(87.), px(149.));
    let drag = |cx: &mut TestAppContext| {
        send(
            cx,
            PlatformInput::MouseMove(MouseMoveEvent {
                position: from,
                ..Default::default()
            }),
        );
        send(
            cx,
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: from,
                click_count: 1,
                ..Default::default()
            }),
        );
        for position in [point(px(100.), px(122.)), to] {
            send(
                cx,
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    pressed_button: Some(MouseButton::Left),
                    ..Default::default()
                }),
            );
        }
        assert!(cx.read(|cx| cx.has_active_drag()));
    };
    let release = |cx: &mut TestAppContext| {
        send(
            cx,
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: to,
                click_count: 1,
                ..Default::default()
            }),
        )
    };
    drag(cx);
    f.keys(cx, "escape");
    assert!(!cx.read(|cx| cx.has_active_drag()));
    release(cx);
    assert!(!cx.has_pending_prompt());
    drag(cx);
    release(cx);
    assert!(cx.has_pending_prompt());
    assert!(f.root.join("00Draft").exists());
    cx.simulate_prompt_answer("Move folder");
    f.until(cx, |s| {
        !s.dialog_busy
            && s.entries
                .iter()
                .any(|(e, _)| e.path == Path::new("Target/00Draft"))
    });
    assert_eq!(
        fs::read(f.root.join("Target/00Draft/Task.md")).unwrap(),
        b"Text\r\n"
    );
    assert!(!f.root.join("00Draft").exists());
}

#[gpui::test]
fn old_requests_expire_while_closed_history_follows_the_verified_folder(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let stale = f
        .view
        .update(cx, |s, w, cx| {
            let path = PathBuf::from("00Draft/Task.md");
            let index = s.navigate(s.document(path.clone()), w, cx).unwrap().tab;
            s.tabs[index]
                .editor()
                .unwrap()
                .update(cx, |e, cx| e.set_cursor(2, cx));
            s.navigate(s.document("Inbox.md".into()), w, cx).unwrap();
            s.close_index(index, w, cx);
            s.document(path)
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-e home f2");
    f.name(cx, "Renamed");
    f.until(cx, |s| {
        s.entries
            .iter()
            .any(|(e, _)| e.path == Path::new("Renamed"))
    });
    fs::create_dir(f.root.join("00Draft")).unwrap();
    fs::write(f.root.join("00Draft/Task.md"), b"replacement").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            assert!(matches!(
                s.navigate(stale, w, cx),
                Err(NavigationError::PreviousVault)
            ));
            s.travel_history(false, w, cx);
            assert_eq!(s.tabs[s.active].path, Path::new("Renamed/Task.md"));
            let ed = s.tabs[s.active].editor().unwrap().read(cx);
            assert_eq!(ed.text(), "Text\r\n");
            assert_eq!(ed.cursor(), 2);
        })
        .unwrap();
}

#[gpui::test]
fn delayed_confirmation_cannot_mutate_replaced_source_or_busy_workspace(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.keys(cx, "ctrl-shift-e home delete");
    assert!(cx.has_pending_prompt());
    // Create the external substitution while the dialog is still open.
    // NTFS can refuse even this fixture rename with a watch on Field.
    let retired = f
        .view
        .update(cx, |s, _, _| {
            s.catalog.as_mut().unwrap().retire_for_folder_change()
        })
        .unwrap();
    retired.recv_timeout(Duration::from_secs(5)).unwrap();
    fs::rename(f.root.join("00Draft"), f.root.join("Outside")).unwrap();
    fs::create_dir(f.root.join("00Draft")).unwrap();
    fs::write(f.root.join("00Draft/keep.md"), b"new").unwrap();
    f.view
        .update(cx, |s, _, _| {
            let vault = s.vault.clone().unwrap();
            s.replace_catalog(&vault);
        })
        .unwrap();
    f.until(cx, |s| s.catalog.as_ref().unwrap().snapshot().ready);
    cx.simulate_prompt_answer("Move to trash");
    f.until(cx, |s| {
        !s.dialog_busy && s.catalog.as_ref().unwrap().snapshot().ready
    });
    assert_eq!(fs::read(f.root.join("00Draft/keep.md")).unwrap(), b"new");
    assert!(f.root.join("Outside/Task.md").is_file());
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.status.contains("replaced"), "{}", s.status);
            s.explorer.busy = true;
            assert!(!s.request_close(w, cx));
            assert!(matches!(
                s.navigate(s.document("Outside/Task.md".into()), w, cx),
                Err(NavigationError::Stale)
            ));
            assert_eq!(s.tabs.len(), 1);
            s.explorer.busy = false;
        })
        .unwrap();
}

#[gpui::test]
fn retired_catalog_cannot_resume_on_a_substituted_vault(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let (retired, editor, revision) = f
        .view
        .update(cx, |s, _, _| {
            (
                s.catalog.as_mut().unwrap().retire_for_folder_change(),
                s.tabs[0].editor().unwrap().clone(),
                s.catalog_revision,
            )
        })
        .unwrap();
    retired.recv_timeout(Duration::from_secs(5)).unwrap();
    let original = f.temp.path().join("original");
    fs::rename(&f.root, &original).unwrap();
    fs::create_dir(&f.root).unwrap();
    fs::write(f.root.join("Replacement.md"), b"new").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            assert_ne!(revision, 0);
            assert!(!s.resume_folder_catalog());
            assert_eq!(s.catalog_revision, revision);
            assert!(s.explorer.fenced && s.explorer.identity.is_none());
            assert!(s.status.contains("Reopen"));
            s.refresh();
            s.poll_images(cx);
            assert!(s.entries.is_empty());
            assert!(!s.catalog.as_ref().unwrap().snapshot().ready);
            assert_eq!(s.tabs[0].editor(), Some(&editor));
            assert_eq!(editor.read(cx).text(), "Unrelated");
            s.install_vault(Vault::open(&f.root).unwrap(), w, cx);
        })
        .unwrap();
    f.until(cx, |s| s.catalog.as_ref().unwrap().snapshot().ready);
    f.view
        .update(cx, |s, _, _| {
            assert!(!s.explorer.fenced);
            assert_eq!(s.entries.len(), 1);
            assert_eq!(s.entries[0].0.path, Path::new("Replacement.md"));
        })
        .unwrap();
    assert_eq!(fs::read(original.join("Inbox.md")).unwrap(), b"Unrelated");
    assert_eq!(fs::read(f.root.join("Replacement.md")).unwrap(), b"new");
}

#[gpui::test]
fn expansion_revokes_same_byte_replacement_and_protects_a_live_draft(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("00Draft/Task.md".into()), w, cx)
                .unwrap();
        })
        .unwrap();
    f.keys(cx, "ctrl-w");
    let retired = f
        .view
        .update(cx, |s, _, _| {
            s.catalog.as_mut().unwrap().retire_for_folder_change()
        })
        .unwrap();
    retired.recv_timeout(Duration::from_secs(5)).unwrap();
    let original = f.temp.path().join("original");
    fs::rename(&f.root, &original).unwrap();
    fs::create_dir_all(f.root.join("00Draft")).unwrap();
    fs::write(f.root.join("00Draft/Task.md"), b"unrelated replacement").unwrap();
    fs::write(f.root.join("Inbox.md"), b"Unrelated").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            let old = s.document("00Draft/Task.md".into());
            s.toggle_directory(s.vault_id, Path::new("00Draft"));
            assert!(s.explorer.revoked);
            assert!(s.snapshot_reader().is_none());
            s.show_quick_open(&QuickOpen, w, cx);
            s.open_vault_search(&OpenVaultSearch, w, cx);
            s.refresh_explorer(&RefreshExplorer, w, cx);
            assert!(s.quick_open.is_none() && s.vault_search.is_none());
            assert!(s.status.contains("reopen") && s.entries.is_empty());
            assert!(s.navigate(old, w, cx).is_err());
            assert!(
                s.navigate(s.document("00Draft/Task.md".into()), w, cx)
                    .is_err()
            );
            s.insert_images(
                vec![(
                    include_bytes!("../../../tests/fixtures/sample.png").to_vec(),
                    None,
                )],
                cx,
            );
            assert!(!s.import_busy);
            s.new_note(&NewNote, w, cx);
            assert!(!s.dialog_busy);
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-t ctrl-end x ctrl-s ctrl-w");
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs.len(), 1);
            assert_eq!(s.tabs[0].path, Path::new("Inbox.md"));
            assert!(s.tabs[0].dirty.is_some() && s.tabs[0].slot.is_some());
            assert!(s.tabs[0].issue.is_some());
            assert!(!s.request_close(w, cx));
            s.open_vault(&OpenVault, w, cx);
            assert!(!s.dialog_busy);
            s.reload_disk(w, cx);
            assert_eq!(
                s.tabs[0].editor().unwrap().read(cx).committed_text(),
                "Unrelatedx"
            );
            s.keep_close(w, cx);
            assert!(s.tabs.is_empty());
            assert_eq!(s.pending.len(), 1);
            assert_eq!(s.pending[0].draft.text, "Unrelatedx");
        })
        .unwrap();
    assert_eq!(fs::read(original.join("Inbox.md")).unwrap(), b"Unrelated");
    assert_eq!(fs::read(f.root.join("Inbox.md")).unwrap(), b"Unrelated");
    assert_eq!(
        fs::read(f.root.join("00Draft/Task.md")).unwrap(),
        b"unrelated replacement"
    );
    assert_eq!(fs::read_dir(&f.root).unwrap().count(), 2);
}

#[gpui::test]
fn recent_vault_modal_does_not_consume_modified_keys_as_bare_actions(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.keys(cx, "ctrl-shift-o");
    f.keys(cx, "ctrl-tab ctrl-shift-t ctrl-w ctrl-enter alt-down");
    f.view.update(cx, |s, _, _| {
        assert_eq!(s.vault.as_ref().unwrap().root, f.root);
        assert_eq!(s.explorer.recents.as_ref().unwrap().index, 0);
        assert_eq!(s.tabs.len(), 1);
    }).unwrap();
    f.keys(cx, "enter");
    f.view.update(cx, |s, _, _| {
        assert_eq!(s.vault.as_ref().unwrap().root, f.other);
        assert!(s.explorer.recents.is_none());
    }).unwrap();
}

#[gpui::test]
fn unavailable_initial_identity_is_not_a_changed_vault(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view.update(cx, |s, _, _| {
        s.explorer.identity = None;
    }).unwrap();
    f.keys(cx, "ctrl-shift-e home shift-insert");
    f.name(cx, "53. Studio Notes");
    f.view.update(cx, |s, _, _| {
        let message = s.explorer.inline.as_ref().unwrap().error.as_deref().unwrap();
        assert!(message.contains("Cannot verify"), "{message}");
        assert!(!message.contains("Vault changed"), "{message}");
        assert!(!s.explorer.revoked);
    }).unwrap();
    assert!(!f.root.join("00Draft/53. Studio Notes").exists());
    assert_eq!(fs::read(f.root.join("Inbox.md")).unwrap(), b"Unrelated");
}

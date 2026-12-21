use super::*;
use core::prelude::v1::test;
use gpui::{AppContext as _, EntityInputHandler as _};
use std::fs;

struct Fixture {
    dir: tempfile::TempDir,
    view: WindowHandle<Workspace>,
}

fn test_profile(path: PathBuf) -> Rc<nxmd::portable::Portable> {
    let owner = nxmd::portable::Portable::acquire(path).unwrap();
    owner.prepare().unwrap();
    Rc::new(owner)
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("vault");
        fs::create_dir_all(root.join("left")).unwrap();
        fs::create_dir_all(root.join("right")).unwrap();
        fs::write(root.join("left/A.md"), "one\r\n**東京**\ne\u{301} 👩‍💻").unwrap();
        fs::write(root.join("right/A.md"), "second").unwrap();
        fs::write(root.join("bad.md"), [0xff]).unwrap();
        fs::write(root.join("other.txt"), "other").unwrap();
        image::RgbaImage::new(4, 4)
            .save(root.join("pic.png"))
            .unwrap();
        let view = cx.open_window(size(px(780.), px(360.)), |w, cx| {
            Workspace::from_session(
                w,
                cx,
                Session::default(),
                Some(Vault::open(root).unwrap()),
                test_profile(dir.path().join("config")),
            )
        });
        Self { dir, view }
    }
    fn jump(&self, request: DocumentRequest, cx: &mut TestAppContext) -> JumpReceipt {
        self.view
            .update(cx, |s, w, cx| {
                s.navigate(request, w, cx).unwrap().jump.unwrap()
            })
            .unwrap()
    }
    fn visible<T>(
        &self,
        cx: &mut TestAppContext,
        action: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) -> T,
    ) -> T {
        let (output, receipt) = self.view.update(cx, |s, w, cx| {
            let output = action(s, w, cx);
            (output, JumpReceipt(s.navigation.as_ref().unwrap().result.clone()))
        }).unwrap();
        self.frames(cx, &receipt);
        assert_eq!(receipt.status(), JumpStatus::Visible);
        output
    }
    fn frames(&self, cx: &mut TestAppContext, result: &JumpReceipt) {
        for _ in 0..6 {
            if result.status() != JumpStatus::AwaitingLayout {
                return;
            }
            cx.update_window(self.view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
        }
        assert_ne!(
            result.status(),
            JumpStatus::AwaitingLayout,
            "jump never completed after painting"
        );
    }
}

#[gpui::test]
fn open_identity_errors_and_dirty_history(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let (editor, request) = f
        .view
        .update(cx, |s, w, cx| {
            let first = s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            assert!(!first.reused);
            let editor = s.tabs[first.tab].editor().unwrap().clone();
            editor.update(cx, |e, cx| e.replace_range(0..0, "dirty ", cx));
            let request = s.live_document(first.tab, cx).unwrap().at(6);
            assert!(
                s.navigate(s.document("left/./A.md".into()), w, cx)
                    .unwrap()
                    .reused
            );
            assert!(
                !s.navigate(s.document("right/A.md".into()), w, cx)
                    .unwrap()
                    .reused
            );
            assert_ne!(s.tabs[s.active].editor().unwrap(), &editor);
            s.navigate(s.document("pic.png".into()), w, cx).unwrap();
            assert!(s.tabs[s.active].editor().is_none());
            for (path, kind) in [
                ("missing.md", 0),
                ("bad.md", 1),
                ("other.txt", 2),
                ("../outside.md", 3),
            ] {
                let e = s.navigate(s.document(path.into()), w, cx).unwrap_err();
                assert!(matches!(
                    (e, kind),
                    (NavigationError::Missing, 0)
                        | (NavigationError::Load(_), 1)
                        | (NavigationError::Unsupported, 2)
                        | (NavigationError::InvalidPath(_), 3)
                ));
                assert_eq!(s.tabs.len(), 3);
                assert_eq!(s.active, 2);
            }
            (editor, request)
        })
        .unwrap();
    fs::write(f.dir.path().join("vault/left/A.md"), "external").unwrap();
    let result = f.jump(request, cx);
    f.frames(cx, &result);
    assert_eq!(result.status(), JumpStatus::Visible);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[s.active].editor(), Some(&editor));
            assert!(s.tabs[s.active].dirty.is_some());
            assert_eq!(s.tabs[s.active].generation, 1);
            assert!(editor.read(cx).text().starts_with("dirty "));
            assert!(!s.save_tab(s.active, cx));
            assert_eq!(
                fs::read(f.dir.path().join("vault/left/A.md")).unwrap(),
                b"external"
            );
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    f.view
        .update(cx, |_, _, cx| {
            assert_eq!(editor.read(cx).text(), "one\r\n**東京**\ne\u{301} 👩‍💻")
        })
        .unwrap();
}

#[gpui::test]
fn source_versions_boundaries_and_reopen(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let src = fs::read_to_string(f.dir.path().join("vault/left/A.md")).unwrap();

    f.view
        .update(cx, |s, w, cx| {
            let target = s
                .snapshot_reader()
                .unwrap()
                .read(Path::new("left/A.md"))
                .unwrap();
            for offset in [
                4,
                src.find('東').unwrap() + 1,
                src.find('\u{301}').unwrap(),
                src.find('💻').unwrap(),
                src.len() + 1,
            ] {
                assert!(matches!(
                    s.navigate(target.at(offset), w, cx),
                    Err(NavigationError::Stale)
                ));
                assert!(s.tabs.is_empty());
            }
            let at = src.find('東').unwrap();
            let opened = s.navigate(target.at(at), w, cx).unwrap();
            let live = s.live_document(opened.tab, cx).unwrap().at(at);
            let wrong = s.document("right/A.md".into());
            s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
            let mut wrong_live = live.clone();
            wrong_live.path = wrong.path;
            assert!(matches!(
                s.navigate(wrong_live, w, cx),
                Err(NavigationError::Stale)
            ));
            let ed = s.tabs[0].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.replace_range(0..0, "x", cx));
            assert!(matches!(
                s.navigate(live, w, cx),
                Err(NavigationError::Stale)
            ));
            let edited = s.live_document(0, cx).unwrap().at(0);
            let old_file = target.at(at);
            assert!(matches!(
                s.navigate(old_file, w, cx),
                Err(NavigationError::Stale)
            ));
            s.close_index(0, w, cx);
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            assert!(matches!(
                s.navigate(edited, w, cx),
                Err(NavigationError::Stale)
            ));
        })
        .unwrap();
}

#[gpui::test]
fn offscreen_table_and_resize_before_publication(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let prefix = "Unicode Ж東京 👩‍💻\r\n".repeat(140);
    let src = format!(
        "{prefix}<!-- table:grid cols=160,580,400 -->\n| A | B | C |\n| --- | --- | --- |\n| left | middle | 東京target |\nEnd"
    );
    fs::write(f.dir.path().join("vault/long.md"), &src).unwrap();
    let offset = src.find("target").unwrap();
    let request = f
        .view
        .update(cx, |s, _, _| {
            s.snapshot_reader()
                .unwrap()
                .read(Path::new("long.md"))
                .unwrap()
                .at(offset)
        })
        .unwrap();
    let result = f
        .view
        .update(cx, |s, w, cx| {
            let result = s.navigate(request, w, cx).unwrap().jump.unwrap();
            assert_eq!(result.status(), JumpStatus::AwaitingLayout);
            w.resize(size(px(680.), px(320.)));
            w.bounds_changed(cx);
            result
        })
        .unwrap();
    f.frames(cx, &result);
    assert_eq!(result.status(), JumpStatus::Visible);
    f.view
        .update(cx, |s, _, cx| {
            let e = s.tabs[s.active].editor().unwrap().read(cx);
            let caret = e.bounds_for_offset(offset).unwrap();
            assert!(s.document_scroll.bounds().contains(&caret.center()));
            assert!(s.document_scroll.offset().y < px(-1000.));
            assert_eq!(s.tabs[s.active].generation, 0);
            assert_eq!(e.text(), src);
        })
        .unwrap();
}

#[gpui::test]
fn cancel_pending_on_edit_switch_close_move_or_vault_change(cx: &mut TestAppContext) {
    for action in ["edit", "switch", "close", "move", "vault"] {
        let f = Fixture::new(cx);
        let (ticket, original) = f
            .view
            .update(cx, |s, w, cx| {
                let i = s
                    .navigate(s.document("left/A.md".into()), w, cx)
                    .unwrap()
                    .tab;
                let original = s.live_document(i, cx).unwrap().at(2);
                let ticket = s.navigate(original.clone(), w, cx).unwrap().jump.unwrap();
                match action {
                    "edit" => s.tabs[i]
                        .editor()
                        .unwrap()
                        .update(cx, |e, cx| e.replace_range(0..0, "x", cx)),
                    "switch" => {
                        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                    }
                    "close" => s.close_index(i, w, cx),
                    "move" => {
                        assert!(s.save_tab(i, cx));
                        let vault = s.vault.as_ref().unwrap();
                        let tab = &s.tabs[i];
                        let TabContent::Markdown { doc, .. } = &tab.content else {
                            unreachable!()
                        };
                        vault
                            .move_document(
                                doc,
                                &vault.open_move_source(&tab.path).unwrap(),
                                Path::new("new.md"),
                            )
                            .unwrap();
                        s.retarget_moved_note(i, "new.md".into(), w, cx).unwrap();
                    }
                    _ => s.install_vault(Vault::open(f.dir.path().join("vault")).unwrap(), w, cx),
                }
                (ticket, original)
            })
            .unwrap();
        f.frames(cx, &ticket);
        assert_eq!(ticket.status(), JumpStatus::Cancelled, "{action}");
        f.view
            .update(cx, |s, w, cx| {
                assert_eq!(s.history.available(false), action == "switch");
                assert!(!s.history.available(true));
                if action == "move" {
                    assert!(matches!(
                        s.navigate(original, w, cx),
                        Err(NavigationError::Stale)
                    ));
                    fs::write(f.dir.path().join("vault/left/A.md"), "replacement").unwrap();
                } else if action == "vault" {
                    assert!(matches!(
                        s.navigate(original, w, cx),
                        Err(NavigationError::PreviousVault)
                    ));
                }
                assert_eq!(s.document_scroll.offset().y, px(0.));
            })
            .unwrap();
    }
}

#[gpui::test]
fn deferred_locations_follow_the_latest_request_and_reject_preedit(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let (first, second, editor, at) = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let live = s.live_document(i, cx).unwrap();
            let ed = s.tabs[i].editor().unwrap().clone();
            let original = ed.read(cx).committed_text().to_owned();
            let at = original.find('東').unwrap();
            let first = s.navigate(live.at(0), w, cx).unwrap().jump.unwrap();
            let second = s.navigate(live.at(at), w, cx).unwrap().jump.unwrap();
            assert_eq!(first.status(), JumpStatus::Cancelled);
            (first, second, ed, at)
        })
        .unwrap();
    f.frames(cx, &second);
    assert_eq!(second.status(), JumpStatus::Visible);
    assert_eq!(first.status(), JumpStatus::Cancelled);
    f.view
        .update(cx, |s, w, cx| {
            let seen = s.live_document(s.active, cx).unwrap();
            let before = editor.read(cx).committed_text().to_owned();
            editor.update(cx, |e, cx| {
                let utf16 = before[..at].encode_utf16().count();
                assert_eq!(
                    e.selected_text_range(false, w, cx).unwrap().range,
                    utf16..utf16
                );
                e.replace_and_mark_text_in_range(None, "か", Some(1..1), w, cx);
            });
            assert_eq!(editor.read(cx).committed_text(), before);
            assert_eq!(s.tabs[s.active].generation, 0);
            assert!(s.live_document(s.active, cx).is_none());
            assert!(matches!(
                s.navigate(seen.at(at), w, cx),
                Err(NavigationError::Stale)
            ));
            let disk = s
                .snapshot_reader()
                .unwrap()
                .read(Path::new("left/A.md"))
                .unwrap()
                .at(at);
            assert!(matches!(
                s.navigate(disk, w, cx),
                Err(NavigationError::Stale)
            ));
        })
        .unwrap();
}

#[gpui::test]
fn restore_skips_missing_paths_without_activating_an_unrelated_index(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let profile = test_profile(f.dir.path().join("restored"));
    let config = profile.session_path();
    let session = Session {
        vault: Some(root.clone()),
        tabs: vec!["missing.md".into(), "pic.png".into(), "right/A.md".into()],
        active: 1,
        ..Default::default()
    };
    let view = cx.open_window(size(px(720.), px(380.)), |w, cx| {
        Workspace::from_session(w, cx, session, Some(Vault::open(&root).unwrap()), profile)
    });
    view.update(cx, |s, _, _| {
        assert_eq!(s.tabs.len(), 2);
        assert_eq!(s.tabs[s.active].path, Path::new("pic.png"));
        assert!(
            s.tabs
                .iter()
                .all(|t| t.generation == 0 && t.dirty.is_none())
        );
    })
    .unwrap();
    let stored = Session::load(&config).unwrap();
    assert_eq!(stored.tabs[stored.active], Path::new("pic.png"));
}

#[cfg(unix)]
#[gpui::test]
fn internal_alias_reuses_local_tab_and_outside_link_is_rejected(cx: &mut TestAppContext) {
    use std::os::unix::fs::symlink;
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    symlink("left/A.md", root.join("alias.md")).unwrap();
    fs::write(f.dir.path().join("foreign.md"), "foreign").unwrap();
    symlink("../foreign.md", root.join("outside.md")).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            assert!(
                s.navigate(s.document("alias.md".into()), w, cx)
                    .unwrap()
                    .reused
            );
            assert!(matches!(
                s.navigate(s.document("outside.md".into()), w, cx),
                Err(NavigationError::InvalidPath(_))
            ));
            assert_eq!(s.tabs.len(), 1);
        })
        .unwrap();
}

#[cfg(any(unix, windows))]
#[gpui::test]
fn move_via_parent_alias_retains_one_editor(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    #[cfg(unix)]
    let parent = {
        std::os::unix::fs::symlink("right", root.join("folder-alias")).unwrap();
        let picker_root = f.dir.path().join("picker-vault");
        std::os::unix::fs::symlink(&root, &picker_root).unwrap();
        picker_root.join("folder-alias")
    };
    #[cfg(windows)]
    let parent = root.join("RIGHT");
    let original = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let editor = s.tabs[i].editor().unwrap().clone();
            s.move_note(w, cx);
            editor
        })
        .unwrap();
    cx.simulate_new_path_selection(|_| Some(parent.join("moved.md")));
    cx.run_until_parked();
    f.view
        .update(cx, |s, w, cx| {
            assert!(root.join("right/moved.md").is_file(), "{}", s.status);
            let opened = s
                .navigate(s.document("right/moved.md".into()), w, cx)
                .unwrap();
            assert!(
                opened.reused,
                "canonical destination opened a second editor"
            );
            assert_eq!(s.tabs[opened.tab].editor(), Some(&original));
            assert_eq!(s.tabs.len(), 1);
        })
        .unwrap();
}

#[gpui::test]
fn revisit_offscreen_wrapped_paragraph(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let head = "first\n".repeat(185);
    let src = format!("{head}{}done\nend", "long Ж🙂 ".repeat(330));
    fs::write(f.dir.path().join("vault/wrap.md"), &src).unwrap();
    let target = src.find("done").unwrap();
    let version = f
        .view
        .update(cx, |s, w, cx| {
            let i = s.navigate(s.document("wrap.md".into()), w, cx).unwrap().tab;
            s.live_document(i, cx).unwrap()
        })
        .unwrap();
    for at in [target, 0, target, 0, target] {
        let receipt = f.jump(version.at(at), cx);
        f.frames(cx, &receipt);
        assert_eq!(receipt.status(), JumpStatus::Visible, "{at}");
        f.view
            .update(cx, |s, _, cx| {
                let e = s.tabs[s.active].editor().unwrap().read(cx);
                assert!(
                    s.document_scroll
                        .bounds()
                        .contains(&e.bounds_for_offset(at).unwrap().center())
                );
            })
            .unwrap();
    }
}

#[path = "navigation_acceptance_tests.rs"]
pub(super) mod acceptance;

#[gpui::test]
fn desktop_edits_follow_caret_and_leave_manual_scroll_alone(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let editor = f
        .view
        .update(cx, |s, w, cx| {
            let tab = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            s.tabs[tab].editor().unwrap().clone()
        })
        .unwrap();
    let paste = "\r\n東京 test ".repeat(100);
    f.view
        .update(cx, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.focus(w, cx);
                e.set_cursor(e.text().len(), cx);
                e.replace_text_in_range(None, &paste, w, cx);
            })
        })
        .unwrap();
    let draw = |cx: &mut TestAppContext| {
        for _ in 0..3 {
            cx.update_window(f.view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
        }
    };
    draw(cx);
    f.view
        .update(cx, |s, _, cx| {
            let e = editor.read(cx);
            let caret = e.bounds_for_offset(e.cursor()).unwrap();
            assert!(
                s.document_scroll.bounds().contains(&caret.center()),
                "{caret:?}, {:?}",
                s.document_scroll.bounds()
            );
            assert!(s.document_scroll.offset().y < px(-300.));
            s.document_scroll.set_offset(point(px(0.), px(0.)));
        })
        .unwrap();
    draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.document_scroll.offset().y, px(0.));
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(editor.read(cx).text(), "one\r\n**東京**\ne\u{301} 👩‍💻");
            assert_eq!(s.document_scroll.offset().y, px(0.));
            w.dispatch_action(Box::new(zorite_editor::Redo), cx);
        })
        .unwrap();
    draw(cx);
    f.view
        .update(cx, |s, _, cx| {
            let e = editor.read(cx);
            assert!(e.text().ends_with(&paste));
            assert!(
                s.document_scroll
                    .bounds()
                    .contains(&e.bounds_for_offset(e.cursor()).unwrap().center())
            );
        })
        .unwrap();
}

#[gpui::test]
fn desktop_disallowed_vault_displays_reason(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view
        .update(cx, |s, w, cx| s.open_vault(&OpenVault, w, cx))
        .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![f.dir.path().to_path_buf()]));
    cx.run_until_parked();
    let (title, message) = cx.pending_prompt().expect("visible rejection");
    assert!(title.contains("Cannot open"));
    assert!(message.contains("separate") && message.contains("portable"));
    cx.simulate_prompt_answer("OK");
    cx.run_until_parked();
    f.view
        .update(cx, |s, _, _| {
            assert!(!s.dialog_busy);
            assert_eq!(
                s.vault.as_ref().unwrap().root,
                dunce::canonicalize(f.dir.path().join("vault")).unwrap()
            );
        })
        .unwrap();
}

#[gpui::test]
fn desktop_move_protects_note_adjacent_image_identity(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let source = "![](image-1.png)\r\n";
    fs::write(root.join("left/A.md"), source).unwrap();
    fs::copy(root.join("pic.png"), root.join("left/image-1.png")).unwrap();
    fs::write(root.join("right/image-1.png"), b"different").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            s.move_note(w, cx);
        })
        .unwrap();
    cx.simulate_new_path_selection(|_| Some(root.join("right/moved.md")));
    cx.run_until_parked();
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.status.contains("image-1.png"), "{}", s.status);
            assert_eq!(fs::read(root.join("left/A.md")).unwrap(), source.as_bytes());
            assert!(!root.join("right/moved.md").exists());
            s.move_note(w, cx);
        })
        .unwrap();
    cx.simulate_new_path_selection(|_| Some(root.join("left/renamed.md")));
    cx.run_until_parked();
    assert_eq!(
        fs::read(root.join("left/renamed.md")).unwrap(),
        source.as_bytes()
    );
    assert_eq!(
        fs::read(root.join("right/image-1.png")).unwrap(),
        b"different"
    );
    assert_eq!(
        fs::read(root.join("left/image-1.png")).unwrap(),
        fs::read(root.join("pic.png")).unwrap()
    );
}

#[gpui::test]
fn desktop_repeated_enter_and_up_keep_active_caret_visible(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view.update(cx, |s,w,cx| {
        let tab = s.navigate(s.document("right/A.md".into()), w, cx).unwrap().tab;
        s.tabs[tab].editor().unwrap().update(cx, |e,cx| {
            e.focus(w,cx);
            e.set_cursor(e.text().len(),cx);
        });
    }).unwrap();
    for step in 0..76 {
        f.view.update(cx, |_,w,cx| {
            if step < 48 {
                w.dispatch_action(Box::new(zorite_editor::Newline),cx);
            } else {
                w.dispatch_action(Box::new(zorite_editor::Up),cx);
            }
        }).unwrap();
        for _ in 0..2 {
            cx.update_window(f.view.into(), |_,w,cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            }).unwrap();
        }
        f.view.update(cx, |s,_,cx| {
            let e = s.tabs[s.active].editor().unwrap().read(cx);
            let caret = e.bounds_for_offset(e.cursor()).unwrap();
            assert!(s.document_scroll.bounds().contains(&caret.center()), "step {step}: {caret:?}");
            assert_eq!(e.text().matches('\n').count(), (step+1).min(48));
        }).unwrap();
    }
}

#[gpui::test]
fn desktop_file_drop_import_persists_beside_nested_note(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = f.dir.path().join("vault/pic.png");
    let bytes = fs::read(&source).unwrap();
    let note = f.dir.path().join("vault/left/A.md");
    let original = fs::read_to_string(&note).unwrap();
    f.view.update(cx, |s,w,cx| {
        s.navigate(s.document("left/A.md".into()),w,cx).unwrap();
        s.insert_images(vec![(Vec::new(),Some(source))],cx);
    }).unwrap();
    cx.run_until_parked();
    f.view.update(cx, |s,_,cx|{
        let e = s.tabs[s.active].editor().unwrap().read(cx);
        assert!(e.text().contains("![](image-1.png)"), "{}", s.status);
        assert_eq!(s.tabs[s.active].generation,1);
        assert!(s.save_tab(s.active,cx));
    }).unwrap();
    assert_eq!(fs::read(note).unwrap(), format!("\n![](image-1.png)\n{original}").as_bytes());
    assert_eq!(fs::read(f.dir.path().join("vault/left/image-1.png")).unwrap(),bytes);
}

#[gpui::test]
fn local_link_requests_preserve_identity_bytes_and_dirty_history(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let path = root.join("right/東京 Notes.md");
    let body = format!("{}` `\r\n## Цель\r\n## Цель\r\n", "ordinary\r\n".repeat(90));
    fs::write(&path, &body).unwrap();
    fs::write(f.dir.path().join("out.md"), "# Outside").unwrap();
    fs::write(root.join("old.md"), "moved").unwrap();
    fs::rename(root.join("old.md"), root.join("new.md")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(f.dir.path(), root.join("escape")).unwrap();
    let receipt = f
        .view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            for bad in [
                "../../outside",
                "../right/東京%20Notes#absent",
                "../other.txt",
                "https://example.com",
                "../escape/out.md",
                "%FF",
                "../missing.md",
                "../old.md",
                "%2e%2e/%2e%2e/out.md",
            ] {
                assert!(s.follow_local_link(bad, false, w, cx).is_err());
                assert_eq!(s.active, 0);
                assert_eq!(s.tabs.len(), 1);
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            while !s.catalog.as_ref().unwrap().snapshot().ready {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(
                s.follow_local_link("A", true, w, cx)
                    .unwrap_err()
                    .to_string()
                    .contains("Ambiguous")
            );
            s.follow_local_link("../right/東京%20Notes#Цель", false, w, cx)
                .unwrap();
            assert_eq!(s.tabs[s.active].path, Path::new("right/東京 Notes.md"));
            assert!(
                s.tabs[s.active]
                    .editor()
                    .unwrap()
                    .read(cx)
                    .has_source_caret_at(body.find("##").unwrap())
            );
            JumpReceipt(s.navigation.as_ref().unwrap().result.clone())
        })
        .unwrap();
    f.frames(cx, &receipt);
    assert_eq!(receipt.status(), JumpStatus::Visible);
    let editor = f
        .view
        .update(cx, |s, _, cx| {
            let e = s.tabs[s.active].editor().unwrap().clone();
            e.update(cx, |e, cx| e.replace_range(0..0, "# unsaved\n", cx));
            e
        })
        .unwrap();
    fs::write(&path, "external").unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.checkpoint_now(1, cx).unwrap();
            let draft = fs::read_dir(s.recovery_root())
                .unwrap()
                .flatten()
                .map(|e| e.path().join("draft.json"))
                .find(|p| p.exists())
                .unwrap();
            let bytes = fs::read(&draft).unwrap();
            let generation = s.tabs[1].generation;
            s.follow_local_link("#unsaved", false, w, cx).unwrap();
            s.follow_local_link("left/A", true, w, cx).unwrap();
            s.follow_local_link("東京 Notes#unsaved", true, w, cx)
                .unwrap();
            assert_eq!(s.tabs[s.active].editor(), Some(&editor));
            assert!(editor.read(cx).has_source_caret_at(0));
            assert_eq!(s.tabs[1].generation, generation);
            assert_eq!(fs::read(draft).unwrap(), bytes);
            assert_eq!(fs::read(&path).unwrap(), b"external");
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    f.view
        .update(cx, |_, _, cx| {
            assert_eq!(editor.read(cx).committed_text(), body)
        })
        .unwrap();
}

#[cfg(unix)]
#[gpui::test]
fn engineering_same_note_fragment_is_bound_to_origin(cx: &mut TestAppContext) {
    for redirect in [false, true] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        let body = "[[#Here]]\r\n[here](#Here)\r\n# Here";
        fs::write(root.join("left/A.md"), body).unwrap();
        fs::write(root.join("right/A.md"), "different document\r\n# Here").unwrap();
        let original = f
            .view
            .update(cx, |s, w, cx| {
                let opened = s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
                let ed = s.tabs[opened.tab].editor().unwrap().clone();
                let stale = s.live_document(opened.tab, cx).unwrap().at(0);
                ed.update(cx, |e, cx| e.replace_range(0..0, "# unsaved\r\n", cx));
                assert!(matches!(
                    s.navigate(stale, w, cx),
                    Err(NavigationError::Stale)
                ));
                ed
            })
            .unwrap();
        fs::rename(root.join("left"), root.join("saved-original")).unwrap();
        if redirect {
            std::os::unix::fs::symlink(root.join("right"), root.join("left")).unwrap();
        }
        for (wiki, heading, offset) in [
            (
                true,
                "#Here",
                "# unsaved\r\n".len() + body.rfind("# Here").unwrap(),
            ),
            (false, "#unsaved", 0),
        ] {
            let receipt = f
                .view
                .update(cx, |s, w, cx| {
                    s.follow_local_link(heading, wiki, w, cx).unwrap();
                    assert_eq!(
                        s.tabs[s.active].editor(),
                        Some(&original),
                        "same-document link must retain its live editor"
                    );
                    assert_eq!(s.tabs.len(), 1);
                    assert!(original.read(cx).has_source_caret_at(offset));
                    JumpReceipt(s.navigation.as_ref().unwrap().result.clone())
                })
                .unwrap();
            f.frames(cx, &receipt);
            assert_eq!(receipt.status(), JumpStatus::Visible);
            f.view
                .update(cx, |s, w, cx| {
                    assert!(s.follow_local_link("#absent", wiki, w, cx).is_err());
                    assert!(original.read(cx).has_source_caret_at(offset));
                })
                .unwrap();
        }
    }
}

#[gpui::test]
fn history_replays_valid_source_locations_and_discards_forward_branch(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            let a = s.tabs[0].editor().unwrap().clone();
            a.update(cx, |e, cx| {
                e.replace_range(0..0, "# H\n", cx);
                e.place_source_caret(2, cx)
            });
        })
        .unwrap();
    let (a, generation, draft, checkpoint) = f.visible(cx, |s, w, cx| {
        let a = s.tabs[0].editor().unwrap().clone();
        let generation = s.tabs[0].generation;
        s.checkpoint_now(0, cx).unwrap();
        let draft = fs::read_dir(s.recovery_root())
            .unwrap()
            .flatten()
            .map(|e| e.path().join("draft.json"))
            .find(|p| p.exists())
            .unwrap();
        let checkpoint = fs::read(&draft).unwrap();
        s.follow_local_link("#H", true, w, cx).unwrap();
        (a, generation, draft, checkpoint)
    });

    f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));

    f.visible(cx, |s, w, cx| {
        assert!(a.read(cx).has_source_caret_at(2));
        s.travel_history(true, w, cx);
    });

    f.visible(cx, |s, w, cx| {
        assert!(a.read(cx).has_source_caret_at(0));
        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
        assert!(s.navigate(s.document("absent.md".into()), w, cx).is_err());
        s.travel_history(false, w, cx);
    });

    f.visible(cx, |s, w, cx| {
        assert_eq!(s.tabs[s.active].editor(), Some(&a));
        s.navigate(s.document("pic.png".into()), w, cx).unwrap();
        assert!(!s.history.available(true));
        s.travel_history(false, w, cx);
    });

    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[s.active].editor(), Some(&a));
            assert_eq!(generation, s.tabs[0].generation);
            assert_eq!(checkpoint, fs::read(draft).unwrap());
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(
                s.tabs[0].editor().unwrap().read(cx).committed_text(),
                "one\r\n**東京**\ne\u{301} 👩‍💻"
            );
        })
        .unwrap();
}

#[gpui::test]
fn history_reopen_move_edit_and_vault_lifetime(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let reopened = f.visible(cx, |s, w, cx| {
        s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
        let a = s.tabs[0].editor().unwrap().clone();
        a.update(cx, |e, cx| e.place_source_caret(3, cx));
        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
        s.close_index(0, w, cx);
        s.travel_history(false, w, cx);
        let reopened = s.tabs[s.active].editor().unwrap().clone();
        assert_ne!(reopened, a);
        reopened
    });

    f.visible(cx, |s, w, cx| {
        assert!(reopened.read(cx).has_source_caret_at(3));
        s.travel_history(true, w, cx);
    });

    f.visible(cx, |s, w, cx| {
        reopened.update(cx, |e, cx| {
            e.replace_range(0..0, "new", cx);
            e.place_source_caret(1, cx)
        });
        s.travel_history(false, w, cx);
        assert_eq!(s.tabs[s.active].editor(), Some(&reopened));
        assert!(reopened.read(cx).has_source_caret_at(1));
        s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
        fs::rename(root.join("left/A.md"), root.join("renamed.md")).unwrap();
        s.retarget_moved_note(1, "renamed.md".into(), w, cx)
            .unwrap();
        s.travel_history(false, w, cx);
    });

    f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));

    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[s.active].path, Path::new("renamed.md"));
            s.install_vault(Vault::open(root.clone()).unwrap(), w, cx);
            assert!(!s.history.available(false) && !s.history.available(true));
        })
        .unwrap();
}

#[cfg(unix)]
#[gpui::test]
fn history_missing_and_redirected_entries_preserve_current_tab(cx: &mut TestAppContext) {
    for redirected in [false, true] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
                s.close_index(0, w, cx);
                fs::rename(root.join("left"), root.join("other")).unwrap();
                if redirected {
                    std::os::unix::fs::symlink(root.join("right"), root.join("left")).unwrap();
                }
                s.travel_history(false, w, cx);
                assert_eq!(s.tabs.len(), 1);
                assert_eq!(s.tabs[s.active].path, Path::new("right/A.md"));
                assert!(s.status.starts_with("History:"));
                assert!(!s.history.available(true));
            })
            .unwrap();
    }
}

#[gpui::test]
fn ia_superseded_heading_is_not_a_back_destination(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = "# Original\n# First\n# Final\n";
    fs::write(f.dir.path().join("vault/left/A.md"), source).unwrap();
    let (a,b,editor) = f.view.update(cx, |s,w,cx| {
        s.navigate(s.document("left/A.md".into()), w,cx).unwrap();
        let editor=s.tabs[0].editor().unwrap().clone();
        s.follow_local_link("#First",true,w,cx).unwrap();
        let a=JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
        assert_eq!(a.status(), JumpStatus::AwaitingLayout);
        s.follow_local_link("#Final",false,w,cx).unwrap();
        let b=JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
        (a,b,editor)
    }).unwrap();
    f.frames(cx,&b);
    assert_eq!(a.status(),JumpStatus::Cancelled);
    assert_eq!(b.status(),JumpStatus::Visible);
    let back=f.view.update(cx, |s,w,cx| {
        s.travel_history(false,w,cx);
        JumpReceipt(s.navigation.as_ref().unwrap().result.clone())
    }).unwrap();
    f.frames(cx,&back);
    assert_eq!(back.status(),JumpStatus::Visible);
    f.view.update(cx, |s,_,cx|{
        let e=editor.read(cx);
        eprintln!("first={:?}, final={:?}, back={:?}, back_offset={}, initial_offset=0, cancelled_offset={}, completed_offset={}, tabs={}, generation={}",a.status(),b.status(),back.status(),e.cursor(),source.find("# First").unwrap(),source.find("# Final").unwrap(),s.tabs.len(),s.tabs[0].generation);
        assert_eq!(e.committed_text(),source);
        assert!(e.has_source_caret_at(0),"Back should return to the last completed location");
    }).unwrap();
}

#[gpui::test]
fn ia_cancelled_heading_keeps_forward_branch(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);
    let source="# Original\n# Second\n";
    fs::write(f.dir.path().join("vault/left/A.md"),source).unwrap();
    let back=f.view.update(cx, |s,w,cx| {
        s.navigate(s.document("left/A.md".into()),w,cx).unwrap();
        s.navigate(s.document("right/A.md".into()),w,cx).unwrap();
        s.travel_history(false,w,cx);
        JumpReceipt(s.navigation.as_ref().unwrap().result.clone())
    }).unwrap();
    f.frames(cx,&back);
    assert_eq!(back.status(), JumpStatus::Visible);
    let cancelled=f.view.update(cx, |s,w,cx| {
        assert!(s.history.available(true));
        s.follow_local_link("#Second",true,w,cx).unwrap();
        let receipt=JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
        assert_eq!(receipt.status(),JumpStatus::AwaitingLayout);
        let editor=s.tabs[s.active].editor().unwrap().clone();
        editor.update(cx, |e,cx| e.place_source_caret(0,cx));
        receipt
    }).unwrap();
    f.frames(cx,&cancelled);
    f.view.update(cx, |s,w,cx|{
        assert_eq!(cancelled.status(),JumpStatus::Cancelled);
        s.travel_history(true,w,cx);
        eprintln!("cancelled={:?}, forward_active={}, expected=right/A.md",cancelled.status(),s.tabs[s.active].path.display());
        assert_eq!(s.tabs[s.active].path,Path::new("right/A.md"));
    }).unwrap();
}

#[gpui::test]
fn traversal_stacks_change_only_for_the_visible_owner(cx: &mut TestAppContext) {
    for forward in [false, true] {
        let f = Fixture::new(cx);
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
            })
            .unwrap();
        if forward {
            f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));
        }
        let interrupted = f
            .view
            .update(cx, |s, w, cx| {
                s.travel_history(forward, w, cx);
                let receipt = JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
                assert!(s.history.available(forward) && !s.history.available(!forward));
                w.focus(&s.focus, cx);
                receipt
            })
            .unwrap();
        f.frames(cx, &interrupted);
        assert_eq!(interrupted.status(), JumpStatus::Cancelled);
        f.visible(cx, |s, w, cx| {
            assert!(s.history.available(forward) && !s.history.available(!forward));
            assert!(s.navigate(s.document("absent.md".into()), w, cx).is_err());
            let mut last = None;
            for _ in 0..8 {
                s.travel_history(forward, w, cx);
                if let Some(old) = last.take() {
                    assert_eq!(JumpReceipt::status(&old), JumpStatus::Cancelled);
                }
                last = Some(JumpReceipt(s.navigation.as_ref().unwrap().result.clone()));
                assert!(s.history.available(forward) && !s.history.available(!forward));
            }
        });
        f.view
            .update(cx, |s, _, _| {
                assert!(!s.history.available(forward) && s.history.available(!forward));
                assert!(s.navigation.is_none());
            })
            .unwrap();
        f.visible(cx, |s, w, cx| s.travel_history(!forward, w, cx));
        f.view
            .update(cx, |s, _, _| {
                assert!(s.history.available(forward) && !s.history.available(!forward));
                assert_eq!(
                    s.tabs[s.active].path,
                    Path::new(if forward { "left/A.md" } else { "right/A.md" })
                );
            })
            .unwrap();
    }
}

#[gpui::test]
fn independent_manual_home_owns_departure_after_cancel(cx: &mut TestAppContext) {
    // All three cases use the same editor, revision, line and destination note.
    // The control departs one byte past the cancelled target; Home deliberately
    // returns to its exact byte in the third case.
    for (interrupt, use_home) in [(false,true), (true,false), (true,true)] {
        let f=Fixture::new(cx);
        let source="# A\n# Middle\n# End";
        let target=source.find("# Middle").unwrap();
        fs::write(f.dir.path().join("vault/left/A.md"),source).unwrap();
        let receipt=f.view.update(cx, |s,w,cx| {
            s.navigate(s.document("left/A.md".into()),w,cx).unwrap();
            let receipt=if interrupt {
                s.follow_local_link("#Middle",true,w,cx).unwrap();
                let receipt=JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
                assert_eq!(receipt.status(),JumpStatus::AwaitingLayout);
                Some(receipt)
            } else {None};
            let ed=s.tabs[s.active].editor().unwrap().clone();
            ed.update(cx,|e,cx|{assert!(e.place_source_caret(target+1,cx));});
            receipt
        }).unwrap();
        if let Some(receipt)=receipt {
            f.frames(cx,&receipt);
            assert_eq!(receipt.status(),JumpStatus::Cancelled);
        }
        let expected=if use_home {target} else {target+1};
        if use_home {
            f.view.update(cx,|_,w,cx|w.dispatch_action(Box::new(zorite_editor::Home),cx)).unwrap();
        }
        f.view.update(cx,|s,w,cx|{
            let editor=s.tabs[s.active].editor().unwrap().read(cx);
            assert!(editor.has_source_caret_at(expected));
            s.navigate(s.document("right/A.md".into()),w,cx).unwrap();
        }).unwrap();
        f.visible(cx,|s,w,cx|s.travel_history(false,w,cx));
        f.view.update(cx,|s,_,cx|{
            assert_eq!(s.tabs[s.active].path,Path::new("left/A.md"));
            let e=s.tabs[s.active].editor().unwrap().read(cx);
            assert_eq!(e.committed_text(),source);
            eprintln!("interrupt={interrupt}, home={use_home}, departure={expected}, visible_back={}, dirty_generation={}",e.cursor(),s.tabs[s.active].generation);
            assert!(e.has_source_caret_at(expected),"Back must restore the deliberate departure caret");
        }).unwrap();
    }
}

#[gpui::test]
fn independent_travel_bound_and_visible_once(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);
    f.view.update(cx,|s,w,cx|{
        for i in 0..151 {
            let path=if i%2==0 {"left/A.md"} else {"right/A.md"};
            s.navigate(s.document(path.into()),w,cx).unwrap();
        }
    }).unwrap();
    for forward in [false,true] {
        for _ in 0..128 {
            f.visible(cx,|s,w,cx|{assert!(s.history.available(forward)); s.travel_history(forward,w,cx)});
            cx.update_window(f.view.into(),|_,w,cx|{w.refresh();w.draw(cx).clear(cx)}).unwrap();
        }
        f.view.update(cx,|s,_,_|assert!(!s.history.available(forward))).unwrap();
        eprintln!("direction_forward={forward}, completed=128, exhausted=true");
    }
}

#[gpui::test]
fn independent_end_home_gestures_after_cancel(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);
    let source="# A\n# Middle\n# End";
    fs::write(f.dir.path().join("vault/left/A.md"),source).unwrap();
    cx.update(zorite_editor::bind_keys);
    f.view.update(cx,|s,w,cx|{s.navigate(s.document("left/A.md".into()),w,cx).unwrap();}).unwrap();
    cx.update_window(f.view.into(),|_,w,cx|{w.refresh();w.draw(cx).clear(cx)}).unwrap();
    let pending=f.view.update(cx,|s,w,cx|{
        s.follow_local_link("#Middle",true,w,cx).unwrap();
        let pending=JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
        assert_eq!(pending.status(),JumpStatus::AwaitingLayout);
        let editor=s.tabs[s.active].editor().unwrap().clone();
        editor.update(cx,|e,cx| assert!(e.place_source_caret(5,cx)));
        pending
    }).unwrap();
    f.frames(cx,&pending);
    assert_eq!(pending.status(),JumpStatus::Cancelled);
    cx.simulate_keystrokes(f.view.into(), "end");
    f.view.update(cx,|s,_,cx| assert_eq!(s.tabs[s.active].editor().unwrap().read(cx).cursor(),12)).unwrap();
    cx.simulate_keystrokes(f.view.into(), "home");
    f.view.update(cx,|s,w,cx|{
        let at=s.tabs[s.active].editor().unwrap().read(cx).cursor();
        assert_eq!(at,4);
        s.navigate(s.document("right/A.md".into()),w,cx).unwrap();
    }).unwrap();
    f.visible(cx,|s,w,cx|s.travel_history(false,w,cx));
    f.view.update(cx,|s,_,cx|{
        let ed=s.tabs[s.active].editor().unwrap().read(cx);
        eprintln!("native editor actions: heading=4 End=12 terminal={:?} Home=4 followed_by_document_switch_and_visible_Back={} generation={}",pending.status(),ed.cursor(),s.tabs[s.active].generation);
        assert!(ed.has_source_caret_at(4));
    }).unwrap();
}

#[gpui::test]
fn returning_before_paint_revokes_only_the_superseded_placement(cx: &mut TestAppContext) {
    for deliberate_move in [false, true] {
        let f = Fixture::new(cx);
        let source = "# A\n# Middle\n# Final";
        fs::write(f.dir.path().join("vault/left/A.md"), source).unwrap();
        let pending = f.view.update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
            s.follow_local_link("#Middle", true, w, cx).unwrap();
            let receipt = JumpReceipt(s.navigation.as_ref().unwrap().result.clone());
            assert_eq!(receipt.status(), JumpStatus::AwaitingLayout);
            if deliberate_move {
                let editor = s.tabs[s.active].editor().unwrap().clone();
                editor.update(cx, |e, cx| {
                    e.set_cursor(5, cx);
                    e.set_cursor(4, cx);
                });
            } else {
                // Losing focus cancels the receipt without taking over the caret.
                w.focus(&s.focus, cx);
            }
            receipt
        }).unwrap();
        f.frames(cx, &pending);
        assert_eq!(pending.status(), JumpStatus::Cancelled);
        f.visible(cx, |s, w, cx| s.follow_local_link("#Final", true, w, cx).unwrap());
        f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));
        f.view.update(cx, |s, _, cx| {
            let tab = &s.tabs[s.active];
            let editor = tab.editor().unwrap().read(cx);
            assert!(editor.has_source_caret_at(if deliberate_move { 4 } else { 0 }));
            assert_eq!(editor.committed_text(), source);
            assert_eq!(tab.generation, 0);
            assert!(tab.dirty.is_none() && tab.slot.is_none());
            assert!(s.history.available(true));
        }).unwrap();
    }
}

#[gpui::test]
fn workspace_close_decisions_are_single_use_and_never_waive_note_protection(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let path = f.dir.path().join("config/profile/session.json");
    let editor = f.view.update(cx, |s, w, cx| {
        s.navigate(s.document("left/A.md".into()), w, cx).unwrap();
        fs::write(&path, b"external").unwrap();
        assert!(!s.request_close(w, cx));
        assert!(!s.request_close(w, cx));
        s.tabs[0].editor().unwrap().clone()
    }).unwrap();
    for answer in ["Keep open", "Retry", "Close without saving workspace"] {
        assert!(cx.has_pending_prompt());
        if answer.starts_with("Close") {
            f.view.update(cx, |s, w, cx| {
                s.navigate(s.document("right/A.md".into()), w, cx).unwrap();
            }).unwrap();
        }
        cx.simulate_prompt_answer(answer);
        cx.run_until_parked();
        assert!(!cx.has_pending_prompt());
        assert_eq!(fs::read(&path).unwrap(), b"external");
        f.view.update(cx, |s, w, cx| {
            assert!(!s.close_prompt);
            assert!(!s.publisher.saved());
            s.status = "Unrelated note status".into();
            assert!(s.publisher.warning().is_some());
            if !answer.starts_with("Close") {
                assert!(!s.request_close(w, cx));
            }
        }).unwrap();
    }
    let note = f.dir.path().join("vault/left/A.md");
    fs::write(&note, "another writer").unwrap();
    editor.update(cx, |e, cx| e.replace_range(0..0, "dirty ", cx));
    cx.run_until_parked();
    f.view.update(cx, |s, w, cx| {
        assert!(s.tabs[0].dirty.is_some());
        assert!(!s.request_close(w, cx));
        assert!(s.tabs[0].dirty.is_some());
        assert!(s.tabs[0].slot.is_some());
        assert_eq!(s.active, 0);
    }).unwrap();
    assert!(!cx.has_pending_prompt());
    assert_eq!(fs::read(&note).unwrap(), b"another writer");
    assert_eq!(fs::read(&path).unwrap(), b"external");
}

#[gpui::test]
fn explorer_intent_is_bound_to_catalog_mount_and_user_toggles(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let a = f.dir.path().join("vault");
    let b = f.dir.path().join("other");
    for root in [&a, &b] {
        fs::create_dir_all(root.join("left/child")).unwrap();
        fs::write(root.join("left/child/hidden.md"), b"never open").unwrap();
    }
    let parent = Path::new("left");
    let child = Path::new("left/child");
    let mut scan = nxmd::catalog::Snapshot::default();
    let vault = Vault::open(&a).unwrap();
    for dir in [Path::new(""), parent, child] {
        scan.directories
            .insert(dir.into(), vault.entries(dir).unwrap().into());
    }
    f.view
        .update(cx, |s, w, cx| {
            let root = &vault.root;
            let key = vault.explorer_identity().unwrap();
            let session_path = s.portable.session_path();
            assert_eq!(s.publisher.expansion(root, &key), None);
            s.toggle_directory(s.vault_id, parent);
            s.toggle_directory(s.vault_id, child);
            s.toggle_directory(s.vault_id, parent);
            assert!(s.expanded.contains(child) && !s.expanded.contains(parent));
            assert!(
                s.entries
                    .iter()
                    .all(|(entry, _)| !entry.path.starts_with(child))
            );
            assert_eq!(
                s.publisher.expansion(root, &key).unwrap(),
                &[child.to_owned()]
            );
            let stale = s.vault_id;
            s.install_vault(Vault::open(&b).unwrap(), w, cx);
            s.persist();
            scan.ready = true;
            s.restore_folders(stale, &scan);
            s.toggle_directory(stale, parent);
            assert!(s.expanded.is_empty());
            let other = s.vault.as_ref().unwrap();
            assert_eq!(
                s.publisher
                    .expansion(&other.root, &other.explorer_identity().unwrap()),
                None
            );
            s.toggle_directory(s.vault_id, parent);
            s.toggle_directory(s.vault_id, parent);
            let other = s.vault.as_ref().unwrap();
            assert_eq!(
                s.publisher
                    .expansion(&other.root, &other.explorer_identity().unwrap())
                    .unwrap()
                    .len(),
                0
            );
            s.install_vault(vault.clone(), w, cx);
            s.persist();
            scan.ready = false;
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.is_empty());
            s.toggle_directory(s.vault_id, parent);
            scan.ready = true;
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.contains(parent) && s.expanded.contains(child));
            s.toggle_directory(s.vault_id, child);
            s.restore_folders(s.vault_id, &scan);
            assert!(!s.expanded.contains(child));
            s.install_vault(vault.clone(), w, cx);
            s.persist();
            s.toggle_directory(s.vault_id, parent);
            s.toggle_directory(s.vault_id, parent);
            s.restore_folders(stale, &scan);
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.is_empty());
            assert_eq!(s.publisher.expansion(root, &key).unwrap().len(), 0);
            assert!(s.tabs.is_empty() && s.pending.is_empty());
            assert!(Session::load(&session_path).unwrap().tabs.is_empty());
            assert_eq!(
                fs::read(a.join("left/child/hidden.md")).unwrap(),
                b"never open"
            );
            assert_eq!(fs::read_dir(s.portable.recovery_root()).unwrap().count(), 0);
        })
        .unwrap();
}

#[gpui::test]
fn explorer_unreadable_is_not_missing_and_replacement_has_no_authority(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let path = f.dir.path().join("vault");
    let left = Path::new("left");
    let vault = Vault::open(&path).unwrap();
    let key = vault.explorer_identity().unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.toggle_directory(s.vault_id, left);
            s.install_vault(vault.clone(), w, cx);
            let mut scan = nxmd::catalog::Snapshot::default();
            scan.directories.insert(PathBuf::new(), Default::default());
            s.catalog = None;
            fs::rename(path.join(left), f.dir.path().join("away")).unwrap();
            let check = |s: &Workspace| {
                assert_eq!(
                    s.publisher.expansion(&vault.root, &key).unwrap(),
                    &[left.to_owned()]
                )
            };
            s.restore_folders(s.vault_id, &scan);
            check(s);
            scan.ready = true;
            scan.unreadable.insert(left.into());
            s.restore_folders(s.vault_id, &scan);
            check(s);
            scan.unreadable.clear();
            scan.error = Some("failed scan".into());
            s.restore_folders(s.vault_id, &scan);
            check(s);
            scan.error = None;
            s.restore_folders(s.vault_id, &scan);
            assert_eq!(s.publisher.expansion(&vault.root, &key).unwrap().len(), 0);
            fs::rename(f.dir.path().join("away"), path.join(left)).unwrap();
            s.toggle_directory(s.vault_id, left);
            let original = f.dir.path().join("moved");
            // Release OS directory subscriptions before the fixture rename.
            s.catalog = None;
            fs::rename(&path, &original).unwrap();
            fs::create_dir_all(path.join(left)).unwrap();
            scan.directories.insert(left.into(), Default::default());
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.is_empty());
            check(s);
            s.install_vault(Vault::open(&path).unwrap(), w, cx);
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.is_empty());
            s.install_vault(Vault::open(&original).unwrap(), w, cx);
            s.restore_folders(s.vault_id, &scan);
            assert!(s.expanded.is_empty());
            assert!(s.tabs.is_empty());
        })
        .unwrap();
}

#[gpui::test]
fn rapid_catalog_replacement_keeps_returning_tab_and_draft_authoritative(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let a = Vault::open(f.dir.path().join("vault")).unwrap();
    let b = f.dir.path().join("other");
    let path = Path::new("left/A.md");
    let bytes = fs::read(a.root.join(path)).unwrap();
    fs::create_dir_all(b.join("left")).unwrap();
    fs::write(b.join(path), b"other").unwrap();
    let editor = f
        .view
        .update(cx, |s, w, cx| {
            s.navigate(s.document(path.into()), w, cx).unwrap();
            let old = s.tabs[0].editor().unwrap().clone();
            let stale = s.document(path.into());
            s.toggle_directory(s.vault_id, Path::new("left"));
            for _ in 0..5 {
                for next in [Vault::open(&b).unwrap(), a.clone()] {
                    s.install_vault(next, w, cx);
                    s.refresh();
                    s.persist();
                    assert!(s.tabs.is_empty());
                }
            }
            assert!(s.navigate(stale, w, cx).is_err());
            s.navigate(s.document(path.into()), w, cx).unwrap();
            let editor = s.tabs[0].editor().unwrap().clone();
            assert_ne!(editor, old);
            editor.update(cx, |e, cx| e.replace_range(0..0, "local ", cx));
            editor
        })
        .unwrap();
    f.view
        .update(cx, |s, _, cx| {
            s.checkpoint_now(0, cx).unwrap();
            let slot = fs::read_dir(s.recovery_root())
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|d| d.join("draft.json").is_file())
                .unwrap();
            let before = fs::read(slot.join("draft.json")).unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while !s.catalog.as_ref().unwrap().snapshot().ready {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
            s.poll_images(cx);
            assert!(s.expanded.contains(Path::new("left")));
            assert_eq!(s.tabs.len(), 1);
            assert_eq!(s.tabs[s.active].editor(), Some(&editor));
            assert_eq!(s.tabs[0].generation, 1);
            assert!(editor.read(cx).text().starts_with("local one"));
            assert_eq!(fs::read(slot.join("draft.json")).unwrap(), before);
            assert!(slot.join("lease").is_file());
            assert!(
                nxmd::recovery::discover(&s.recovery_root())
                    .unwrap()
                    .0
                    .is_empty()
            );
            let published = Session::load(&s.portable.session_path()).unwrap();
            assert_eq!(published.vault, Some(a.root.clone()));
            assert_eq!(published.tabs, [path]);
            assert_eq!(published.active, 0);
            assert_eq!(fs::read(a.root.join(path)).unwrap(), bytes);
            assert_eq!(fs::read(b.join(path)).unwrap(), b"other");
        })
        .unwrap();
}

#[path = "caret_tests.rs"]
mod caret_tests;

#[path = "retirement_tests.rs"]
mod retirement_tests;

#[gpui::test]
fn explicit_browser_handoff_uses_test_platform(cx: &mut TestAppContext) {
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        super::super::bind_workspace_keys(cx);
    });
    let f = Fixture::new(cx);
    let note = concat!(
        "`https://no.test` [bad](file:///C:/test.md)\r\n",
        "~~~md\r\nhttps://tilde.test\r\n~~~\r\n",
        "````md\r\n```\r\nhttps://nested.test\r\n````\r\n",
        "[open](https://example.test/東京_(1))\r\nSee http://reader.test/guide."
    );
    let p = f.dir.path().join("vault/one.md");
    fs::write(&p, note).unwrap();
    let editor = f.view.update(cx, |s,w,cx| {
        s.navigate(s.document("one.md".into()), w, cx).unwrap();
        s.tabs[s.active].editor().unwrap().clone()
    }).unwrap();
    let draw = |cx: &mut TestAppContext| {
        cx.update_window(f.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        }).unwrap();
    };
    for word in ["no.test", "bad", "tilde.test", "nested.test", "open"] {
        assert!(cx.opened_url().is_none(), "{:?}", cx.opened_url());
        f.view.update(cx, |_,_,cx| {
            editor.update(cx, |e,cx| e.set_cursor(note.find(word).unwrap(), cx));
        }).unwrap();
        draw(cx);
        cx.simulate_keystrokes(f.view.into(), "ctrl-enter");
        cx.run_until_parked();
    }
    let keyboard_url = "https://example.test/%E6%9D%B1%E4%BA%AC_(1)";
    assert_eq!(cx.opened_url().as_deref(), Some(keyboard_url));

    // The test platform records URL dispatch without launching a browser.
    for control in [false, true] {
        draw(cx);
        let hit = f.view.update(cx, |_,_,cx| {
            editor.read(cx).bounds_for_offset(note.find("reader").unwrap()).unwrap().center()
        }).unwrap();
        gpui::VisualTestContext::from_window(f.view.into(), cx)
            .simulate_click(hit, Modifiers { control, ..Default::default() });
        cx.run_until_parked();
        let expected = if control { "http://reader.test/guide" } else { keyboard_url };
        assert_eq!(cx.opened_url().as_deref(), Some(expected));
    }
    f.view.update(cx, |s,_,cx| {
        assert_eq!(s.tabs.len(), 1);
        assert!(s.tabs[s.active].dirty.is_none());
        assert_eq!(s.tabs[s.active].editor(), Some(&editor));
        assert_eq!(editor.read(cx).text(), note);
    }).unwrap();
    assert_eq!(fs::read(&p).unwrap(), note.as_bytes());
}
#[path = "media_tests.rs"]
mod media_tests;

//! Drive GPUI dispatch, capture the same session that startup reads and
//! check the live entity independently from the selected position.
use super::*;
use core::prelude::v1::test;
use gpui::{AppContext as _, EntityInputHandler as _};
use std::fs;

struct Fixture {
    dir: tempfile::TempDir,
    view: WindowHandle<Workspace>,
}

impl Fixture {
    fn new(cx: &mut TestAppContext, n: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("vault");
        fs::create_dir(&root).unwrap();
        let profile = Rc::new(nxmd::portable::Portable::acquire(dir.path().join("data")).unwrap());
        profile.prepare().unwrap();
        let paths = (0..n)
            .map(|i| {
                let p = PathBuf::from(format!("{i}.md"));
                fs::write(
                    root.join(&p),
                    format!("{} · 東京\r\n{}", i, "more\r\n".repeat(90)),
                )
                .unwrap();
                p
            })
            .collect::<Vec<_>>();
        cx.update(|cx| {
            crate::theme::GRAPHITE.install(cx);
            zorite_editor::bind_keys(cx);
            bind_workspace_keys(cx);
        });
        let view = cx.open_window(size(px(1100.), px(670.)), |w, cx| {
            let session = Session {
                vault: Some(root.clone()),
                tabs: paths,
                sidebar_width: 256.,
                sidebar_visible: true,
                ..Default::default()
            };
            Workspace::from_session(w, cx, session, Some(Vault::open(&root).unwrap()), profile)
        });
        let f = Self { dir, view };
        f.draw(cx);
        f
    }
    fn draw(&self, cx: &mut TestAppContext) {
        cx.update_window(self.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
    }
    fn keys(&self, cx: &mut TestAppContext, keys: &str) {
        cx.simulate_keystrokes(self.view.into(), keys);
        self.draw(cx);
    }
    fn dispatch(&self, cx: &mut TestAppContext, event: impl InputEvent) {
        cx.update_window(self.view.into(), |_, w, cx| {
            w.dispatch_event(event.to_platform_input(), cx)
        })
        .unwrap();
        self.draw(cx);
    }
    fn down(&self, cx: &mut TestAppContext, x: f32, button: MouseButton) {
        self.dispatch(
            cx,
            MouseDownEvent {
                button,
                position: point(px(x), px(22.)),
                click_count: 1,
                ..Default::default()
            },
        );
    }
    fn up(&self, cx: &mut TestAppContext, x: f32, button: MouseButton) {
        self.dispatch(
            cx,
            MouseUpEvent {
                button,
                position: point(px(x), px(22.)),
                click_count: 1,
                ..Default::default()
            },
        );
    }
    fn click(&self, cx: &mut TestAppContext, x: f32, button: MouseButton) {
        self.down(cx, x, button);
        self.up(cx, x, button);
    }
    fn drag(&self, cx: &mut TestAppContext, x: f32) {
        self.dispatch(
            cx,
            MouseMoveEvent {
                pressed_button: Some(MouseButton::Left),
                position: point(px(x), px(22.)),
                ..Default::default()
            },
        );
    }
    fn state(&self, cx: &mut TestAppContext, order: &[usize], active: usize) {
        self.view
            .update(cx, |s, _, _| {
                let paths = order
                    .iter()
                    .map(|n| PathBuf::from(format!("{n}.md")))
                    .collect::<Vec<_>>();
                assert_eq!(
                    s.tabs.iter().map(|t| t.path.clone()).collect::<Vec<_>>(),
                    paths
                );
                assert_eq!(s.active, active);
                let session = Session::load(&s.portable.session_path()).unwrap();
                assert_eq!(session.tabs, paths);
                assert_eq!(session.active, active);
            })
            .unwrap();
    }
}

#[gpui::test]
fn pointer_reorder_keeps_live_state_and_cancels(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 3);
    f.keys(cx, "x shift-left");
    let (editor, selection) = f
        .view
        .update(cx, |s, _, cx| {
            let e = s.tabs[0].editor().unwrap().clone();
            assert_eq!(s.strip.scroll.bounds().left(), px(303.));
            assert!(s.tabs[0].dirty.is_some());
            assert!(!s.history.available(false));
            s.document_scroll.set_offset(point(px(0.), px(-125.)));
            (e.clone(), e.read(cx).selection_generation())
        })
        .unwrap();
    f.down(cx, 355., MouseButton::Left);
    f.drag(cx, 358.);
    f.view
        .update(cx, |s, _, _| {
            assert!(!s.strip.press.as_ref().unwrap().dragging)
        })
        .unwrap();
    f.drag(cx, 790.);
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.strip.press.as_ref().unwrap().slot, Some(3))
        })
        .unwrap();
    f.keys(cx, "escape");
    f.up(cx, 790., MouseButton::Left);
    f.view
        .update(cx, |s, _, _| assert_eq!(s.active, 0))
        .unwrap();
    f.down(cx, 355., MouseButton::Left);
    f.drag(cx, 790.);
    f.up(cx, 790., MouseButton::Left);
    f.state(cx, &[1, 2, 0], 2);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[2].editor(), Some(&editor));
            assert!(s.tabs[2].dirty.is_some());
            assert_eq!(s.tabs[2].generation, 1);
            assert!(editor.read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(editor.read(cx).selection_generation(), selection);
            assert_eq!(s.document_scroll.offset().y, px(-125.));
            assert!(!s.history.available(false));
        })
        .unwrap();
    f.keys(cx, "r");
    f.view
        .update(cx, |_, _, cx| {
            assert!(editor.read(cx).committed_text().starts_with("r0 · 東京"))
        })
        .unwrap();
    f.keys(cx, "ctrl-z ctrl-z");
    f.view
        .update(cx, |_, _, cx| {
            assert!(editor.read(cx).committed_text().starts_with("0 · 東京"))
        })
        .unwrap();
    f.down(cx, 355., MouseButton::Left);
    f.drag(cx, 790.);
    f.up(cx, 790., MouseButton::Left);
    f.state(cx, &[2, 0, 1], 1);
}

#[gpui::test]
fn mouse_close_middle_and_keyboard_reopen_respect_identities(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 3);
    f.click(cx, 550., MouseButton::Left);
    f.state(cx, &[0, 1, 2], 1);
    let stale = f.view.update(cx, |s, _, _| s.tabs[0].id).unwrap();
    f.click(cx, 464., MouseButton::Left);
    f.state(cx, &[1, 2], 0);
    f.keys(cx, "ctrl-shift-t");
    f.state(cx, &[0, 1, 2], 0);
    f.view
        .update(cx, |s, w, cx| {
            assert_ne!(s.tabs[0].id, stale);
            s.tab_menu_action(stale, 0, w, cx);
        })
        .unwrap();
    f.state(cx, &[0, 1, 2], 0);
    f.click(cx, 550., MouseButton::Middle);
    f.state(cx, &[0, 2], 0);
    fs::remove_file(f.dir.path().join("vault/1.md")).unwrap();
    f.keys(cx, "ctrl-shift-t");
    f.view
        .update(cx, |s, _, _| {
            assert!(s.status.contains("Cannot reopen 1.md"))
        })
        .unwrap();
    f.state(cx, &[0, 2], 0);
    f.keys(cx, "ctrl-w");
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.strip.closed.len(), 1);
            s.install_vault(Vault::open(f.dir.path().join("vault")).unwrap(), w, cx);
            s.reopen_tab(w, cx);
            assert!(s.strip.closed.is_empty() && s.tabs.is_empty());
        })
        .unwrap();
}

#[gpui::test]
fn menu_isolates_keys_restores_focus_and_checks_every_dirty_target(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 3);
    f.keys(cx, "ctrl-tab x ctrl-tab y ctrl-tab");
    f.state(cx, &[0, 1, 2], 0);
    fs::write(f.dir.path().join("vault/2.md"), "External").unwrap();
    f.keys(cx, "alt-shift-t");
    f.view
        .update(cx, |s, _, _| assert!(s.menu.is_some()))
        .unwrap();
    f.keys(cx, "ctrl-w q down enter");
    f.state(cx, &[0, 1, 2], 0);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.menu.is_none());
            let e = s.tabs[0].editor().unwrap().read(cx);
            assert!(e.focus_handle(cx).is_focused(w));
            assert!(e.committed_text().starts_with("0 · 東京"));
            assert!(s.status.starts_with("2.md"), "{}", s.status);
            assert!(s.tabs[1].dirty.is_none());
            assert!(s.tabs[2].dirty.is_some() && s.tabs[2].issue.is_some());
            assert!(s.publisher.saved());
            assert_eq!(s.save_label(), "Note saved");
            assert!(s.strip.closed.is_empty());
            // The live editor still owns its lease. Discovery must skip it.
            assert!(
                nxmd::recovery::discover(&s.recovery_root())
                    .unwrap()
                    .0
                    .is_empty()
            );
            let drafts = fs::read_dir(s.recovery_root())
                .unwrap()
                .map(|d| d.unwrap().path().join("draft.json"))
                .filter(|p| p.exists())
                .collect::<Vec<_>>();
            assert_eq!(drafts.len(), 1);
            let record: serde_json::Value =
                serde_json::from_slice(&fs::read(&drafts[0]).unwrap()).unwrap();
            assert_eq!(record["draft"]["note"], "2.md");
            let text = s.tabs[2].editor().unwrap().read(cx).committed_text();
            assert!(text.starts_with("y2 · 東京"));
            assert_eq!(record["draft"]["text"], text);
            assert_eq!(
                record["text_sha256"],
                nxmd::recovery::fingerprint(text.as_bytes())
            );
        })
        .unwrap();
    assert_eq!(
        fs::read(f.dir.path().join("vault/2.md")).unwrap(),
        b"External"
    );
    assert!(
        fs::read_to_string(f.dir.path().join("vault/1.md"))
            .unwrap()
            .starts_with("x1 · 東京")
    );
    f.keys(cx, "ctrl-f alt-shift-t escape");
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.menu.is_none());
            assert!(
                s.find
                    .as_ref()
                    .unwrap()
                    .field
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w)
            );
        })
        .unwrap();
}

#[gpui::test]
fn menu_closes_right_then_others_and_skips_disabled_items(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 4);
    f.click(cx, 550., MouseButton::Right);
    f.keys(cx, "tab tab enter");
    f.state(cx, &[0, 1], 0);
    f.keys(cx, "ctrl-shift-t ctrl-shift-t");
    f.state(cx, &[0, 1, 2, 3], 3);
    f.keys(cx, "alt-shift-t end enter"); // skip disabled Reopen and Move right
    f.state(cx, &[0, 1, 3, 2], 2);
    f.keys(cx, "alt-shift-t home down enter");
    f.state(cx, &[3], 0);
    f.keys(cx, "ctrl-shift-t ctrl-shift-t ctrl-shift-t");
    f.state(cx, &[0, 1, 3, 2], 3);
}

#[gpui::test]
fn overflow_wheel_reveal_edges_and_ime(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 50);
    f.dispatch(
        cx,
        ScrollEvent {
            position: point(px(380.), px(22.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-100.))),
            ..Default::default()
        },
    );
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.strip.scroll.offset().x, px(-100.))
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-tab");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.active, 49);
            assert_eq!(-s.strip.scroll.offset().x, s.strip.scroll.max_offset().x);
            assert!(s.strip.scroll.max_offset().x > px(8000.));
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-pageup ctrl-tab ctrl-tab");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.active, 0);
            assert_eq!(s.tabs[48].path, Path::new("49.md"));
            assert_eq!(s.strip.scroll.offset().x, px(0.));
        })
        .unwrap();
    f.down(cx, 370., MouseButton::Left);
    f.drag(cx, 950.);
    f.view
        .update(cx, |s, _, cx| {
            s.tick_tab_drag(cx);
            assert!(s.strip.scroll.offset().x < px(0.));
            s.cancel_tab_drag(cx);
        })
        .unwrap();
    f.up(cx, 950., MouseButton::Left);
    f.view
        .update(cx, |s, w, cx| {
            s.tabs[0].editor().unwrap().update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "か", Some(1..1), w, cx)
            });
        })
        .unwrap();
    f.keys(cx, "ctrl-tab ctrl-w ctrl-shift-pagedown alt-shift-t");
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.menu.is_none());
            assert_eq!((s.tabs.len(), s.active), (50, 0));
            assert_eq!(s.tabs[0].path, Path::new("0.md"));
            assert!(
                s.tabs[0]
                    .editor()
                    .unwrap()
                    .read(cx)
                    .source_revision()
                    .is_none()
            );
        })
        .unwrap();
}

#[gpui::test]
fn pointer_menu_near_bottom_right_is_clamped_and_dismissible(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 3);
    f.view
        .update(cx, |s, w, cx| {
            s.show_tab_menu(s.tabs[1].id, point(px(1098.), px(669.)), w, cx);
        })
        .unwrap();
    f.draw(cx);
    // Client 1100×670, menu 228×236. Hit the first row at its clamped location.
    f.dispatch(
        cx,
        MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(905.), px(488.)),
            click_count: 1,
            ..Default::default()
        },
    );
    f.dispatch(
        cx,
        MouseUpEvent {
            button: MouseButton::Left,
            position: point(px(905.), px(488.)),
            click_count: 1,
            ..Default::default()
        },
    );
    f.state(cx, &[0, 2], 0);
    f.click(cx, 550., MouseButton::Right);
    f.view
        .update(cx, |s, _, _| assert!(s.menu.is_some()))
        .unwrap();
    f.click(cx, 355., MouseButton::Left);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.menu.is_none());
            assert!(
                s.tabs[0]
                    .editor()
                    .unwrap()
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w)
            );
        })
        .unwrap();
}

#[gpui::test]
fn reopening_after_bulk_veto_uses_only_normal_closures(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 2);
    f.keys(cx, "y ctrl-tab");
    fs::write(f.dir.path().join("vault/0.md"), "External").unwrap();
    f.keys(cx, "alt-shift-t down enter");
    f.state(cx, &[0, 1], 1);
    f.keys(cx, "ctrl-tab");
    f.view
        .update(cx, |s, w, cx| {
            s.keep_close(w, cx);
            assert!(s.strip.closed.is_empty());
            assert_eq!(s.pending.len(), 1);
            assert!(s.pending[0].draft.text.starts_with("y0 · 東京"));
            assert!(s.publisher.saved());
            assert_eq!(s.save_label(), "Note saved");
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-t");
    f.state(cx, &[1], 0);
    assert_eq!(
        fs::read(f.dir.path().join("vault/0.md")).unwrap(),
        b"External"
    );
}

#[gpui::test]
fn live_scroll_image_history_and_restart_after_reorder(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 2);
    let path = f.dir.path().join("vault/drawing.png");
    image::RgbaImage::new(8, 8).save(&path).unwrap();
    let original = fs::read(&path).unwrap();
    let id = f
        .view
        .update(cx, |s, w, cx| {
            s.document_scroll.set_offset(point(px(0.), px(-205.)));
            s.navigate(s.document("drawing.png".into()), w, cx).unwrap();
            assert_eq!(s.document_scroll.offset(), Point::default());
            s.tabs[2].id
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-pageup");
    f.view
        .update(cx, |s, w, _| {
            assert_eq!(s.active, 1);
            assert!(s.focus.is_focused(w));
            assert_eq!(s.tabs[s.active].id, id);
            assert!(s.history.available(false));
            assert!(!s.history.available(true));
        })
        .unwrap();
    f.keys(cx, "ctrl-shift-tab");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.document_scroll.offset().y, px(-205.))
        })
        .unwrap();
    f.keys(cx, "ctrl-tab ctrl-w ctrl-shift-t");
    let owner = f
        .view
        .update(cx, |s, w, cx| {
            assert_eq!(s.active, 1);
            assert_ne!(s.tabs[1].id, id);
            assert_eq!(s.tabs[1].path, Path::new("drawing.png"));
            assert!(s.request_close(w, cx));
            w.remove_window();
            s.portable.clone()
        })
        .unwrap();
    cx.run_until_parked();
    let (session, publisher) = Publisher::load(&owner).unwrap();
    let vault = owner.open_vault(session.vault.as_ref().unwrap()).unwrap();
    let restart = cx.open_window(size(px(680.), px(480.)), |w, cx| {
        Workspace::start(w, cx, session, Some(vault), owner, publisher)
    });
    restart
        .update(cx, |s, w, _| {
            let order = s.tabs.iter().map(|t| t.path.as_path()).collect::<Vec<_>>();
            assert_eq!(
                order,
                [
                    Path::new("0.md"),
                    Path::new("drawing.png"),
                    Path::new("1.md")
                ]
            );
            assert_eq!(s.active, 1);
            assert!(s.focus.is_focused(w));
            assert!(s.strip.closed.is_empty());
        })
        .unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[gpui::test]
fn close_stack_is_bounded_and_invalidated_for_changed_paths(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 40);
    f.keys(cx, "alt-shift-t down enter");
    f.state(cx, &[0], 0);
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.strip.closed.len(), MAX_CLOSED);
            assert_eq!(s.strip.closed.front().unwrap().1, MAX_CLOSED);
            s.forget_closed_below(Path::new("1.md"), Some(Path::new("2.md")));
            assert_eq!(s.strip.closed.len(), MAX_CLOSED - 2);
            assert_eq!(s.strip.closed.back().unwrap().1, 3);
        })
        .unwrap();
}

#[gpui::test]
fn shared_explorer_menu_keeps_pointer_targets_and_does_not_edit_the_note(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 2);
    image::RgbaImage::new(4, 4)
        .save(f.dir.path().join("vault/drawing.png"))
        .unwrap();
    let editor = f
        .view
        .update(cx, |s, w, cx| {
            s.show_explorer_menu("drawing.png".into(), false, point(px(80.), px(149.)), w, cx);
            s.tabs[0].editor().unwrap().clone()
        })
        .unwrap();
    f.draw(cx);
    let at = point(px(120.), px(202.));
    f.dispatch(
        cx,
        MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            click_count: 1,
            ..Default::default()
        },
    );
    f.dispatch(
        cx,
        MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            click_count: 1,
            ..Default::default()
        },
    );
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.menu.is_none());
            assert_eq!(s.tabs[s.active].path, Path::new("drawing.png"));
            assert!(s.tabs[0].dirty.is_none());
            assert!(editor.read(cx).committed_text().starts_with("0 · 東京"));
        })
        .unwrap();
}

#[gpui::test]
fn blank_document_padding_retains_editor_selection_and_accepts_input(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, 1);
    f.keys(cx, "x shift-left");
    let (editor, generation) = f
        .view
        .update(cx, |s, w, cx| {
            let e = s.tabs[0].editor().unwrap().clone();
            let scroll = s.document_scroll.bounds();
            assert_eq!(scroll.origin.y, px(82.));
            w.focus(&s.tree_focus, cx);
            (e.clone(), e.read(cx).selection_generation())
        })
        .unwrap();
    f.draw(cx);
    for position in [point(px(500.), px(111.)), point(px(271.), px(400.))] {
        f.dispatch(
            cx,
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            },
        );
        f.dispatch(
            cx,
            MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            },
        );
        f.view
            .update(cx, |_, w, cx| {
                assert!(editor.read(cx).focus_handle(cx).is_focused(w));
                assert_eq!(editor.read(cx).selection_generation(), generation);
            })
            .unwrap();
    }
    f.keys(cx, "y");
    f.view
        .update(cx, |_, _, cx| {
            assert!(editor.read(cx).text().starts_with("y0"))
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |_, _, cx| {
            assert!(editor.read(cx).text().starts_with("x0"))
        })
        .unwrap();
}

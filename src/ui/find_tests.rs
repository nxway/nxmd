use super::*;
use core::prelude::v1::test;
use gpui::EntityInputHandler;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    view: WindowHandle<Workspace>,
    doc: Entity<EditorState>,
}
impl Fixture {
    fn new(cx: &mut TestAppContext, source: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("vault");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("note.md"), source).unwrap();
        std::fs::write(root.join("other.md"), "elsewhere").unwrap();
        let profile =
            Rc::new(nxmd::portable::Portable::acquire(dir.path().join("portable")).unwrap());
        profile.prepare().unwrap();
        cx.update(|cx| {
            zorite_editor::bind_keys(cx);
            super::super::bind_workspace_keys(cx);
        });
        let view = cx.open_window(size(px(860.), px(420.)), |w, cx| {
            Workspace::from_session(
                w,
                cx,
                Session::default(),
                Some(Vault::open(&root).unwrap()),
                profile,
            )
        });
        let doc = view
            .update(cx, |s, w, cx| {
                let i = s.navigate(s.document("note.md".into()), w, cx).unwrap().tab;
                s.tabs[i].editor().unwrap().clone()
            })
            .unwrap();
        Self {
            _dir: dir,
            root,
            view,
            doc,
        }
    }
    fn draw(&self, cx: &mut TestAppContext) {
        cx.update_window(self.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
    }
    fn keys(&self, cx: &mut TestAppContext, keys: &str) {
        self.draw(cx);
        cx.simulate_keystrokes(self.view.into(), keys);
    }
    fn paste(&self, cx: &mut TestAppContext, text: &str) {
        cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(text.into())));
        self.keys(cx, "ctrl-a ctrl-v");
    }
    fn settled(&self, cx: &mut TestAppContext) -> JumpStatus {
        for _ in 0..12 {
            self.draw(cx);
            let status = self
                .view
                .update(cx, |s, _, _| {
                    s.find.as_ref().unwrap().receipt.as_ref().unwrap().status()
                })
                .unwrap();
            if status != JumpStatus::AwaitingLayout {
                return status;
            }
        }
        panic!("Pending Find reveal did not settle");
    }
}

#[gpui::test]
fn literal_projection_navigation_and_close(cx: &mut TestAppContext) {
    let source = format!(
        "**Straße**\r\n{}\n| key | value |\n| --- | --- |\n| 東京 | STRASSE |\n",
        "ordinary wrapped words ".repeat(110)
    );
    let f = Fixture::new(cx, &source);
    f.keys(cx, "ctrl-f");
    f.paste(cx, "strasse");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    f.keys(cx, "shift-enter");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    let offset = f
        .view
        .update(cx, |s, w, cx| {
            let p = s.find.as_ref().unwrap();
            assert_eq!(p.matches.len(), 2);
            assert_eq!(p.active, Some(1));
            assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
            let active = gpui::Background::from(rgba(0xd8ad5ba8));
            assert!(w.painted_quads().iter().any(|q| q.background == active));
            assert_eq!(s.tabs[s.active].generation, 0);
            s.document_scroll.offset()
        })
        .unwrap();
    f.keys(cx, "escape");
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.find.is_none());
            assert_eq!(s.document_scroll.offset(), offset);
            assert!(f.doc.read(cx).focus_handle(cx).is_focused(w));
            assert!(
                !w.painted_quads()
                    .iter()
                    .any(|q| q.background == gpui::Background::from(rgba(0xd8ad5ba8)))
            );
            assert_eq!(f.doc.read(cx).committed_text(), source);
            assert_eq!(s.tabs[s.active].generation, 0);
        })
        .unwrap();
    assert_eq!(
        std::fs::read(f.root.join("note.md")).unwrap(),
        source.as_bytes()
    );
}

#[gpui::test]
fn hidden_match_and_dirty_revisions(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "start\n| A | B |\n| --- | --- |\n| 1 | 2 |\nend");
    f.keys(cx, "ctrl-f");
    f.paste(cx, "---");
    assert_eq!(f.settled(cx), JumpStatus::Unavailable);
    f.keys(cx, "enter");
    f.keys(cx, "enter");
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.find.as_ref().unwrap().active, Some(0))
        })
        .unwrap();
    f.paste(cx, "draft");
    f.view
        .update(cx, |_, w, cx| {
            f.doc.update(cx, |e, cx| {
                e.focus(w, cx);
                e.replace_range(0..0, "draft ", cx);
            })
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.find.as_ref().unwrap().matches.len(), 1)
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert!(s.find.as_ref().unwrap().matches.is_empty())
        })
        .unwrap();
    f.keys(cx, "ctrl-y");
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(s.find.as_ref().unwrap().matches.len(), 1)
        })
        .unwrap();
    f.view
        .update(cx, |_, w, cx| {
            f.doc.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "仮", None, w, cx)
            })
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.find.as_ref().unwrap().versions.is_none());
            f.doc.update(cx, |e, cx| {
                e.unmark_text(w, cx);
                e.set_text("disk reload", cx);
            });
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert!(s.find.as_ref().unwrap().matches.is_empty())
        })
        .unwrap();
    f.keys(cx, "escape");
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| assert!(s.find.is_none()))
        .unwrap();
}

#[gpui::test]
fn find_lifetimes_and_supersession(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, &"a 東京 line\n".repeat(6800));
    for _ in 0..6 {
        f.keys(cx, "ctrl-f");
        f.paste(cx, "a");
        f.paste(cx, "absent");
        f.paste(cx, "東京");
        cx.run_until_parked();
        f.draw(cx);
        let weak = f
            .view
            .update(cx, |s, _, _| {
                let p = s.find.as_ref().unwrap();
                assert_eq!(p.matches.len(), 6800);
                p.field.downgrade()
            })
            .unwrap();
        f.keys(cx, "ctrl-p");
        cx.run_until_parked();
        assert!(weak.upgrade().is_none());
        f.keys(cx, "escape");
    }
    f.keys(cx, "ctrl-f");
    f.paste(cx, "a");
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("other.md".into()), w, cx).unwrap();
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| assert!(s.find.is_none()))
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.view
        .update(cx, |s, w, cx| {
            s.install_vault(Vault::open(&f.root).unwrap(), w, cx)
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| assert!(s.find.is_none()))
        .unwrap();
}

#[gpui::test]
fn wrapped_and_overflow_anchors_share_the_painted_geometry(cx: &mut TestAppContext) {
    let source = format!(
        "{}EndMarker\r\n<!-- table:grid cols=300,300,300 -->\r\n| left | center | right |\r\n| --- | --- | --- |\r\n| 1 | 2 | **EndMarker** |",
        "wrap word ".repeat(600)
    );
    let f = Fixture::new(cx, &source);
    f.keys(cx, "ctrl-f");
    f.paste(cx, "endmarker");
    for expected in [0, 1, 0] {
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        f.view
            .update(cx, |s, w, _| {
                assert_eq!(s.find.as_ref().unwrap().active, Some(expected));
                let bounds = s.document_scroll.bounds();
                let color = gpui::Background::from(rgba(0xd8ad5ba8));
                assert!(w.painted_quads().iter().any(|q| q.background == color
                    && q.bounds.intersects(&bounds.scale(w.scale_factor()))));
            })
            .unwrap();
        f.keys(cx, "enter");
    }
    f.keys(cx, "escape");
    assert_eq!(
        std::fs::read(f.root.join("note.md")).unwrap(),
        source.as_bytes()
    );
}

#[gpui::test]
fn conflicted_find_uses_live_bytes_and_preserves_the_checkpoint(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "Original\r\n");
    f.view
        .update(cx, |_, _, cx| {
            f.doc
                .update(cx, |e, cx| e.replace_range(0..8, "draft 東京", cx))
        })
        .unwrap();
    let path = f.root.join("note.md");
    std::fs::write(&path, "external bytes").unwrap();
    let generation = f
        .view
        .update(cx, |s, _, cx| {
            assert!(!s.save_tab(s.active, cx));
            s.tabs[s.active].generation
        })
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.paste(cx, "東京");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    f.paste(cx, "external");
    f.draw(cx);
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.find.as_ref().unwrap().matches.is_empty());
            assert_eq!(s.tabs[s.active].generation, generation);
            assert!(s.tabs[s.active].issue.is_some() && s.tabs[s.active].slot.is_some());
            assert_eq!(f.doc.read(cx).committed_text(), "draft 東京\r\n");
        })
        .unwrap();
    f.keys(cx, "escape");
    assert_eq!(std::fs::read(path).unwrap(), b"external bytes");
}
#[gpui::test]
fn mouse_controls_and_move_preserve_live_bytes(cx: &mut TestAppContext) {
    let source = "alpha βeta ALPHA\r\n";
    let f = Fixture::new(cx, source);
    f.keys(cx, "ctrl-f");
    f.paste(cx, "alpha");
    f.draw(cx);
    let buttons = f
        .view
        .update(cx, |_, w, _| {
            let color = Background::from(rgb(crate::design::SURFACE));
            let to_px = |p: ScaledPixels| px(f64::from(p) as f32 / w.scale_factor());
            let mut positions = Vec::new();
            for q in w.painted_quads() {
                let center = q.bounds.center();
                let p = point(to_px(center.x), to_px(center.y));
                if q.background == color
                    && p.x > px(600.)
                    && p.y < px(95.)
                    && (px(15.)..px(40.)).contains(&to_px(q.bounds.size.width))
                {
                    positions.push(p);
                }
            }
            positions.sort_by(|a, b| f32::from(a.x).total_cmp(&f32::from(b.x)));
            positions
        })
        .unwrap();
    assert_eq!(buttons.len(), 3, "button geometry: {buttons:?}");
    let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
    for (button, index) in [(1, 1), (0, 0)] {
        visual.simulate_click(buttons[button], Modifiers::default());
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        f.view
            .update(cx, |s, w, cx| {
                let p = s.find.as_ref().unwrap();
                assert_eq!(p.active, Some(index));
                assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
            })
            .unwrap();
    }
    visual.simulate_click(buttons[2], Modifiers::default());
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.find.is_none());
            assert!(f.doc.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
    // Search-only gestures leave even an empty history empty.
    f.keys(cx, "ctrl-z ctrl-y");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(f.doc.read(cx).committed_text(), source);
            assert_eq!(s.tabs[s.active].generation, 0);
        })
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.paste(cx, "alpha");
    std::fs::rename(f.root.join("note.md"), f.root.join("renamed.md")).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.retarget_moved_note(s.active, "renamed.md".into(), w, cx)
                .unwrap();
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.find.is_none());
            assert_eq!(s.tabs[s.active].editor(), Some(&f.doc));
            assert_eq!(f.doc.read(cx).committed_text(), source);
        })
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.paste(cx, "alpha");
    f.view
        .update(cx, |s, w, cx| s.close_index(s.active, w, cx))
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| assert!(s.find.is_none()))
        .unwrap();
    assert_eq!(
        std::fs::read(f.root.join("renamed.md")).unwrap(),
        source.as_bytes()
    );
}
#[gpui::test]
fn query_preedit_cancel_reload_and_image_tab(cx: &mut TestAppContext) {
    let source = "東京 in prose";
    let f = Fixture::new(cx, source);
    f.keys(cx, "ctrl-p");
    f.view
        .update(cx, |s, _, _| assert!(s.quick_open.is_some()))
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.view
        .update(cx, |s, _, _| assert!(s.quick_open.is_none()))
        .unwrap();
    f.paste(cx, "東京");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    let query = f
        .view
        .update(cx, |s, _, _| s.find.as_ref().unwrap().field.clone())
        .unwrap();
    f.view
        .update(cx, |_, w, cx| {
            query.update(cx, |q, cx| {
                q.replace_and_mark_text_in_range(Some(0..2), "仮", None, w, cx)
            })
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            let p = s.find.as_ref().unwrap();
            assert!(p.matches.is_empty() && p.versions.is_none());
            assert_eq!(f.doc.read(cx).committed_text(), source);
            assert_eq!(s.tabs[s.active].generation, 0);
            query.update(cx, |q, cx| q.unmark_text(w, cx));
        })
        .unwrap();
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    let disk = "Replacement on disk\r\n";
    std::fs::write(f.root.join("note.md"), disk).unwrap();
    f.view.update(cx, |s, w, cx| s.reload_disk(w, cx)).unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, _, cx| {
            let p = s.find.as_ref().unwrap();
            assert!(p.matches.is_empty());
            assert_eq!(
                p.versions.unwrap().0,
                f.doc.read(cx).source_revision().unwrap()
            );
            assert_eq!(f.doc.read(cx).committed_text(), disk);
        })
        .unwrap();
    image::RgbaImage::new(4, 4)
        .save(f.root.join("pic.png"))
        .unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("pic.png".into()), w, cx).unwrap();
        })
        .unwrap();
    f.draw(cx);
    f.keys(cx, "ctrl-f");
    f.view
        .update(cx, |s, _, _| assert!(s.find.is_none()))
        .unwrap();
    assert_eq!(
        std::fs::read(f.root.join("note.md")).unwrap(),
        disk.as_bytes()
    );
}

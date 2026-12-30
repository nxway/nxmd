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
            assert!(!s.history.available(false) && !s.history.available(true));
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
            let color = Background::from(rgb(crate::theme::GRAPHITE.surface));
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

fn ia_bands(f: &Fixture, cx: &mut TestAppContext) -> Vec<(f64, f64, f64, f64)> {
    f.view
        .update(cx, |s, w, _| {
            let color = gpui::Background::from(rgba(0xd8ad5ba8));
            let viewport = s.document_scroll.bounds().scale(w.scale_factor());
            w.painted_quads()
                .iter()
                .filter(|q| q.background == color && q.bounds.intersects(&viewport))
                .map(|q| {
                    (
                        q.bounds.left().into(),
                        q.bounds.top().into(),
                        q.bounds.size.width.into(),
                        q.bounds.size.height.into(),
                    )
                })
                .collect()
        })
        .unwrap()
}
#[gpui::test]
fn ia_horizontal_readability(cx: &mut TestAppContext) {
    let source = "start\n<!-- table:grid cols=300,300,300 -->\n| left | middle | right |\n| --- | --- | --- |\n| one | two | FindAlpha |\n";
    let f = Fixture::new(cx, source);
    f.keys(cx, "ctrl-f");
    f.paste(cx, "FindAlpha");
    let status = f.settled(cx);
    let bands = ia_bands(&f, cx);
    println!("far column status={status:?}, highlight bounds={bands:?}");
    assert_eq!(status, JumpStatus::Visible);
    // Compare with the identical word in the first column. Both fit easily in the viewport.
    f.view
        .update(cx, |_, _, cx| {
            f.doc.update(cx, |e, cx| {
                e.set_text(
                    source.replace("| one | two | FindAlpha |", "| FindAlpha | two | one |"),
                    cx,
                )
            })
        })
        .unwrap();
    f.keys(cx, "enter");
    let near = f.settled(cx);
    let left = ia_bands(&f, cx);
    println!("near column status={near:?}, bounds={left:?}");
    let w = |bs: &Vec<(f64, f64, f64, f64)>| bs.iter().map(|b| b.2).sum::<f64>();
    assert!(
        w(&left) > 20. && w(&bands) >= w(&left) - 1.,
        "a reachable word should be readable after navigation"
    );
}

#[gpui::test]
fn find_projection_status_follows_caret_without_an_edit(cx: &mut TestAppContext) {
    let source = "start\n**Formatted**\nend";
    let f = Fixture::new(cx, source);
    f.keys(cx, "ctrl-f");
    f.paste(cx, "**");
    assert_eq!(f.settled(cx), JumpStatus::Unavailable);
    let (receipt, matches, versions, scroll) = f
        .view
        .update(cx, |s, _, _| {
            let panel = s.find.as_ref().unwrap();
            (
                panel.receipt.clone().unwrap(),
                panel.matches.clone(),
                panel.versions,
                s.document_scroll.offset(),
            )
        })
        .unwrap();
    use zorite_editor::FindInk::{Readable, SourceOnly};
    for (offset, expected) in [(0, SourceOnly), (6, Readable), (0, SourceOnly)] {
        f.view
            .update(cx, |_, w, cx| {
                f.doc.update(cx, |e, cx| {
                    e.focus(w, cx);
                    assert!(e.place_source_caret(offset, cx));
                })
            })
            .unwrap();
        f.draw(cx);
        f.draw(cx);
        assert_eq!(ia_bands(&f, cx).is_empty(), expected == SourceOnly);
        f.view
            .update(cx, |s, w, cx| {
                let panel = s.find.as_ref().unwrap();
                // This handle belongs to the original jump, before moving the caret.
                assert_eq!(receipt.status(), JumpStatus::Unavailable);
                assert_eq!(f.doc.read(cx).find_ink(w), Some(expected));
                assert_eq!(panel.matches.len(), 2);
                assert!(Arc::ptr_eq(&matches, &panel.matches));
                assert_eq!(panel.versions, versions);
                assert!(panel.scan.is_none());
                assert_eq!(s.document_scroll.offset(), scroll);
                assert_eq!(s.tabs[s.active].generation, 0);
                assert!(s.navigation.is_none());
                assert_eq!(f.doc.read(cx).committed_text(), source);
            })
            .unwrap();
    }
}

#[gpui::test]
fn find_returns_from_the_far_edge_in_a_narrow_window(cx: &mut TestAppContext) {
    let f = Fixture::new(
        cx,
        "start\n<!-- table:grid cols=300,300,300 -->\n| a | b | c |\n| --- | --- | --- |\n| FindAlpha | mid | FindAlpha |",
    );
    f.view
        .update(cx, |_, w, cx| {
            w.resize(size(px(610.), px(420.)));
            w.bounds_changed(cx);
        })
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.paste(cx, "FindAlpha");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    for scale in [1., 1.25, 1.5, 2.] {
        cx.simulate_window_scale_factor_change(f.view.into(), scale);
        f.draw(cx);
        let reference = ia_bands(&f, cx)[0].2;
        assert!(reference > 20.);
        for key in ["enter", "shift-enter", "shift-enter", "enter"] {
            f.keys(cx, key);
            assert_eq!(f.settled(cx), JumpStatus::Visible);
            assert!((ia_bands(&f, cx)[0].2 - reference).abs() <= 1.);
        }
    }
}

#[gpui::test]
fn oversized_and_wrapped_find_hits_settle(cx: &mut TestAppContext) {
    for (width, query) in [
        (1500, "abcdefghij".repeat(12)),
        (95, "wrapped word ".repeat(3).trim().to_owned()),
    ] {
        let source = format!(
            "start\n<!-- table:grid cols=300,300,{width} -->\n| a | b | c |\n| --- | --- | --- |\n| 1 | 2 | {query} |"
        );
        let f = Fixture::new(cx, &source);
        f.keys(cx, "ctrl-f");
        f.paste(cx, &query);
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        let bands = ia_bands(&f, cx);
        if width == 1500 {
            assert!(bands[0].2 > 400., "oversized band: {bands:?}");
        } else {
            assert!(
                bands.len() > 1 && bands.iter().all(|b| b.2 > 10.),
                "wrapped bands: {bands:?}"
            );
        }
        f.keys(cx, "shift-enter");
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        assert_eq!(ia_bands(&f, cx), bands);
    }
}

#[gpui::test]
fn preset_paint_preserves_live_source_geometry_and_undo(cx: &mut TestAppContext) {
    use crate::theme::Preset;
    let original = "# Field notes\r\n\r\nalpha **東京**\r\n| A | B |\r\n|---|---|\r\n| a | b |";
    let f = Fixture::new(cx, original);
    f.keys(cx, "ctrl-home x ctrl-end left left left");
    f.draw(cx);
    let sample = |cx: &mut TestAppContext| {
        f.view
            .update(cx, |s, _, cx| {
                let tab = &s.tabs[s.active];
                assert_eq!(tab.editor().unwrap(), &f.doc);
                let e = f.doc.read(cx);
                (
                    e.committed_text().to_owned(),
                    e.selection_generation(),
                    tab.generation,
                    e.bounds_for_offset(1).unwrap(),
                    e.bounds_for_offset(e.cursor()).unwrap(),
                )
            })
            .unwrap()
    };
    let before = sample(cx);
    assert_eq!(before.0, format!("x{original}"));
    for preset in [Preset::Graphite, Preset::Dark, Preset::Bright] {
        cx.update(|cx| {
            preset.install(cx);
            f.doc.update(cx, |e, cx| {
                e.set_markdown_style(preset.palette().markdown_style(), cx)
            });
        });
        f.draw(cx);
        assert_eq!(sample(cx), before);
        f.keys(cx, "ctrl-f");
        f.paste(cx, "alpha");
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        f.view
            .update(cx, |_, w, _| {
                let active = Background::from(rgb(preset.palette().find_active));
                assert!(w.painted_quads().iter().any(|q| q.background == active));
            })
            .unwrap();
        f.keys(cx, "escape");
        f.draw(cx);
        assert_eq!(sample(cx), before);
    }
    f.keys(cx, "ctrl-z");
    assert_eq!(sample(cx).0, original);
    f.keys(cx, "ctrl-y");
    assert_eq!(sample(cx).0, before.0);
    assert_eq!(
        std::fs::read(f.root.join("note.md")).unwrap(),
        original.as_bytes()
    );
}

#[gpui::test]
fn editor_popups_keep_keyboard_and_source_ownership(cx: &mut TestAppContext) {
    let source = "````python  keep=yes\r\npass\r\n````\r\n\r\nhttps://example.test/a_(b).";
    let f = Fixture::new(cx, source);
    let at = |cx: &mut TestAppContext| {
        f.view
            .update(cx, |_, _, cx| f.doc.read(cx).text().to_string())
            .unwrap()
    };
    f.keys(cx, "ctrl-alt-l");
    f.keys(cx, "end escape");
    assert_eq!(at(cx), source);
    f.keys(cx, "ctrl-alt-l");
    f.keys(cx, "end enter");
    assert_eq!(at(cx), source.replacen("python", "yaml", 1));
    f.keys(cx, "ctrl-z");
    assert_eq!(at(cx), source);
    f.keys(cx, "ctrl-end home ctrl-shift-c");
    assert_eq!(
        cx.update(|cx| cx.read_from_clipboard().and_then(|i| i.text()))
            .as_deref(),
        Some("https://example.test/a_(b)")
    );
    f.keys(cx, "shift-f10");
    f.keys(cx, "down enter");
    assert_eq!(at(cx), source);
    f.keys(cx, "ctrl-f");
    f.keys(cx, "alt-up");
    f.keys(cx, "escape");
    assert_eq!(at(cx), source);
}

#[gpui::test]
fn keyboard_table_actions_are_contextual(cx: &mut TestAppContext) {
    let source = "| A | B |\n| --- | --- |\n| blue | green |\n";
    let f = Fixture::new(cx, source);
    f.view
        .update(cx, |_, _, cx| {
            f.doc
                .update(cx, |e, cx| e.set_cursor(source.find("green").unwrap(), cx))
        })
        .unwrap();
    f.keys(cx, "shift-f10");
    f.keys(cx, "down tab shift-tab escape");
    f.keys(cx, "shift-f10");
    f.keys(cx, "home enter");
    f.view
        .update(cx, |_, _, cx| {
            let text = f.doc.read(cx).text();
            assert_eq!(text.lines().count(), 4);
            assert!(text.ends_with("| blue | green |\n"), "{text:?}");
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(f.doc.read(cx).text(), source);
            assert_eq!(s.tabs.len(), 1);
        })
        .unwrap();
}

#[gpui::test]
fn modified_enter_does_not_cut_a_selection(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "café");
    f.keys(cx, "ctrl-end shift-left");
    f.keys(cx, "shift-f10");
    f.keys(cx, "ctrl-enter shift-enter escape");
    f.view.update(cx, |s, _, cx| {
        assert_eq!(f.doc.read(cx).text(), "café");
        assert!(s.tabs[s.active].dirty.is_none());
    }).unwrap();
    f.keys(cx, "ctrl-c");
    assert_eq!(
        cx.update(|cx| cx.read_from_clipboard().and_then(|i| i.text())).as_deref(),
        Some("é")
    );
}

#[gpui::test]
fn replace_selected_result_preserves_source_and_directional_undo(cx: &mut TestAppContext) {
    let source = "\u{feff}**Straße**\r\n東京 👩🏽‍💻 e\u{301} שלום\r\n";
    let f = Fixture::new(cx, source);
    f.keys(cx, "ctrl-end ctrl-shift-home ctrl-h");
    f.paste(cx, "strasse");
    assert_eq!(f.settled(cx), JumpStatus::Visible);
    f.keys(cx, "tab");
    f.paste(cx, "Δ");
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            let p = s.find.as_ref().unwrap();
            let r = p.replacement.as_ref().unwrap();
            assert!(r.field.read(cx).focus_handle(cx).is_focused(w));
            assert!(p.preview(cx).is_some() && r.painted.get() == p.preview(cx));
            assert_eq!(f.doc.read(cx).committed_text(), source);
        })
        .unwrap();
    f.keys(cx, "ctrl-enter");
    f.keys(cx, "escape");
    let changed = source.replacen("Straße", "Δ", 1);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.find.is_none() && f.doc.read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(f.doc.read(cx).committed_text(), changed);
            assert_eq!(s.tabs[s.active].generation, 1);
        })
        .unwrap();
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |_, w, cx| {
            f.doc.update(cx, |e, cx| {
                assert_eq!(e.committed_text(), source);
                let undo = e.selected_text_range(false, w, cx).unwrap();
                assert_eq!(undo.range, 0..source.encode_utf16().count());
                assert!(undo.reversed);
            })
        })
        .unwrap();
    f.keys(cx, "ctrl-y ctrl-s");
    assert_eq!(
        std::fs::read(f.root.join("note.md")).unwrap(),
        changed.as_bytes()
    );
}

#[gpui::test]
fn replace_hidden_hit_requires_whole_source_preview_and_empty_deletes(cx: &mut TestAppContext) {
    let source = format!("| A | B |\n| --- | --- |\n| x | y |\n{}", "W".repeat(90));
    let f = Fixture::new(cx, &source);
    f.keys(cx, "ctrl-h");
    f.paste(cx, &"W".repeat(90));
    f.keys(cx, "ctrl-enter");
    f.view
        .update(cx, |s, _, cx| {
            let p = s.find.as_ref().unwrap();
            assert_eq!(p.active, Some(0));
            assert!(p.replacement.as_ref().unwrap().painted.get().is_none());
            assert_eq!(f.doc.read(cx).committed_text(), source);
        })
        .unwrap();
    f.paste(cx, "---");
    assert_eq!(f.settled(cx), JumpStatus::Unavailable);
    f.keys(cx, "ctrl-enter");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(f.doc.read(cx).committed_text(), source.replacen("---", "", 1));
            assert_eq!(s.find.as_ref().unwrap().matches.len(), 1);
        })
        .unwrap();
    f.keys(cx, "escape");
    f.keys(cx, "ctrl-z");
    f.view
        .update(cx, |_, _, cx| assert_eq!(f.doc.read(cx).committed_text(), source))
        .unwrap();
}

#[gpui::test]
fn replace_resumes_after_inserted_bytes_in_large_dirty_note(cx: &mut TestAppContext) {
    let tail = "a 東京 line\n".repeat(6800);
    let f = Fixture::new(cx, &tail);
    f.view
        .update(cx, |_, _, cx| {
            f.doc
                .update(cx, |e, cx| e.replace_range(0..0, "ß ss\n", cx))
        })
        .unwrap();
    f.keys(cx, "ctrl-h");
    f.paste(cx, "ss");
    cx.run_until_parked();
    f.keys(cx, "tab");
    f.paste(cx, "ss!");
    for (count, prefix, index) in [
        (1, "ss! ss\n", Some(1)),
        (2, "ss! ss!\n", None),
        (2, "ss! ss!\n", None),
    ] {
        f.keys(cx, "ctrl-enter");
        cx.run_until_parked();
        f.draw(cx);
        f.view
            .update(cx, |s, _, cx| {
                assert_eq!(s.tabs[s.active].generation, 1 + count);
                assert_eq!(f.doc.read(cx).committed_text(), format!("{prefix}{tail}"));
                assert_eq!(s.find.as_ref().unwrap().active, index);
            })
            .unwrap();
    }
    f.keys(cx, "enter");
    f.view
        .update(cx, |s, _, _| assert_eq!(s.find.as_ref().unwrap().active, Some(0)))
        .unwrap();
}

#[gpui::test]
fn replace_refuses_ime_stale_document_query_and_owner(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "one two");
    f.keys(cx, "ctrl-h");
    f.paste(cx, "one");
    f.keys(cx, "tab");
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            let panel = s.find.as_ref().unwrap();
            let replacement = panel.replacement_field().unwrap().clone();
            let query = panel.field.clone();
            replacement.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "仮", None, w, cx)
            });
            s.replace_once(w, cx);
            assert_eq!(f.doc.read(cx).committed_text(), "one two");
            replacement.update(cx, |e, cx| e.unmark_text(w, cx));
            query.update(cx, |e, cx| e.replace_range(0..3, "two", cx));
            s.replace_once(w, cx);
            assert_eq!(f.doc.read(cx).committed_text(), "one two");
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            f.doc.update(cx, |e, cx| e.replace_range(0..3, "ONE", cx));
            s.replace_once(w, cx);
            assert_eq!(f.doc.read(cx).committed_text(), "ONE two");
        })
        .unwrap();
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("other.md".into()), w, cx).unwrap();
            s.replace_once(w, cx);
            assert_eq!(f.doc.read(cx).committed_text(), "ONE two");
            assert_eq!(
                s.tabs[s.active].editor().unwrap().read(cx).committed_text(),
                "elsewhere"
            );
        })
        .unwrap();
}

#[gpui::test]
fn replace_identical_does_not_edit_and_requires_new_paint_to_repeat(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "old old OLD");
    f.view
        .update(cx, |_, w, cx| {
            w.resize(size(px(610.), px(420.)));
            w.bounds_changed(cx);
        })
        .unwrap();
    f.keys(cx, "ctrl-f");
    f.paste(cx, "old");
    f.keys(cx, "ctrl-h");
    f.keys(cx, "shift-tab");
    f.paste(cx, "old");
    f.keys(cx, "ctrl-enter");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.find.as_ref().unwrap().active, Some(1));
            assert_eq!(s.tabs[s.active].generation, 0);
            assert_eq!(f.doc.read(cx).committed_text(), "old old OLD");
        })
        .unwrap();
    f.paste(cx, "new");
    for scale in [1., 1.25, 1.5, 2.] {
        cx.simulate_window_scale_factor_change(f.view.into(), scale);
        f.draw(cx);
        f.view
            .update(cx, |s, _, _| {
                let p = s.find.as_ref().unwrap();
                assert!(p.replacement.as_ref().unwrap().painted.get().is_some());
            })
            .unwrap();
    }
    f.view
        .update(cx, |s, w, cx| {
            s.replace_once(w, cx);
            s.replace_once(w, cx);
            assert_eq!(f.doc.read(cx).committed_text(), "old new OLD");
        })
        .unwrap();
    f.keys(cx, "ctrl-enter");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(f.doc.read(cx).committed_text(), "old new new");
            assert_eq!(s.tabs[s.active].generation, 2);
        })
        .unwrap();
}

#[test]
fn replace_preview_checks_every_text_edge_at_fractional_scale() {
    let row = Bounds::new(point(px(271.2), px(107.2)), size(px(326.4), px(20.)));
    let mask = Bounds::new(point(px(267.2), px(107.2)), size(px(334.39996), px(20.)));
    assert!(preview_fits(row, mask, px(93.59999)));
    assert!(!preview_fits(row, mask, px(326.401)));
    let exact = Bounds::new(row.origin, size(px(99.), px(20.)));
    assert!(preview_fits(row, exact, px(99.)));
    for (x, y) in [(-0.01, 0.), (0.01, 0.), (0., -0.01), (0., 0.01)] {
        let shifted = Bounds::new(exact.origin + point(px(x), px(y)), exact.size);
        assert!(!preview_fits(row, shifted, px(99.)));
    }
}

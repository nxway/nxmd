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

/// Mirror the desktop gesture without assigning the selection or refocusing the
/// note from the test. Read the editor's native-input selection at each stage.
#[gpui::test]
fn owner_multiline_escape_copy(cx: &mut TestAppContext) {
    let selected = "ALPHA FIRST LINE\r\nBRAVO SECOND LINE";
    let source = format!(
        "{selected}\r\nCHARLIE THIRD LINE\r\n{}FindAlpha\r\nFindAlpha again",
        "plain body\r\n".repeat(75)
    );
    for (mouse, reverse, paste) in [
        (true, false, false),
        (true, true, true),
        (false, true, false),
        (false, false, true),
    ] {
        let f = Fixture::new(cx, &source);
        f.keys(cx, "ctrl-home");
        f.draw(cx);
        if mouse {
            let (mut a, mut b) = f
                .view
                .update(cx, |_, _, cx| {
                    let doc = f.doc.read(cx);
                    (
                        doc.bounds_for_offset(0).unwrap().center(),
                        doc.bounds_for_offset(selected.len()).unwrap().center(),
                    )
                })
                .unwrap();
            if reverse {
                std::mem::swap(&mut a, &mut b);
            }
            let mut view = gpui::VisualTestContext::from_window(f.view.into(), cx);
            view.simulate_mouse_down(a, MouseButton::Left, Modifiers::default());
            view.simulate_mouse_move(b, Some(MouseButton::Left), Modifiers::default());
            view.simulate_mouse_up(b, MouseButton::Left, Modifiers::default());
        } else if reverse {
            f.keys(cx, "down end ctrl-shift-home");
        } else {
            f.keys(cx, "shift-down shift-end");
        }
        let check = |cx: &mut TestAppContext, stage: &str, panel: bool| {
            f.view.update(cx, |s, w, cx| {
                let editor_focused = f.doc.read(cx).focus_handle(cx).is_focused(w);
                let field_focused = s.find_field_focused(w,cx);
                let selection = f.doc.update(cx, |e,cx| e.selected_text_range(true,w,cx).unwrap());
                eprintln!("mouse={mouse} reverse={reverse} paste={paste} stage={stage} selection={:?} reversed={} editor_focus={editor_focused} query_focus={field_focused}",
                          selection.range, selection.reversed);
                assert_eq!(selection.range, 0..selected.len(), "{stage}");
                assert_eq!(selection.reversed, reverse, "{stage}");
                assert_eq!(editor_focused, !panel, "{stage}");
                assert_eq!(field_focused, panel, "{stage}");
                assert_eq!(s.find.is_some(), panel);
                assert_eq!(s.tabs[s.active].generation, 0);
                assert_eq!(f.doc.read(cx).committed_text(), source);
            }).unwrap();
        };
        check(cx, "before", false);
        f.keys(cx, "ctrl-f");
        check(cx, "opened", true);
        if paste {
            f.paste(cx, "FindAlpha");
        } else {
            f.keys(cx, "shift-f i n d shift-a l p h a");
        }
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        check(cx, "query", true);
        f.keys(cx, "enter");
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        check(cx, "next", true);
        f.keys(cx, "shift-enter");
        assert_eq!(f.settled(cx), JumpStatus::Visible);
        check(cx, "previous", true);
        cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("not a selection".into())));
        f.keys(cx, "escape");
        check(cx, "escape", false);
        cx.simulate_keystrokes(f.view.into(), "ctrl-c");
        cx.update(|cx| {
            assert_eq!(
                cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
                Some(selected)
            )
        });
        assert_eq!(
            std::fs::read(f.root.join("note.md")).unwrap(),
            source.as_bytes()
        );
    }
}

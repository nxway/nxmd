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
    for (offset, hidden) in [(0, true), (6, false), (0, true)] {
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
        assert_eq!(ia_bands(&f, cx).is_empty(), hidden);
        f.view
            .update(cx, |s, w, cx| {
                assert_eq!(
                    f.doc.read(cx).find_ink(w) == Some(zorite_editor::FindInk::SourceOnly),
                    hidden
                );
                assert_eq!(s.find.as_ref().unwrap().matches.len(), 2);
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
fn independent_extent_matrix(cx: &mut TestAppContext) {
    use zorite_editor::FindInk;
    let mut issues=Vec::new();
    let mut cases=0;
    for (col_width, query) in [
        (302, "FindAlpha".to_string()),
        (98, "word 東京 test".to_string()),
        (1599, "aBcDeFghij".repeat(12)),
    ]{
        let text=format!("start\n<!-- table:grid cols=301,302,{col_width} -->\n| left | mid | right |\n| --- | --- | --- |\n| 1 | 2 | {query} |\n");
        for (window_width, scale) in [(609.,1.),(609.,1.25),(611.,1.5),(685.,1.75),(863.,2.)]{
            let f=Fixture::new(cx,&text);
            cx.simulate_window_scale_factor_change(f.view.into(),scale);
            f.view.update(cx,|_,w,cx|{w.resize(size(px(window_width),px(420.)));w.bounds_changed(cx);}).unwrap();
            f.keys(cx,"ctrl-f");println!("start cell {window_width}/{scale}/{col_width} new");f.paste(cx,&query);
            for gesture in ["new", "shift-enter", "enter"] {
                if gesture!="new" {println!("start cell {window_width}/{scale}/{col_width} {gesture}");f.keys(cx,gesture);}
                let receipt=f.settled(cx);let bands=ia_bands(&f,cx);
                let (ink,focused,live,generation)=f.view.update(cx,|s,w,cx|(
                    f.doc.read(cx).find_ink(w),s.find.as_ref().unwrap().field.read(cx).focus_handle(cx).is_focused(w),
                    f.doc.read(cx).committed_text().to_owned(),s.tabs[s.active].generation)).unwrap();
                println!("range width={window_width} scale={scale} col={col_width} {gesture} {receipt:?} {ink:?} bands={bands:?}");
                if receipt!=JumpStatus::Visible||ink!=Some(FindInk::Readable)||bands.is_empty(){issues.push((window_width,scale,col_width,gesture));}
                assert_eq!(live,text);assert!(focused);assert_eq!(generation,0);cases+=1;
                f.draw(cx);f.draw(cx);
                f.view.update(cx,|s,_,_|assert!(s.navigation.is_none() && !s.frame_queued)).unwrap();
                println!("quiescent");
            }
        }
    }
    assert!(issues.is_empty(),"{cases} reachability checks; issues={issues:?}");
}

#[gpui::test]
fn independent_projection_lifetime(cx:&mut TestAppContext){
    use zorite_editor::FindInk;
    use std::sync::Arc;
    let text=format!("start\n**Formatted**\nend\n{}\nTargetVisible\n{}", "plain paragraph\n".repeat(140),"bottom\n".repeat(70));
    let f=Fixture::new(cx,&text); f.keys(cx,"ctrl-f");f.paste(cx,"**");
    assert_eq!(f.settled(cx),JumpStatus::Unavailable);
    let (matches,versions,scroll)=f.view.update(cx,|s,_,_|{
        let p=s.find.as_ref().unwrap(); (p.matches.clone(),p.versions,s.document_scroll.offset())
    }).unwrap();
    for (off,expected) in [(0,FindInk::SourceOnly),(6,FindInk::Readable),(0,FindInk::SourceOnly)] {
        f.view.update(cx,|_,w,cx|f.doc.update(cx,|e,cx|{e.focus(w,cx);assert!(e.place_source_caret(off,cx));})).unwrap();
        f.draw(cx);f.draw(cx);
        f.view.update(cx,|s,w,cx|{let p=s.find.as_ref().unwrap();
            assert!(Arc::ptr_eq(&matches,&p.matches)); assert_eq!(p.versions,versions);
            assert!(p.scan.is_none() && s.navigation.is_none());
            assert_eq!(s.document_scroll.offset(),scroll);
            assert_eq!(f.doc.read(cx).find_ink(w),Some(expected));
        }).unwrap();
    }
    f.keys(cx,"ctrl-f");f.paste(cx,"TargetVisible");assert_eq!(f.settled(cx),JumpStatus::Visible);
    f.view.update(cx,|s,w,cx|{
        let p=s.find.as_ref().unwrap();
        let range=p.matches.range(0).unwrap();
        let rev=p.versions.unwrap().0;
        s.document_scroll.set_offset(point(px(0.),px(0.)));
        f.doc.update(cx,|e,cx|{
            assert_eq!(e.find_ink(w),None);
            assert_eq!(e.reveal_find_range(rev,range,&mut Default::default(),w,cx),zorite_editor::RevealResult::AwaitPaint);
        });cx.notify();
    }).unwrap();
    for _ in 0..4{f.draw(cx);}
    f.view.update(cx,|s,w,cx|{
        assert_eq!(f.doc.read(cx).find_ink(w),Some(FindInk::OutsideViewport));
        assert_eq!(s.document_scroll.offset().y,px(0.));assert!(s.navigation.is_none());
        assert_eq!(s.tabs[s.active].generation,0);
    }).unwrap();
    assert!(ia_bands(&f,cx).is_empty()); assert_eq!(std::fs::read(f.root.join("note.md")).unwrap(),text.as_bytes());
}

#[gpui::test]
fn ia_cancel_lifetimes(cx: &mut TestAppContext) {
    use std::sync::{Arc, atomic::Ordering};
    let text = "Longish 東京 line for background scans.\n".repeat(2200);
    let f = Fixture::new(cx, &text);
    f.keys(cx, "ctrl-f");
    let (a, b, field, snap, new_snap) = f
        .view
        .update(cx, |s, w, cx| {
            let query = s.find.as_ref().unwrap().field.clone();
            query.update(cx, |q, cx| q.replace_range(0..0, "東京", cx));
            s.sync_find(cx);
            let p = s.find.as_ref().unwrap();
            let a = p.scan.as_ref().unwrap().cancelled.clone();
            let snap = Arc::downgrade(&p.snapshot.as_ref().unwrap().1);
            f.doc.update(cx, |e, cx| e.replace_range(0..0, "A", cx));
            s.sync_find(cx);
            assert!(a.load(Ordering::Relaxed));
            let p = s.find.as_ref().unwrap();
            let b = p.scan.as_ref().unwrap().cancelled.clone();
            let new_snap = Arc::downgrade(&p.snapshot.as_ref().unwrap().1);
            let field = query.downgrade();
            s.close_find(w, cx);
            assert!(b.load(Ordering::Relaxed));
            (a, b, field, snap, new_snap)
        })
        .unwrap();
    cx.run_until_parked();
    f.draw(cx);
    assert!(a.load(Ordering::Relaxed) && b.load(Ordering::Relaxed));
    assert!(field.upgrade().is_none() && snap.upgrade().is_none() && new_snap.upgrade().is_none());
    f.view
        .update(cx, |s, _, cx| {
            assert!(s.navigation.is_none() && s.find.is_none());
            assert_eq!(f.doc.read(cx).committed_text(), format!("A{text}"));
            assert_eq!(s.tabs[s.active].generation, 1);
        })
        .unwrap();
}
#[gpui::test]
fn ia_change_marker_projection(cx: &mut TestAppContext) {
    let f = Fixture::new(cx, "start\n**Formatted**\nend");
    f.keys(cx, "ctrl-f");
    f.paste(cx, "**");
    assert_eq!(f.settled(cx), JumpStatus::Unavailable);
    for off in [6, 7, 8, 9, 16, 17] {
        f.view
            .update(cx, |_, w, cx| {
                f.doc.update(cx, |e, cx| {
                    e.focus(w, cx);
                    assert!(e.place_source_caret(off, cx));
                })
            })
            .unwrap();
        f.draw(cx);
        f.draw(cx);
        let b = ia_bands(&f, cx);
        let r = f.settled(cx);
        println!("after caret {off} status={r:?} painted={b:?}");
        assert!(
            b.is_empty() || r != JumpStatus::Unavailable,
            "A painted active range is labeled source only"
        );
    }
}


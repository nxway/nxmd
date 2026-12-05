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
            super::super::quick_open::bind_keys(cx);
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

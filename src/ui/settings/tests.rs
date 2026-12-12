use super::*;
use core::prelude::v1::test;
use nxmd::portable::Portable;

#[test]
fn every_color_round_trips_and_resets_independently() {
    assert_eq!(TOKENS.len(), 61);
    assert_eq!(
        TOKENS.iter().map(|t| t.name).collect::<HashSet<_>>().len(),
        TOKENS.len()
    );
    for base in [Preset::Graphite, Preset::Dark, Preset::Bright] {
        let mut p = Preferences {
            base,
            theme: Choice::Custom,
            custom: *base.palette(),
            ..Default::default()
        };
        for &t in TOKENS {
            let v = p.custom.get(t) ^ if t.alpha() { 0xffffffff } else { 0xffffff };
            p.custom.set(t, v);
            let mut clone = Preferences::default();
            clone.import(&p.export().unwrap()).unwrap();
            assert_eq!(p, clone);
            assert_eq!(clone.colors(Choice::Custom).get(t), v);
            assert_eq!(clone.colors(base.into()), *base.palette());
            clone.reset(|x| x == t);
            assert_eq!(clone.custom.get(t), base.palette().get(t));
            clone.reset(|x| x.group == t.group);
            for &other in TOKENS {
                let expected = if other.group == t.group {
                    *base.palette()
                } else {
                    p.custom
                };
                assert_eq!(clone.custom.get(other), expected.get(other));
            }
        }
        let bytes = serde_json::to_vec(&p).unwrap();
        assert_eq!(Preferences::parse(&bytes).unwrap(), p);
        p.reset(|_| true);
        assert_eq!(p.custom, *base.palette());
    }
}

#[test]
fn invalid_json_settings_and_imports_never_replace_colors_or_files() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let portable = Portable::acquire(data.clone()).unwrap();
    let path = data.join("settings.json");
    let original = Preferences::default();
    let mut invalid = serde_json::to_value(original).unwrap();
    invalid["version"] = 2.into();
    for bytes in [
        vec![0xff],
        b"{}".to_vec(),
        serde_json::to_vec(&invalid).unwrap(),
    ] {
        std::fs::write(&path, &bytes).unwrap();
        let mut store = Store::load(&portable, None);
        assert!(store.error().is_some());
        assert_eq!(store.active(), theme::GRAPHITE);
        assert!(store.save(&portable, original).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    for (field, bad) in [
        ("text", "#12345"),
        ("canvas", "112233"),
        ("link", "#xxxxx0"),
        ("selection_rgba", "#ffffff"),
        ("unknown", "#ffffff"),
    ] {
        let mut data: serde_json::Value =
            serde_json::from_slice(&original.export().unwrap()).unwrap();
        data["colors"][field] = bad.into();
        let mut test = original;
        test.theme = Choice::Bright;
        let before = test;
        assert!(test.import(&serde_json::to_vec(&data).unwrap()).is_err());
        assert_eq!(test, before);
    }
}

#[test]
fn save_switch_restart_launch_override_and_external_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("data");
    let path = root.join("settings.json");
    let saved = {
        let p = Portable::acquire(root.clone()).unwrap();
        let mut store = Store::load(&p, None);
        assert_eq!(store.active(), theme::GRAPHITE);
        assert!(!path.exists());
        let mut prefs = store.saved;
        prefs.custom.canvas = 0x789abc;
        prefs.theme = Choice::Custom;
        store.save(&p, prefs).unwrap();
        prefs.theme = Choice::Dark;
        store.save(&p, prefs).unwrap();
        prefs
    };
    let p = Portable::acquire(root).unwrap();
    let mut store = Store::load(&p, Some(Preset::Bright));
    assert_eq!(store.active(), theme::BRIGHT);
    assert_eq!(store.saved, saved);
    assert_eq!(Store::load(&p, None).active(), theme::DARK);
    let mut other = saved;
    other.theme = Choice::Custom;
    let bytes = serde_json::to_vec(&other).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    assert!(store.save(&p, saved).is_err());
    assert_eq!(store.saved, saved);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(Store::load(&p, None).active().canvas, 0x789abc);
}

#[cfg(feature = "navigation-tests")]
mod window {
    use super::*;
    const NOTE: &str = "# Notes 東京\r\n\r\nalpha **bold**\r\n\r\n| key | value |\r\n|---|---|\r\n| 1 | שלום |\r\n";
    struct AppFixture {
        dir: tempfile::TempDir,
        view: WindowHandle<Workspace>,
    }
    impl AppFixture {
        fn open(cx: &mut TestAppContext) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("vault");
            std::fs::create_dir(&root).unwrap();
            std::fs::write(root.join("note.md"), NOTE.repeat(16)).unwrap();
            std::fs::write(root.join("other.md"), "second").unwrap();
            let profile = Rc::new(Portable::acquire(dir.path().join("data")).unwrap());
            profile.prepare().unwrap();
            cx.update(|cx| {
                theme::GRAPHITE.install(cx);
                zorite_editor::bind_keys(cx);
                bind_workspace_keys(cx);
            });
            let view = cx.open_window(size(px(1040.), px(670.)), |w, cx| {
                Workspace::from_session(
                    w,
                    cx,
                    Session::default(),
                    Some(Vault::open(&root).unwrap()),
                    profile,
                )
            });
            view.update(cx, |s, w, cx| {
                for name in ["other.md", "note.md"] {
                    s.navigate(s.document(name.into()), w, cx).unwrap();
                }
            })
            .unwrap();
            Self { dir, view }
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
            self.draw(cx);
        }
        fn state(&self, cx: &mut TestAppContext) -> impl PartialEq + std::fmt::Debug + use<> {
            self.view
                .update(cx, |s, _, cx| {
                    let t = &s.tabs[s.active];
                    let e = t.editor().unwrap();
                    let doc = e.read(cx);
                    (
                        e.entity_id(),
                        doc.committed_text().to_string(),
                        doc.cursor(),
                        doc.selection_generation(),
                        t.generation,
                        t.dirty,
                        t.checkpoint,
                        s.document_scroll.offset(),
                        s.history.available(false),
                        s.history.available(true),
                    )
                })
                .unwrap()
        }
        fn path(&self) -> PathBuf {
            self.dir.path().join("data/settings.json")
        }
    }

    #[gpui::test]
    fn dirty_note_selection_scroll_undo_and_search_focus(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-end x shift-left shift-left");
        let before = f.state(cx);
        for i in 0..12 {
            f.keys(cx, "ctrl-,");
            f.view
                .update(cx, |s, w, cx| {
                    let p = s.settings.as_mut().expect("settings shortcut");
                    assert!(p.focus.is_focused(w));
                    p.choose(
                        [
                            Choice::Graphite,
                            Choice::Bright,
                            Choice::Dark,
                            Choice::Custom,
                        ][i % 4],
                    );
                    s.preview(cx);
                })
                .unwrap();
            f.draw(cx);
            assert_eq!(f.state(cx), before);
            f.keys(cx, "ctrl-w ctrl-z ctrl-p escape");
            f.view
                .update(cx, |s, w, cx| {
                    assert!(s.settings.is_none());
                    assert!(
                        s.tabs[s.active]
                            .editor()
                            .unwrap()
                            .read(cx)
                            .focus_handle(cx)
                            .is_focused(w)
                    );
                })
                .unwrap();
            assert_eq!(f.state(cx), before);
            assert!(!f.path().exists());
        }
        f.keys(cx, "ctrl-z");
        f.view
            .update(cx, |s, _, cx| {
                assert_eq!(
                    s.tabs[s.active].editor().unwrap().read(cx).committed_text(),
                    NOTE.repeat(16)
                )
            })
            .unwrap();
        f.keys(cx, "ctrl-y ctrl-f a l p h a");
        f.keys(cx, "ctrl-,");
        f.view
            .update(cx, |s, _, cx| {
                s.settings.as_mut().unwrap().choose(Choice::Bright);
                s.preview(cx);
            })
            .unwrap();
        f.keys(cx, "ctrl-s");
        f.view
            .update(cx, |s, w, cx| {
                assert!(s.settings.is_none() && s.find_field_focused(w, cx));
                assert_eq!(theme::palette(cx), theme::BRIGHT);
                assert!(
                    s.tabs[s.active]
                        .editor()
                        .unwrap()
                        .read(cx)
                        .committed_text()
                        .ends_with('x')
                );
            })
            .unwrap();
        assert_eq!(
            Preferences::parse(&std::fs::read(f.path()).unwrap())
                .unwrap()
                .theme,
            Choice::Bright
        );
        assert_eq!(
            std::fs::read(f.dir.path().join("vault/note.md")).unwrap(),
            NOTE.repeat(16).as_bytes()
        );
    }

    #[gpui::test]
    fn scaled_narrow_window_picker_mouse_commit_and_retirement(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-shift-l");
        for (width, scale) in [(488., 1.), (570., 1.25), (824., 1.5), (1040., 2.)] {
            cx.simulate_window_resize(f.view.into(), size(px(width), px(530.)));
            cx.simulate_window_scale_factor_change(f.view.into(), scale);
            f.draw(cx);
            let initial = f.state(cx);
            f.keys(cx, "ctrl-,");
            let pos = f
                .view
                .update(cx, |s, w, cx| {
                    let p = s.settings.as_mut().unwrap();
                    p.seed(Preset::Dark);
                    let token = *TOKENS.iter().find(|t| t.name == "selection_rgba").unwrap();
                    s.edit_color(token, w, cx);
                    s.preview(cx);
                    token
                })
                .unwrap();
            f.draw(cx);
            let (point, field) = f
                .view
                .update(cx, |s, _, _| {
                    let p = s.settings.as_ref().unwrap().picker.as_ref().unwrap();
                    let rect = p.plane();
                    assert!(rect.size.width > px(150.) && rect.size.height > px(90.));
                    (rect.center(), p.hex_field())
                })
                .unwrap();
            let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
            visual.simulate_click(point, Modifiers::default());
            f.draw(cx);
            f.view
                .update(cx, |s, w, cx| {
                    let value = s.settings.as_ref().unwrap().draft.custom.get(pos);
                    assert_ne!(value, theme::DARK.selection_rgba);
                    assert_eq!(value & 255, theme::DARK.selection_rgba & 255);
                    field
                        .upgrade()
                        .unwrap()
                        .read(cx)
                        .focus_handle(cx)
                        .focus(w, cx);
                })
                .unwrap();
            cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("#11223369".into())));
            f.keys(cx, "ctrl-a ctrl-v");
            f.view
                .update(cx, |_, _, cx| {
                    assert_eq!(theme::palette(cx).selection_rgba, 0x11223369)
                })
                .unwrap();
            assert!(!f.path().exists());
            f.keys(cx, "escape");
            f.draw(cx);
            assert_eq!(initial, f.state(cx));
            assert!(field.upgrade().is_none());
        }
    }
    #[gpui::test]
    fn actual_cards_reset_list_and_failed_publication_remain_interactive(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-,");
        let click = |x, y, cx: &mut TestAppContext| {
            let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
            visual.simulate_click(point(px(x), px(y)), Modifiers::default());
            f.draw(cx);
        };
        // At 1040 × 670 the panel starts at 100 × 45.
        for (index, choice) in [
            Choice::Dark,
            Choice::Bright,
            Choice::Graphite,
            Choice::Custom,
        ]
        .into_iter()
        .enumerate()
        {
            let x = [520., 680., 350., 838.][index];
            click(x, 169., cx);
            f.view
                .update(cx, |s, _, cx| {
                    let p = s.settings.as_ref().unwrap();
                    assert_eq!(p.draft.theme, choice);
                    assert_eq!(theme::palette(cx), p.draft.colors(choice));
                    if choice == Choice::Custom {
                        assert!(p.scroll.max_offset().y > px(0.));
                    }
                })
                .unwrap();
        }
        let (x, y) = f
            .view
            .update(cx, |_, w, _| {
                let px = |p: ScaledPixels| f64::from(p) as f32 / w.scale_factor();
                let bounds = w
                    .painted_quads()
                    .iter()
                    .find(|q| {
                        q.background == Background::from(rgb(theme::GRAPHITE.canvas))
                            && px(q.bounds.size.width) == 18.
                            && px(q.bounds.origin.x) > 265.
                    })
                    .expect("visible canvas swatch")
                    .bounds;
                (px(bounds.center().x), px(bounds.center().y))
            })
            .unwrap();
        click(x, y, cx);
        f.view
            .update(cx, |s, _, _| {
                let p = s.settings.as_ref().unwrap();
                assert_eq!(p.picker.as_ref().map(|p| p.token.name), Some("canvas"));
            })
            .unwrap();
        std::fs::write(f.path(), b"unexpected edit").unwrap();
        f.keys(cx, "ctrl-s");
        f.view
            .update(cx, |s, _, _| {
                assert!(
                    s.settings
                        .as_ref()
                        .unwrap()
                        .message
                        .as_ref()
                        .unwrap()
                        .contains("Not saved")
                );
            })
            .unwrap();
        f.keys(cx, "escape");
        assert_eq!(std::fs::read(f.path()).unwrap(), b"unexpected edit");
        f.view
            .update(cx, |s, _, cx| {
                assert!(s.settings.is_none());
                assert_eq!(theme::palette(cx), theme::GRAPHITE);
            })
            .unwrap();
    }
}

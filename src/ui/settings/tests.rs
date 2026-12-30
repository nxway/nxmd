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
    let mut invalid = serde_json::to_value(&original).unwrap();
    invalid["version"] = (SETTINGS_VERSION + 1).into();
    for bytes in [
        vec![0xff],
        b"{}".to_vec(),
        serde_json::to_vec(&invalid).unwrap(),
    ] {
        std::fs::write(&path, &bytes).unwrap();
        let mut store = Store::load(&portable, None);
        assert!(store.error().is_some());
        assert_eq!(store.active(), theme::GRAPHITE);
        assert!(store.save(&portable, original.clone()).is_err());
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
        let mut test = original.clone();
        test.theme = Choice::Bright;
        let before = test.clone();
        assert!(test.import(&serde_json::to_vec(&data).unwrap()).is_err());
        assert_eq!(test, before);
    }
}

#[test]
fn v1_requires_named_maps_and_string_choices_on_the_original_stream() {
    use serde_json::{json, to_string};
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    let portable = Portable::acquire(data.clone()).unwrap();
    let path = data.join("settings.json");
    let original = Preferences {
        theme: Choice::Custom,
        custom: theme::BRIGHT,
        base: Preset::Dark,
        ..Preferences::default()
    };
    let palette = original.custom;
    let values = TOKENS
        .iter()
        .map(|&t| theme::hex(palette.get(t), t.alpha()))
        .collect::<Vec<_>>();
    let settings = to_string(&original).unwrap();
    let exported = String::from_utf8(original.export().unwrap()).unwrap();
    let duplicate = |s: &str| s.replacen("\"canvas\"", "\"canvas\":\"#010203\",\"canvas\"", 1);
    assert_eq!(Preferences::parse(settings.as_bytes()).unwrap(), original);
    assert!(serde_json::from_value::<Palette>(json!(values)).is_err());

    for bytes in [
        json!([1, "custom", "dark", palette]).to_string(),
        json!({"version":1,"theme":"custom","base":"dark","custom":values}).to_string(),
        json!({"version":1,"theme":{"custom":null},"base":"dark","custom":palette}).to_string(),
        json!({"version":1,"theme":"custom","base":{"dark":null},"custom":palette}).to_string(),
        duplicate(&settings),
        settings.replacen('{', "{\"theme\":\"bright\",", 1),
    ] {
        std::fs::write(&path, &bytes).unwrap();
        for launch in [None, Some(Preset::Dark)] {
            let mut store = Store::load(&portable, launch);
            assert!(store.error().is_some());
            assert_eq!(store.active(), *launch.unwrap_or_default().palette());
            assert!(store.save(&portable, original.clone()).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        }
    }

    let mut draft = Preferences {
        theme: Choice::Dark,
        custom: theme::DARK,
        base: Preset::Bright,
        ..Preferences::default()
    };
    let before = draft.clone();
    for bytes in [
        json!([1, "dark", palette]).to_string(),
        json!({"version":1,"base":"dark","colors":values}).to_string(),
        json!({"version":1,"base":{"dark":null},"colors":palette}).to_string(),
        duplicate(&exported),
        exported.replacen('{', "{\"version\":1,", 1),
    ] {
        assert!(draft.import(bytes.as_bytes()).is_err());
        assert_eq!(draft, before);
    }
    draft.import(exported.as_bytes()).unwrap();
    assert_eq!(draft, original);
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
        let mut prefs = store.saved.clone();
        prefs.custom.canvas = 0x789abc;
        prefs.theme = Choice::Custom;
        store.save(&p, prefs.clone()).unwrap();
        prefs.theme = Choice::Dark;
        store.save(&p, prefs.clone()).unwrap();
        prefs
    };
    let p = Portable::acquire(root).unwrap();
    let mut store = Store::load(&p, Some(Preset::Bright));
    assert_eq!(store.active(), theme::BRIGHT);
    assert_eq!(store.saved, saved);
    assert_eq!(Store::load(&p, None).active(), theme::DARK);
    let mut other = saved.clone();
    other.theme = Choice::Custom;
    let bytes = serde_json::to_vec(&other).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    assert!(store.save(&p, saved.clone()).is_err());
    assert_eq!(store.saved, saved);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(Store::load(&p, None).active().canvas, 0x789abc);
}

#[test]
fn preference_versions_and_strict_objects_are_isolated_from_shared_themes() {
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let portable = Portable::acquire(data.clone()).unwrap();
    let file = data.join("settings.json");
    let v1 = json!({"version":1,"theme":"custom","base":"bright","custom":theme::BRIGHT});
    let bytes = serde_json::to_vec_pretty(&v1).unwrap();
    std::fs::write(&file, &bytes).unwrap();
    let mut store = Store::load(&portable, None);
    assert_eq!(store.active(), theme::BRIGHT);
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    let mut next = store.saved.clone();
    next.editor.font_family = Some("Local family".into());
    next.editor.horizontal_padding = 16;
    next.editor.content_width = 620;
    next.attachments = AttachmentSettings {
        location: nxmd::attachments::AttachmentLocation::NoteFolder,
        folder: "写真/ノート".to_string(),
    };
    let shared = next.export().unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&shared).unwrap(),
        json!({"version":1,"base":"bright","colors":theme::BRIGHT})
    );
    assert_eq!(shared, store.saved.export().unwrap());
    store.save(&portable, next.clone()).unwrap();
    let saved = std::fs::read(&file).unwrap();
    assert_eq!(Store::load(&portable, None).saved, next);
    assert_eq!(Preferences::parse(&saved).unwrap().version, 2);
    let mut legacy_wrong_version = v1.clone();
    legacy_wrong_version["version"] = 2.into();
    assert!(Preferences::parse(&serde_json::to_vec(&legacy_wrong_version).unwrap()).is_err());
    let json_str = String::from_utf8(saved.clone()).unwrap();
    for key in [
        "editor",
        "font_family",
        "location",
        "attachments",
        "theme",
        "version",
    ] {
        let quoted = format!("\"{key}\":");
        let duplicated = json_str.replacen(&quoted, &format!("{quoted}null,{quoted}"), 1);
        assert!(Preferences::parse(duplicated.as_bytes()).is_err());
    }
    let valid: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    for (field, bad) in [
        ("font_family", json!("")),
        ("font_family", json!("a\nb")),
        ("font_size", json!(33)),
        ("line_height", json!(0)),
        ("heading_spacing", json!(-1)),
        ("paragraph_spacing", json!(33)),
        ("content_width", json!(50000)),
        ("horizontal_padding", json!(97)),
        ("unknown", json!(true)),
    ] {
        let mut value = valid.clone();
        value["editor"][field] = bad;
        assert!(
            Preferences::parse(&serde_json::to_vec(&value).unwrap()).is_err(),
            "{field}"
        );
    }
    for (field, bad) in [
        (
            "attachments",
            json!({"location":{"vault":null},"folder":""}),
        ),
        ("attachments", json!(["note", ""])),
        ("editor", json!([null, 18, 145, 0, 0, 760, 40])),
        (
            "attachments",
            json!({"location":"note_folder","folder":"../escape"}),
        ),
        (
            "attachments",
            json!({"location":"vault","folder":"","unknown":true}),
        ),
        ("version", json!(1)),
    ] {
        let mut value = valid.clone();
        value[field] = bad;
        let malformed = serde_json::to_vec(&value).unwrap();
        std::fs::write(&file, &malformed).unwrap();
        let mut reader = Store::load(&portable, None);
        assert!(reader.error().is_some());
        assert!(reader.save(&portable, Preferences::default()).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), malformed);
    }
}

#[cfg(feature = "navigation-tests")]
pub(super) mod window {
    use super::*;
    const NOTE: &str = "# Notes 東京\r\n\r\nalpha **bold**\r\n\r\n| key | value |\r\n|---|---|\r\n| 1 | שלום |\r\n";
    pub(in crate::ui::settings) struct AppFixture {
        dir: tempfile::TempDir,
        pub(in crate::ui::settings) view: WindowHandle<Workspace>,
    }
    impl AppFixture {
        pub(in crate::ui::settings) fn open(cx: &mut TestAppContext) -> Self {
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
        pub(in crate::ui::settings) fn draw(&self, cx: &mut TestAppContext) {
            cx.update_window(self.view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
        }
        pub(in crate::ui::settings) fn keys(&self, cx: &mut TestAppContext, keys: &str) {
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
        pub(in crate::ui::settings) fn path(&self) -> PathBuf {
            self.dir.path().join("data/settings.json")
        }
    }

    #[gpui::test]
    fn background_save_veto_returns_typing_to_the_conflicting_note(cx: &mut TestAppContext) {
        for (quit, expected) in [("escape", theme::GRAPHITE), ("ctrl-s", theme::BRIGHT)] {
            let f = AppFixture::open(cx);
            f.keys(cx, "ctrl-end x");
            let file = f.dir.path().join("vault/note.md");
            std::fs::write(&file, "external").unwrap();
            f.view
                .update(cx, |s, w, cx| {
                    assert!(s.tabs[s.active].dirty.is_some());
                    s.navigate(s.document("other.md".into()), w, cx).unwrap();
                    assert_eq!(s.tabs[s.active].path, Path::new("other.md"));
                })
                .unwrap();
            f.keys(cx, "ctrl-,");
            f.view
                .update(cx, |s, w, cx| {
                    s.settings.as_mut().unwrap().choose(Choice::Bright);
                    s.preview(cx);
                    assert!(!s.request_close(w, cx));
                    assert_eq!(s.tabs[s.active].path, Path::new("note.md"));
                    assert!(s.tabs[s.active].issue.is_some());
                    assert!(s.settings.is_some());
                    assert_eq!(theme::palette(cx), theme::BRIGHT);
                })
                .unwrap();
            f.keys(cx, quit);
            f.view
                .update(cx, |s, w, cx| {
                    assert!(s.settings.is_none());
                    assert_eq!(theme::palette(cx), expected);
                    let active = s.tabs[s.active].editor().unwrap().read(cx);
                    assert!(active.focus_handle(cx).is_focused(w));
                })
                .unwrap();
            f.keys(cx, "z");
            f.view
                .update(cx, |s, _, cx| {
                    let active = s.tabs[s.active].editor().unwrap().read(cx).committed_text();
                    let dormant = s.tabs[1 - s.active]
                        .editor()
                        .unwrap()
                        .read(cx)
                        .committed_text();
                    assert_eq!(dormant, "second");
                    assert!(active.ends_with("xz"));
                })
                .unwrap();
            assert_eq!(std::fs::read(&file).unwrap(), b"external");
            assert_eq!(f.path().exists(), quit == "ctrl-s");
        }
    }

    #[gpui::test]
    fn keyboard_custom_scroll_channels_and_return(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-shift-l");
        cx.simulate_window_resize(f.view.into(), size(px(488.), px(345.)));
        cx.simulate_window_scale_factor_change(f.view.into(), 1.25);
        f.draw(cx);
        let note = f.state(cx);
        // GPUI activates focused buttons on release. The standard test helper
        // sends keydown only, so exercise the matching keyup as well.
        let activate = |cx: &mut TestAppContext, key| {
            f.keys(cx, key);
            VisualTestContext::from_window(f.view.into(), cx).simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse(key).unwrap(),
            });
            f.draw(cx);
        };
        f.keys(cx, "ctrl-,");
        f.keys(cx, "tab tab");
        activate(cx, "space"); // Dark
        f.keys(cx, "tab tab tab");
        activate(cx, "enter"); // Start Custom from Dark
        f.keys(cx, "tab tab tab tab tab"); // transfers, reset all/group, Canvas
        let canvas = f
            .view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_ref().unwrap();
                assert_eq!(p.draft.theme, Choice::Custom);
                assert_eq!(p.draft.base, Preset::Dark);
                assert!(p.scroll.offset().y < px(0.));
                w.focused(cx).unwrap()
            })
            .unwrap();
        activate(cx, "enter");
        f.keys(cx, "tab tab tab"); // back, reset, HEX
        let (field, hex_focus) = f
            .view
            .update(cx, |s, w, cx| {
                let picker = s.settings.as_ref().unwrap().picker.as_ref().unwrap();
                assert_eq!(picker.token.name, "canvas");
                assert!(picker.scroll.offset().y < px(0.));
                let field = picker.hex_field();
                let focus = field.upgrade().unwrap().read(cx).focus_handle(cx);
                assert!(focus.is_focused(w));
                (field, focus)
            })
            .unwrap();
        cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("#112233".into())));
        f.keys(cx, "ctrl-a ctrl-v");
        f.view
            .update(cx, |_, w, cx| {
                field.upgrade().unwrap().update(cx, |e, cx| {
                    e.replace_and_mark_text_in_range(None, "未", None, w, cx)
                });
            })
            .unwrap();
        f.keys(cx, "tab ctrl-tab ctrl-s escape");
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_ref().unwrap();
                assert!(p.composing(cx));
                assert_eq!(p.draft.custom.canvas, 0x112233);
                field
                    .upgrade()
                    .unwrap()
                    .update(cx, |e, cx| e.unmark_text(w, cx));
            })
            .unwrap();
        f.keys(cx, "tab");
        f.keys(cx, "ctrl-a 1 5");
        assert_eq!(cx.read(|cx| theme::palette(cx)).canvas, 0x0f2233);
        f.keys(cx, "shift-tab");
        f.view
            .update(cx, |_, w, _| assert!(hex_focus.is_focused(w)))
            .unwrap();
        f.keys(cx, "shift-tab shift-tab");
        activate(cx, "enter");
        assert!(field.upgrade().is_none());
        f.view
            .update(cx, |_, w, _| assert!(canvas.is_focused(w)))
            .unwrap();
        f.keys(cx, "tab");
        activate(cx, "space"); // reset Canvas
        assert_eq!(cx.read(|cx| theme::palette(cx)).canvas, theme::DARK.canvas);
        f.keys(cx, "ctrl-tab");
        f.keys(cx, "ctrl-shift-tab");
        // Wrap backwards through all five sections and both footer actions.
        f.keys(cx, "shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab shift-tab");
        activate(cx, "enter");
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_ref().unwrap();
                assert!(p.focus.contains_focused(w, cx));
                assert_eq!(p.picker.as_ref().unwrap().token, *TOKENS.last().unwrap());
                assert!(p.scroll.offset().y < -px(1000.));
            })
            .unwrap();
        f.keys(cx, "escape");
        assert_eq!(f.state(cx), note);
        assert!(!f.path().exists());
    }

    #[gpui::test]
    fn padding_yields_to_the_actual_document_width(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document("other.md".into()), w, cx).unwrap();
                s.sidebar = true;
                s.sidebar_width = 380.;
                cx.notify();
            })
            .unwrap();
        cx.simulate_window_resize(f.view.into(), size(px(488.), px(530.)));
        f.keys(cx, "ctrl-home ctrl-, ctrl-tab");
        f.view
            .update(cx, |s, _, cx| {
                s.settings.as_mut().unwrap().draft.editor.horizontal_padding = 96;
                s.preview(cx);
            })
            .unwrap();
        for keys in ["ctrl-s", "x"] {
            f.keys(cx, keys);
            f.draw(cx);
            f.view
                .update(cx, |s, w, cx| {
                    let editor = s.tabs[s.active].editor().unwrap().read(cx);
                    for position in [0, editor.cursor()] {
                        let bounds = editor.bounds_for_offset(position).unwrap();
                        assert!(
                            bounds.left() >= px(383.) && bounds.right() < w.viewport_size().width,
                            "{bounds:?}"
                        );
                    }
                    assert_eq!(s.preferences.saved.editor.horizontal_padding, 96);
                })
                .unwrap();
        }
    }

    #[gpui::test]
    fn reverted_size_preserves_scroll_when_saving_other_preferences(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-end");
        for _ in 0..3 {
            f.draw(cx);
        }
        let before = f.state(cx);
        f.keys(cx, "ctrl-, ctrl-tab");
        for size in [12, 18] {
            f.view
                .update(cx, |s, _, cx| {
                    let p = s.settings.as_mut().unwrap();
                    p.draft.editor.font_size = size;
                    p.draft.attachments.location = nxmd::attachments::AttachmentLocation::Vault;
                    s.preview(cx);
                })
                .unwrap();
            for _ in 0..3 {
                f.draw(cx);
            }
        }
        f.keys(cx, "ctrl-s");
        for _ in 0..3 {
            f.draw(cx);
        }
        assert!(f.path().exists());
        assert_eq!(f.state(cx), before);
    }

    #[gpui::test]
    fn committed_reflow_follows_only_a_previously_visible_caret(cx: &mut TestAppContext) {
        for visible in [true, false] {
            let f = AppFixture::open(cx);
            f.keys(cx, "ctrl-end");
            for _ in 0..3 {
                f.draw(cx);
            }
            if !visible {
                f.view
                    .update(cx, |s, _, _| {
                        s.document_scroll.set_offset(point(px(0.), px(0.)))
                    })
                    .unwrap();
                f.draw(cx);
            }
            let check = |cx: &mut TestAppContext| {
                f.view
                    .update(cx, |s, _, cx| {
                        let e = s.tabs[s.active].editor().unwrap().read(cx);
                        let rect = e.caret_screen_bounds().unwrap();
                        let viewport = s.document_scroll.bounds();
                        assert_eq!(
                            rect.top() >= viewport.top() && rect.bottom() <= viewport.bottom(),
                            visible,
                            "{rect:?} in {viewport:?}"
                        );
                        assert_eq!(e.cursor(), NOTE.repeat(16).len());
                    })
                    .unwrap();
            };
            check(cx);
            f.keys(cx, "ctrl-, ctrl-tab");
            f.view
                .update(cx, |s, _, cx| {
                    let p = s.settings.as_mut().unwrap();
                    p.draft.editor.font_size = 32;
                    p.draft.editor.line_height = 220;
                    s.preview(cx);
                })
                .unwrap();
            f.draw(cx);
            f.keys(cx, "ctrl-s");
            for _ in 0..4 {
                f.draw(cx);
            }
            check(cx);
        }
    }

    #[gpui::test]
    fn final_close_with_dirty_note_captures_pre_preview_geometry(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-home x");
        f.draw(cx);
        let before = f
            .view
            .update(cx, |s, _, cx| {
                assert!(s.publisher.remembers_views());
                let tab = &s.tabs[s.active];
                assert!(tab.dirty.is_some());
                tab.editor()
                    .unwrap()
                    .read(cx)
                    .view_anchor()
                    .expect("committed layout")
            })
            .unwrap();
        f.keys(cx, "ctrl-,");
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_mut().unwrap();
                p.show_section(Section::Editor, w, cx);
                p.draft.editor.line_height = 210;
                s.preview(cx);
            })
            .unwrap();
        f.draw(cx);
        f.view
            .update(cx, |s, w, cx| {
                let editor = s.tabs[s.active].editor().unwrap();
                assert_ne!(editor.read(cx).view_anchor(), Some(before));
                assert!(s.request_close(w, cx));
                assert!(s.settings.is_none());
                let (_, saved) = Publisher::load(&s.portable).unwrap();
                let caret = saved
                    .caret(
                        s.explorer.identity.as_deref().unwrap(),
                        std::path::Path::new("note.md"),
                    )
                    .unwrap();
                assert_eq!(caret.offset, 1);
                let restored = caret.view.as_ref().expect("eligible bookmark");
                assert_eq!(
                    (restored.anchor, restored.clip, restored.geometry),
                    (before.anchor, before.clip, before.geometry)
                );
            })
            .unwrap();
        assert_eq!(
            std::fs::read(f.dir.path().join("vault/note.md")).unwrap(),
            format!("x{}", NOTE.repeat(16)).as_bytes()
        );
        assert!(!f.path().exists());
    }

    #[gpui::test]
    fn editor_preview_reflows_without_replacing_note_and_cancel_restores_scroll(
        cx: &mut TestAppContext,
    ) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-end x shift-left");
        let before = f.state(cx);
        f.keys(cx, "ctrl-,");
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_mut().unwrap();
                p.show_section(Section::Editor, w, cx);
                p.draft.editor.font_size = 24;
                p.draft.editor.heading_spacing = 28;
                p.draft.editor.line_height = 180;
                p.draft.editor.content_width = 492;
                s.preview(cx);
                assert_eq!(s.appearance.font_size, Some(24.));
                assert_eq!(s.appearance.heading_spacing, 28.);
            })
            .unwrap();
        f.draw(cx);
        f.keys(cx, "escape");
        assert_eq!(f.state(cx), before);
        assert!(!f.path().exists());
        f.keys(cx, "ctrl-z");
        f.view
            .update(cx, |s, _, cx| {
                assert_eq!(s.appearance, EditorAppearance::default());
                assert_eq!(
                    s.tabs[s.active].editor().unwrap().read(cx).committed_text(),
                    NOTE.repeat(16)
                );
            })
            .unwrap();
    }

    #[gpui::test]
    fn editor_and_folder_save_leave_temporary_theme_and_session_independent(
        cx: &mut TestAppContext,
    ) {
        let f = AppFixture::open(cx);
        f.view
            .update(cx, |s, _, cx| {
                s.preferences = Store::load(&s.portable, Some(Preset::Bright));
                s.apply_palette(s.preferences.active(), cx);
            })
            .unwrap();
        f.keys(cx, "ctrl-,");
        let session = f.dir.path().join("data/profile/session.json");
        let workspace_bytes = std::fs::read(&session).unwrap();
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_mut().unwrap();
                p.show_section(Section::Editor, w, cx);
                p.draft.editor.font_size = 22;
                p.draft.attachments.location = nxmd::attachments::AttachmentLocation::VaultFolder;
                p.draft.attachments.folder = "Media/写真".into();
                s.preview(cx);
            })
            .unwrap();
        f.keys(cx, "ctrl-s");
        f.view
            .update(cx, |s, _, cx| {
                assert!(s.settings.is_none());
                assert_eq!(s.appearance.font_size, Some(22.));
                assert_eq!(theme::palette(cx), theme::BRIGHT);
                let reloaded = Store::load(&s.portable, None);
                assert_eq!(reloaded.active(), theme::GRAPHITE);
                assert_eq!(reloaded.saved.editor.font_size, 22);
                assert_eq!(reloaded.saved.attachments.folder, "Media/写真");
                assert!(s.tabs.iter().all(|t| t.dirty.is_none()));
            })
            .unwrap();
        assert_eq!(std::fs::read(session).unwrap(), workspace_bytes);
        assert_eq!(
            std::fs::read(f.dir.path().join("vault/note.md")).unwrap(),
            NOTE.repeat(16).as_bytes()
        );
    }

    #[gpui::test]
    fn veto_keeps_preview_until_cancel(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-end x");
        let note = f.dir.path().join("vault/note.md");
        std::fs::write(&note, "external change").unwrap();
        f.keys(cx, "ctrl-,");
        let preview = f
            .view
            .update(cx, |s, _, cx| {
                let p = s.settings.as_mut().unwrap();
                p.seed(Preset::Bright);
                p.draft.custom.canvas = 0x123456;
                let draft = p.draft.clone();
                s.preview(cx);
                draft
            })
            .unwrap();
        let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
        assert!(!visual.simulate_close());
        f.view
            .update(cx, |s, _, cx| {
                assert_eq!(s.settings.as_ref().unwrap().draft, preview);
                assert_eq!(theme::palette(cx), preview.custom);
            })
            .unwrap();
        assert_eq!(std::fs::read(note).unwrap(), b"external change");
        assert!(!f.path().exists());
        f.keys(cx, "escape");
        assert_eq!(cx.read(|cx| theme::palette(cx)), theme::GRAPHITE);
    }

    #[gpui::test]
    fn accepted_close_restores_override_in_disk_and_recovery_windows(cx: &mut TestAppContext) {
        use nxmd::recovery::{Candidate, Draft, Slot, fingerprint};
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-,");
        f.view
            .update(cx, |s, _, cx| {
                s.settings.as_mut().unwrap().choose(Choice::Dark);
                s.preview(cx);
            })
            .unwrap();
        f.keys(cx, "ctrl-s");
        let original = std::fs::read(f.path()).unwrap();
        assert_eq!(Preferences::parse(&original).unwrap().theme, Choice::Dark);
        let vault = f.dir.path().join("vault");
        let recovery = f.dir.path().join("data/profile/recovery-v1");
        let candidate = Candidate {
            slot: Slot::new(&recovery).unwrap(),
            draft: Draft {
                version: 1,
                vault,
                note: "note.md".into(),
                generation: 2,
                baseline: fingerprint(NOTE.repeat(16).as_bytes()),
                text: "pending draft 東京".into(),
                updated: std::time::SystemTime::now(),
            },
        };
        candidate.slot.checkpoint(&candidate.draft).unwrap();
        let path = std::fs::read_dir(recovery)
            .unwrap()
            .flatten()
            .map(|e| e.path().join("draft.json"))
            .find(|p| p.is_file())
            .unwrap();
        let checkpoint = std::fs::read(&path).unwrap();
        f.view
            .update(cx, |s, _, cx| {
                s.preferences = Store::load(&s.portable, Some(Preset::Bright));
                s.apply_palette(s.preferences.active(), cx);
            })
            .unwrap();
        let owner = f.view.update(cx, |s, _, _| s.portable.clone()).unwrap();
        cx.update(|cx| {
            crate::review::inspect("disk".into(), cx).unwrap();
            crate::review::open(candidate, owner, cx).unwrap();
        });
        let aux = cx
            .windows()
            .into_iter()
            .filter(|w| *w != f.view.into())
            .collect::<Vec<_>>();
        assert_eq!(aux.len(), 2);
        let check = |cx: &mut TestAppContext, expected: Palette| {
            assert_eq!(cx.read(|cx| theme::palette(cx)), expected);
            for &window in &aux {
                cx.update_window(window, |_, w, cx| {
                    w.draw(cx).clear(cx);
                    assert!(
                        w.painted_quads()
                            .iter()
                            .any(|q| q.background == Background::from(rgb(expected.canvas)))
                    );
                })
                .unwrap();
            }
            assert_eq!(std::fs::read(f.path()).unwrap(), original);
            assert_eq!(std::fs::read(&path).unwrap(), checkpoint);
        };
        check(cx, theme::BRIGHT);
        for cancel in [true, false] {
            f.keys(cx, "ctrl-,");
            f.view
                .update(cx, |s, _, cx| {
                    s.settings.as_mut().unwrap().choose(Choice::Graphite);
                    s.preview(cx);
                })
                .unwrap();
            check(cx, theme::GRAPHITE);
            if cancel {
                f.keys(cx, "escape");
            } else {
                let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
                assert!(visual.simulate_close());
                f.view
                    .update(cx, |s, w, _| {
                        assert!(s.settings.is_none());
                        w.remove_window()
                    })
                    .unwrap();
                cx.run_until_parked();
            }
            check(cx, theme::BRIGHT);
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

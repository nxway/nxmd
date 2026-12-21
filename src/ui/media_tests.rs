//! Exercise real paints, async loads and the command path of an image paste.
use super::*;

fn gif() -> Vec<u8> {
    let mut bytes = vec![];
    {
        let mut gif = gif::Encoder::new(&mut bytes, 10, 10, &[255, 0, 0, 0, 0, 255]).unwrap();
        for index in 0..2 {
            gif.write_frame(&gif::Frame {
                width: 10,
                height: 10,
                delay: 5,
                buffer: vec![index; 100].into(),
                ..Default::default()
            })
            .unwrap();
        }
    }
    bytes
}

#[gpui::test]
fn animation_paints_both_embeds_inline_and_viewer_then_stops(cx: &mut TestAppContext) {
    for source in [
        "title\n\n![[a.gif]]",
        "title\n\n![a](a.gif)",
        "title\n\nText ![](a.gif) text",
        "",
    ] {
        // Seed the vault before opening it. An in-flight watcher refresh of
        // a newly created file would be a different owner from the first paint.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("vault");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("a.gif"), gif()).unwrap();
        fs::write(root.join("new.md"), source).unwrap();
        let viewer = source.is_empty();
        let note = if viewer { "a.gif" } else { "new.md" };
        let session = Session {
            vault: Some(root.clone()),
            tabs: vec![note.into()],
            ..Default::default()
        };
        let view = cx.open_window(size(px(780.), px(360.)), |w, cx| {
            Workspace::from_session(
                w,
                cx,
                session,
                Some(Vault::open(&root).unwrap()),
                test_profile(dir.path().join("config")),
            )
        });
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut first = None;
        let mut first_tile = None;
        loop {
            cx.update_window(view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            let done = view
                .update(cx, |s, w, cx| {
                    s.poll_images(cx);
                    let mut store = s.images.borrow_mut();
                    if let Some((_, id)) = store.deadline() {
                        first = Some(id);
                    }
                    if let Some(id) = first {
                        let ImageState::Ready { image, .. } = store.request(ImageKey {
                            note: note.into(),
                            source: if viewer {
                                String::new()
                            } else {
                                "a.gif".into()
                            },
                        }) else {
                            return false;
                        };
                        assert!(w.has_image_atlas_entry(&image));
                        if image.id != id {
                            assert!(!w.has_image_atlas_entry(first_tile.as_deref().unwrap()));
                            assert_eq!(&image.as_bytes(0).unwrap()[..4], &[255, 0, 0, 255]);
                            assert!(store.deadline().is_none());
                            assert_eq!(s.tabs[s.active].generation, 0);
                            return true;
                        }
                        assert_eq!(&image.as_bytes(0).unwrap()[..4], &[0, 0, 255, 255]);
                        first_tile = Some(image);
                    }
                    if first.is_some() {
                        assert!(s.animation_wake.is_some() || s.image_task.is_some());
                    }
                    false
                })
                .unwrap();
            if done {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "no animated paint for {source:?}, first {first:?}"
            );
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(5));
            cx.executor().advance_clock(Duration::from_millis(5));
        }
        assert_eq!(fs::read_to_string(root.join("new.md")).unwrap(), source);
    }
}

#[gpui::test]
fn failed_or_stale_image_import_does_not_replace_selected_source(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    cx.update(zorite_editor::bind_keys);
    let note = "right/A.md";
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document(note.into()), w, cx).unwrap();
        })
        .unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes(f.view.into(), "ctrl-a");
    for attempt in 0..3 {
        f.view
            .update(cx, |s, _, cx| {
                let bytes = if attempt == 0 { vec![1, 2, 3] } else { gif() };
                s.insert_images(vec![(bytes, None)], cx);
                assert!(s.import_busy);
                if attempt == 1 {
                    s.tabs[s.active]
                        .editor()
                        .unwrap()
                        .update(cx, |e, cx| e.set_cursor(2, cx));
                }
            })
            .unwrap();
        cx.run_until_parked();
        f.view
            .update(cx, |s, w, cx| {
                assert!(!s.import_busy);
                let e = s.tabs[s.active].editor().unwrap();
                assert_eq!(s.tabs[s.active].generation, u64::from(attempt == 2));
                if attempt == 0 {
                    assert_eq!(
                        e.update(cx, |e, cx| e
                            .selected_text_range(false, w, cx)
                            .unwrap()
                            .range),
                        0..6
                    );
                }
                if attempt < 2 {
                    assert_eq!(e.read(cx).committed_text(), "second");
                } else {
                    assert_eq!(e.read(cx).committed_text(), "![](image-2.gif)");
                }
            })
            .unwrap();
        cx.simulate_keystrokes(f.view.into(), "ctrl-a");
    }
    cx.simulate_keystrokes(f.view.into(), "ctrl-z");
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(
                s.tabs[s.active].editor().unwrap().read(cx).committed_text(),
                "second"
            );
        })
        .unwrap();
    for i in [1, 2] {
        assert_eq!(
            fs::read(f.dir.path().join(format!("vault/right/image-{i}.gif"))).unwrap(),
            gif()
        );
    }
}

use super::*;

#[gpui::test]
#[ignore = "controlled catalog publication between image paint and dispatch"]
fn torture_image_publication(cx: &mut TestAppContext) {
    for invalidate in [false, true] {
        let f = Fixture::new(cx);
        let root = f.dir.path().join("vault");
        let text = "# A\n![pic](asset.png)\n\n東京";
        fs::write(root.join("item.md"), text).unwrap();
        image::RgbaImage::new(90, 180)
            .save(root.join("asset.png"))
            .unwrap();
        // Synchronize on the actual asset being cataloged before the first paint.
        let start = std::time::Instant::now();
        let initial = loop {
            let ready = f
                .view
                .update(cx, |s, _, _| {
                    let c = s.catalog.as_ref().unwrap().snapshot();
                    (c.ready
                        && c.directories
                            .get(Path::new(""))
                            .is_some_and(|v| v.iter().any(|e| e.path == Path::new("asset.png"))))
                    .then_some(c.image_revision)
                })
                .unwrap();
            if let Some(rev) = ready {
                break rev;
            }
            assert!(start.elapsed() < Duration::from_secs(8));
            std::thread::sleep(Duration::from_millis(5));
        };
        let request = f
            .view
            .update(cx, |s, w, cx| {
                s.poll_images(cx);
                let i = s.navigate(s.document("item.md".into()), w, cx).unwrap().tab;
                s.live_document(i, cx).unwrap().at(text.find('京').unwrap())
            })
            .unwrap();
        acceptance_paint(&f, cx);
        if invalidate {
            // Hold the app thread between input phases while the real watcher publishes.
            // No paint or poll may consume the watcher revision within this barrier.
            f.view
                .update(cx, |s, _, _| {
                    fs::write(
                        root.join("second.png"),
                        fs::read(root.join("asset.png")).unwrap(),
                    )
                    .unwrap();
                    let t = std::time::Instant::now();
                    while s.catalog.as_ref().unwrap().snapshot().image_revision == initial {
                        assert!(t.elapsed() < Duration::from_secs(8));
                        std::thread::sleep(Duration::from_millis(5));
                    }
                })
                .unwrap();
        }
        let (receipt, pending) = f
            .view
            .update(cx, |s, w, cx| {
                let receipt = s.navigate(request, w, cx).unwrap().jump.unwrap();
                s.poll_images(cx);
                (receipt, s.image_task.is_some())
            })
            .unwrap();
        assert_eq!(acceptance_drain_image(&f, "item.md", cx), (90, 180));
        f.frames(cx, &receipt);
        assert_eq!(receipt.status(), JumpStatus::Visible);
        f.view
            .update(cx, |s, _, cx| {
                let tab = &s.tabs[s.active];
                assert_eq!(tab.path, Path::new("item.md"));
                assert!(
                    tab.editor()
                        .unwrap()
                        .read(cx)
                        .has_source_caret_at(text.find('京').unwrap())
                );
                assert_eq!(tab.generation, 0);
            })
            .unwrap();
        assert_eq!(fs::read(root.join("item.md")).unwrap(), text.as_bytes());
        eprintln!(
            "barrier_changed_catalog={invalidate} first_poll_pending={pending} decoded=90x180 receipt=Visible"
        );
    }
}

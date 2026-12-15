// Independent acceptance overlay only. Include within src/ui/navigation_tests.rs.
use super::*;

const ALPHA: &str = "left/A.md";
const BETA: &str = "right/A.md";
const PLAIN: &str = "a\u{301} z 👩‍💻 東京\r\n";
type Handle = WindowHandle<Workspace>;
fn flush(v: Handle, cx: &mut TestAppContext) {
    for _ in 0..8 {
        cx.update_window(v.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx)
        })
        .unwrap();
    }
}

fn reopen(f: &Fixture, cx: &mut TestAppContext) -> Handle {
    let owner = f.view.update(cx, |s, _, _| s.portable.clone()).unwrap();
    let (session, publisher) = Publisher::load(&owner).unwrap();
    let vault = owner.open_vault(session.vault.as_ref().unwrap()).unwrap();
    cx.open_window(size(px(780.), px(360.)), |w, cx| {
        Workspace::start(w, cx, session, Some(vault), owner, publisher)
    })
}

fn place(f: &Fixture, cx: &mut TestAppContext, name: &str, pos: usize, wanted: f32) -> ViewAnchor {
    f.visible(cx, |s, w, cx| {
        s.navigate(s.document(name.into()), w, cx).unwrap();
        s.navigate(s.live_document(s.active, cx).unwrap().at(pos), w, cx)
            .unwrap();
    });
    let y = f
        .view
        .update(cx, |s, _, cx| {
            let e = s.tabs[s.active].editor().unwrap().read(cx);
            let y = e.caret_screen_bounds().unwrap().top();
            let delta = s.document_scroll.bounds().top() + px(wanted) - y;
            (s.document_scroll.bounds().center(), delta)
        })
        .unwrap();
    let v = f.view;
    cx.update_window(v.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                position: y.0,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), y.1)),
                ..Default::default()
            }),
            cx,
        );
    })
    .unwrap();
    flush(v, cx);
    v.update(cx, |s, _, cx| {
        let e = s.tabs[s.active].editor().unwrap().read(cx);
        let y = e.caret_screen_bounds().unwrap().top();
        let actual = y - s.document_scroll.bounds().top();
        assert!(
            (actual - px(wanted)).abs() <= px(1.),
            "wheel missed {actual:?} vs {wanted}"
        );
        assert_eq!(e.cursor(), pos);
        let anchor = e.view_anchor().unwrap();
        assert!(anchor.anchor > 0 && anchor.anchor < pos);
        assert!(anchor.clip > 0 && anchor.clip < 10000);
        anchor
    })
    .unwrap()
}

fn two_notes(cx: &mut TestAppContext) -> (Fixture, ViewAnchor, ViewAnchor) {
    let f = Fixture::new(cx);
    for name in [ALPHA, BETA] {
        fs::write(f.dir.path().join("vault").join(name), PLAIN.repeat(162)).unwrap();
    }
    let a = place(&f, cx, ALPHA, 91 * PLAIN.len(), 81.5);
    let b = place(&f, cx, BETA, 103 * PLAIN.len(), 139.5);
    assert_ne!(a.anchor, b.anchor);
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.request_close(w, cx));
            let key = s.explorer.identity.as_deref().unwrap();
            for (name, expected) in [(ALPHA, a), (BETA, b)] {
                let item = s.publisher.caret(key, Path::new(name)).unwrap();
                assert_eq!(item.view.as_ref().unwrap().anchor, expected.anchor);
                assert_eq!(item.view.as_ref().unwrap().geometry, expected.geometry);
            }
        })
        .unwrap();
    (f, a, b)
}

#[gpui::test]
fn separate_live_wheel_departures_reopen_idle_and_lazy(cx: &mut TestAppContext) {
    let (f, a, b) = two_notes(cx);
    let v = reopen(&f, cx);
    flush(v, cx);
    v.update(cx, |s, w, cx| {
        assert_eq!(s.active, 1);
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0));
        let ed = s.tabs[1].editor().unwrap().read(cx);
        assert!(ed.has_source_caret_at(103 * PLAIN.len()) && ed.view_matches(b, w));
        assert!(s.navigation.is_none());
        assert!(!s.history.available(true) && !s.history.available(false));
        s.navigate(s.document(ALPHA.into()), w, cx).unwrap();
    })
    .unwrap();
    flush(v, cx);
    v.update(cx, |s, w, cx| {
        assert_eq!(s.active, 0);
        let ed = s.tabs[0].editor().unwrap().read(cx);
        assert!(ed.has_source_caret_at(91 * PLAIN.len()) && ed.view_matches(a, w));
        assert!(s.navigation.is_none());
        assert!(s.history.available(false) && !s.history.available(true));
        assert!(!s.capture_all_carets(cx));
        assert!(s.request_close(w, cx));
        for (i, name) in [ALPHA, BETA].iter().enumerate() {
            assert_eq!(s.tabs[i].generation, 0);
            assert!(s.tabs[i].slot.is_none() && s.tabs[i].dirty.is_none());
            assert_eq!(
                fs::read(f.dir.path().join("vault").join(name)).unwrap(),
                PLAIN.repeat(162).as_bytes()
            );
        }
    })
    .unwrap();
}

#[gpui::test]
fn live_wheel_wins_before_delayed_refinement(cx: &mut TestAppContext) {
    let (f, _, _) = two_notes(cx);
    let v = reopen(&f, cx);
    flush(v, cx);
    // Hold deferred presentation while the document accepts real GPUI wheel input.
    let (receipt, center) = v
        .update(cx, |s, w, cx| {
            s.frame_queued = true;
            s.navigate(s.document(ALPHA.into()), w, cx).unwrap();
            let p = s.navigation.as_ref().unwrap();
            assert!(p.viewport.is_some());
            (
                JumpReceipt(p.result.clone()),
                s.document_scroll.bounds().center(),
            )
        })
        .unwrap();
    flush(v, cx);
    assert_eq!(receipt.status(), JumpStatus::AwaitingLayout);
    cx.update_window(v.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                position: center,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), -px(65.))),
                ..Default::default()
            }),
            cx,
        );
    })
    .unwrap();
    let after = v
        .update(cx, |s, _, _| {
            s.frame_queued = false;
            assert!(s.navigation.is_none());
            assert_eq!(receipt.status(), JumpStatus::Cancelled);
            s.document_scroll.offset()
        })
        .unwrap();
    flush(v, cx);
    v.update(cx, |s, w, cx| {
        assert_eq!(s.document_scroll.offset(), after);
        assert!(
            s.tabs[0]
                .editor()
                .unwrap()
                .read(cx)
                .has_source_caret_at(91 * PLAIN.len())
        );
        assert!(s.tabs.iter().all(|t| t.generation == 0 && t.slot.is_none()));
        assert!(s.request_close(w, cx));
    })
    .unwrap();
}

#[gpui::test]
fn forged_anchor_must_fall_back_without_adjustment(cx: &mut TestAppContext) {
    let (f, _, b) = two_notes(cx);
    let v = reopen(&f, cx);
    flush(v, cx);
    v.update(cx, |s, w, cx| {
        let entity = s.tabs[1].editor().unwrap().clone();
        assert!(entity.read(cx).view_matches(b, w));
        let start = s.document_scroll.offset();
        let bad = [
            ViewAnchor {
                anchor: b.anchor + 1,
                ..b
            }, // between a and its combining mark
            ViewAnchor {
                anchor: b.anchor + 2,
                ..b
            }, // continuation byte
            ViewAnchor {
                anchor: b.anchor - 1,
                ..b
            }, // middle of CRLF
            ViewAnchor { clip: -15000, ..b }, // not the first visible row
        ];
        for item in bad {
            assert!(
                !entity.update(cx, |e, cx| e.refine_view(item, w, cx)),
                "accepted forged {item:?}"
            );
            assert_eq!(s.document_scroll.offset(), start);
        }
        assert!(s.request_close(w, cx));
    })
    .unwrap();
}

#[gpui::test]
fn dormant_same_content_new_inode_not_eligible(cx: &mut TestAppContext) {
    let (f, _, b) = two_notes(cx);
    let v = reopen(&f, cx);
    flush(v, cx);
    let file = f.dir.path().join("vault").join(ALPHA);
    fs::rename(&file, file.with_extension("old")).unwrap();
    fs::write(&file, PLAIN.repeat(162)).unwrap();
    v.update(cx, |s, w, cx| {
        assert!(s.tabs[1].editor().unwrap().read(cx).view_matches(b, w));
        s.navigate(s.document(ALPHA.into()), w, cx).unwrap();
        assert!(s.navigation.is_none());
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0));
    })
    .unwrap();
    flush(v, cx);
    v.update(cx, |s, w, cx| {
        assert!(s.navigation.is_none());
        assert!(s.tabs[0].editor().unwrap().read(cx).has_source_caret_at(0));
        assert!(s.request_close(w, cx));
    })
    .unwrap();
}

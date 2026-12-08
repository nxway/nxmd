use super::*;

// Count actual post-render callbacks, including GPUI draws processed within
// one test-window update. Fail promptly if an update keeps scheduling itself.
thread_local! { static REVEALS: Cell<Option<usize>> = const { Cell::new(None) }; }
pub(in crate::ui::navigation) fn count_reveal() {
    if let Some(n) = REVEALS.get() {
        assert!(n < 16, "navigation kept scheduling new reveal work");
        REVEALS.set(Some(n + 1));
    }
}

fn acceptance_paint(f: &Fixture, cx: &mut TestAppContext) {
    cx.update_window(f.view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
}

fn acceptance_drain_image(f: &Fixture, note: &str, cx: &mut TestAppContext) -> (u32, u32) {
    let asset = dunce::canonicalize(
        f.dir
            .path()
            .join("vault")
            .join(Path::new(note).parent().unwrap())
            .join("asset.png"),
    )
    .unwrap();
    for _ in 0..80 {
        acceptance_paint(f, cx);
        let ready = f
            .view
            .update(cx, |s, _, cx| {
                s.poll_images(cx);
                if !s.images.borrow().known_paths().contains(&asset) {
                    return None;
                }
                match s.images.borrow_mut().request(ImageKey {
                    note: note.into(),
                    source: "asset.png".into(),
                }) {
                    ImageState::Ready { size, .. } => Some(size),
                    _ => None,
                }
            })
            .unwrap();
        if let Some(size) = ready {
            return size;
        }
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Fixture PNG did not decode");
}

#[gpui::test]
fn acceptance_tall_decoded_image_terminates(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let vault = f.dir.path().join("vault");
    image::RgbaImage::new(160, 980)
        .save(vault.join("asset.png"))
        .unwrap();
    let source = format!(
        "{}![image](asset.png)\n{}",
        "before\n".repeat(8),
        "after\n".repeat(50)
    );
    fs::write(vault.join("tall.md"), &source).unwrap();
    let at = source.find("![").unwrap();
    let live = f
        .view
        .update(cx, |s, w, cx| {
            let idx = s.navigate(s.document("tall.md".into()), w, cx).unwrap().tab;
            s.live_document(idx, cx).unwrap()
        })
        .unwrap();
    assert_eq!(acceptance_drain_image(&f, "tall.md", cx), (160, 980));
    let before = f
        .view
        .update(cx, |s, _, _| s.document_scroll.offset())
        .unwrap();
    REVEALS.set(Some(0));
    let receipt = f.jump(live.at(at), cx);
    f.frames(cx, &receipt);
    assert_eq!(receipt.status(), JumpStatus::Unavailable);
    let count = REVEALS.get().unwrap();
    assert!((1..=3).contains(&count));
    for _ in 0..8 {
        acceptance_paint(&f, cx);
    }
    assert_eq!(REVEALS.replace(None), Some(count));
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.navigation.is_none());
            assert_eq!(s.document_scroll.offset(), before);
            assert_eq!(s.tabs[s.active].generation, 0);
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(s.tabs[s.active].generation, 0);
            assert_eq!(s.tabs[s.active].editor().unwrap().read(cx).text(), source);
        })
        .unwrap();
    // A terminal Unavailable receipt never becomes a departure, even if the
    // logical caret still points into the oversized image on the next visit.
    f.view.update(cx, |s,w,cx| {
        assert!(!s.history.available(false));
        s.navigate(s.document("right/A.md".into()),w,cx).unwrap();
    }).unwrap();
    f.visible(cx, |s,w,cx| s.travel_history(false,w,cx));
    f.view.update(cx, |s,_,cx| {
        assert!(s.tabs[s.active].editor().unwrap().read(cx).has_source_caret_at(0));
        assert!(!s.history.available(false));
    }).unwrap();
    eprintln!(
        "Oversized caret: {count} reveal checks, zero scrolls, zero further checks over eight paints."
    );
}

#[gpui::test]
fn acceptance_decode_then_revisit_same_position(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let vault = f.dir.path().join("vault");
    image::RgbaImage::new(90, 180)
        .save(vault.join("asset.png"))
        .unwrap();
    let src = format!(
        "{}![pic](asset.png)\n**東京** text\n{}",
        "before\n".repeat(19),
        "after\n".repeat(20)
    );
    let at = src.find('京').unwrap();
    fs::write(vault.join("asset-note.md"), &src).unwrap();
    let (token, editor) = f
        .view
        .update(cx, |s, w, cx| {
            for _ in 0..200 {
                if s.catalog.as_ref().unwrap().snapshot().ready {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            s.poll_images(cx);
            let i = s
                .navigate(s.document("asset-note.md".into()), w, cx)
                .unwrap()
                .tab;
            (
                s.live_document(i, cx).unwrap(),
                s.tabs[i].editor().unwrap().clone(),
            )
        })
        .unwrap();
    acceptance_paint(&f, cx);
    let receipt = f
        .view
        .update(cx, |s, w, cx| {
            let r = s.navigate(token.at(at), w, cx).unwrap().jump.unwrap();
            s.poll_images(cx);
            assert!(s.image_task.is_some());
            assert_eq!(r.status(), JumpStatus::AwaitingLayout);
            r
        })
        .unwrap();
    f.frames(cx, &receipt);
    f.view
        .update(cx, |s, _, cx| {
            let b = editor.read(cx).bounds_for_offset(at).unwrap();
            eprintln!(
                "first receipt {:?}, image job pending={}, caret={:?}, viewport={:?}",
                receipt.status(),
                s.image_task.is_some(),
                b,
                s.document_scroll.bounds()
            );
            assert_eq!(receipt.status(), JumpStatus::Visible);
            assert!(s.document_scroll.bounds().contains(&b.center()));
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(acceptance_drain_image(&f, "asset-note.md", cx), (90, 180));
    REVEALS.set(Some(0));
    let new = f.jump(token.at(at), cx);
    f.frames(cx, &new);
    assert_eq!(new.status(), JumpStatus::Visible);
    let attempts = REVEALS.replace(None).unwrap();
    assert!((1..=6).contains(&attempts));
    eprintln!("Post-decode caret: visible after {attempts} checks.");
    f.view
        .update(cx, |s, w, cx| {
            editor.update(cx, |e, cx| {
                let caret = e.bounds_for_offset(at).unwrap();
                assert!(
                    s.document_scroll.bounds().contains(&caret.center()),
                    "after image ready, reported visible at {:?}, actual viewport {:?}",
                    caret,
                    s.document_scroll.bounds()
                );
                assert_eq!(
                    e.character_index_for_point(point(caret.left(), caret.center().y), w, cx),
                    Some(src[..at].encode_utf16().count())
                );
            });
        })
        .unwrap();
}

fn alias_dir(link: &Path, target: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(
        std::process::Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .status()
            .unwrap()
            .success()
    );
}

// Direct file symlink on Unix; an unprivileged directory junction on Windows.
fn alias_note(root: &Path, directory: &str) -> PathBuf {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join(directory).join("A.md"), root.join("alias")).unwrap();
        PathBuf::from("alias")
    }
    #[cfg(windows)]
    {
        alias_dir(&root.join("alias"), &root.join(directory));
        PathBuf::from("alias/A.md")
    }
}

fn remove_alias(link: &Path) {
    #[cfg(unix)]
    fs::remove_file(link).unwrap();
    #[cfg(windows)]
    fs::remove_dir(link).unwrap();
}

#[gpui::test]
fn acceptance_file_snapshot_alias_target_changed(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let root = f.dir.path().join("vault");
    let alias = root.join("alias");
    let reader = f
        .view
        .update(cx, |s, _, _| s.snapshot_reader().unwrap())
        .unwrap();
    let bytes = fs::read(root.join("left/A.md")).unwrap();
    for identical in [true, false] {
        let replacement: &[u8] = if identical { &bytes } else { b"different" };
        fs::write(root.join("right/A.md"), replacement).unwrap();
        let spelling = alias_note(&root, "left");
        let snapshot = reader.read(&spelling).unwrap();
        assert_eq!(snapshot.text().as_bytes(), bytes);
        remove_alias(&alias);
        alias_note(&root, "right");
        let receipt = f.jump(snapshot.at(5), cx);
        f.frames(cx, &receipt);
        assert_eq!(receipt.status(), JumpStatus::Visible);
        f.view
            .update(cx, |s, w, cx| {
                assert_eq!(s.tabs[s.active].path, Path::new("left/A.md"));
                assert!(
                    s.navigate(s.document("left/./A.md".into()), w, cx)
                        .unwrap()
                        .reused
                );
                s.close_index(s.active, w, cx);
            })
            .unwrap();
        remove_alias(&alias);
    }
    let snapshot = reader.read(Path::new("left/A.md")).unwrap();
    fs::rename(root.join("left"), root.join("moved")).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            assert!(matches!(
                s.navigate(snapshot.at(0), w, cx),
                Err(NavigationError::Missing)
            ));
        })
        .unwrap();
    // Even the frozen canonical path can later become an alias.
    alias_dir(&root.join("left"), &root.join("moved"));
    f.view
        .update(cx, |s, w, cx| {
            assert!(matches!(
                s.navigate(snapshot.at(0), w, cx),
                Err(NavigationError::Stale)
            ));
            s.install_vault(Vault::open(&root).unwrap(), w, cx);
            assert!(matches!(
                s.navigate(snapshot.at(0), w, cx),
                Err(NavigationError::PreviousVault)
            ));
            assert!(s.tabs.is_empty());
        })
        .unwrap();
    remove_alias(&root.join("left"));
}

#[gpui::test]
fn file_snapshot_uses_exact_committed_bytes(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let path = f.dir.path().join("vault/bom.md");
    let source = "\u{feff}original\r\n**東京**\ne\u{301} 👩‍💻";
    fs::write(&path, source).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            let reader = s.snapshot_reader().unwrap();
            let saved = reader.read(Path::new("bom.md")).unwrap();
            assert_eq!(saved.text().as_bytes(), source.as_bytes());
            let opened = s
                .navigate(saved.at(source.find('東').unwrap()), w, cx)
                .unwrap();
            let ed = s.tabs[opened.tab].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.replace_range(0..0, "unsaved ", cx));
            fs::remove_file(&path).unwrap();
            assert!(matches!(
                s.navigate(saved.at(0), w, cx),
                Err(NavigationError::Stale)
            ));
            let opened = s.navigate(s.document("bom.md".into()), w, cx).unwrap();
            assert!(opened.reused);
            assert_eq!(ed.read(cx).committed_text(), format!("unsaved {source}"));
            assert!(reader.read(Path::new("../outside.md")).is_err());
        })
        .unwrap();
}

#[gpui::test]
fn cancelled_jump_leaves_history_and_durable_generation_alone(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let (receipt, editor, old) = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let ed = s.tabs[i].editor().unwrap().clone();
            let src = ed.read(cx).text().to_owned();
            let receipt = s
                .navigate(s.live_document(i, cx).unwrap().at(0), w, cx)
                .unwrap()
                .jump
                .unwrap();
            ed.update(cx, |e, cx| assert!(e.place_source_caret(1, cx)));
            (receipt, ed, src)
        })
        .unwrap();
    f.frames(cx, &receipt);
    assert_eq!(receipt.status(), JumpStatus::Cancelled);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs[s.active].generation, 0);
            w.dispatch_action(Box::new(zorite_editor::Undo), cx);
        })
        .unwrap();
    f.view
        .update(cx, |s, _, cx| {
            assert_eq!(editor.read(cx).text(), old);
            assert_eq!(s.tabs[s.active].generation, 0);
        })
        .unwrap();
}

#[path = "../../scripts/diagnostics/image-publication.rs"]
mod diagnostic_publication;

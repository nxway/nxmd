use super::*;
use core::prelude::v1::test;
use gpui::EntityInputHandler;
use std::fs;

const LEFT: &str = "Straße · 東京 · café · 👩‍💻\r\n**Straße**\r\n";
const RIGHT: &str = "| key | value |\n| --- | --- |\n| Привет | Straße |";
pub(super) struct Fixture {
    temp: tempfile::TempDir,
    root: PathBuf,
    pub(super) view: WindowHandle<Workspace>,
}
impl Fixture {
    pub(super) fn new(cx: &mut TestAppContext) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("vault");
        for (dir, bytes) in [("left", LEFT), ("right", RIGHT), (".nxmd-trash", LEFT)] {
            fs::create_dir_all(root.join(dir)).unwrap();
            fs::write(root.join(dir).join("A.md"), bytes).unwrap();
        }
        fs::write(root.join("invalid.md"), [0xff]).unwrap();
        fs::write(root.join("dense.md"), "x".repeat(900)).unwrap();
        fs::write(root.join("image.png"), LEFT).unwrap();
        fs::File::create(root.join("large.md"))
            .unwrap()
            .set_len(FILE_LIMIT as u64 + 1)
            .unwrap();
        let profile =
            Rc::new(nxmd::portable::Portable::acquire(temp.path().join("portable")).unwrap());
        profile.prepare().unwrap();
        cx.update(|cx| {
            zorite_editor::bind_keys(cx);
            crate::ui::bind_workspace_keys(cx);
        });
        let view = cx.open_window(size(px(860.), px(520.)), |w, cx| {
            Workspace::from_session(
                w,
                cx,
                Session::default(),
                Some(Vault::open(&root).unwrap()),
                profile,
            )
        });
        let end = Instant::now() + Duration::from_secs(8);
        while !view
            .update(cx, |s, _, _| s.catalog.as_ref().unwrap().snapshot().ready)
            .unwrap()
        {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(5));
        }
        Self { temp, root, view }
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
    fn query(&self, cx: &mut TestAppContext, q: &str) {
        self.keys(cx, "ctrl-shift-f");
        cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(q.into())));
        self.keys(cx, "ctrl-a ctrl-v");
    }
    fn settle(&self, cx: &mut TestAppContext) {
        for _ in 0..5 {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(85));
            cx.run_until_parked();
            self.draw(cx);
            if self
                .view
                .update(cx, |s, _, _| {
                    s.vault_search.as_ref().is_none_or(|p| !p.running)
                })
                .unwrap()
            {
                return;
            }
        }
        panic!("Vault worker did not retire")
    }
    fn check(&self, cx: &mut TestAppContext, q: &str, matches: usize) {
        self.query(cx, q);
        self.settle(cx);
        self.view
            .update(cx, |s, _, _| {
                let p = s.vault_search.as_ref().unwrap();
                assert_eq!(p.counts.matches, matches, "{q}");
                assert_eq!(p.counts.skipped, 2);
                assert_eq!(p.hits.len(), matches.min(ROW_LIMIT));
                if q == "👩" {
                    let h = &p.hits[0];
                    assert_eq!(&h.snippet[h.ink.clone()], "👩‍💻");
                }
            })
            .unwrap();
    }
}

#[gpui::test]
fn vault_search_catalog_matching_caps_and_projected_navigation(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    for (q, count) in [
        ("strasse", 3),
        ("CAFE", 0),
        ("CAFÉ", 1),
        ("привет", 1),
        ("東京", 1),
        ("👩‍💻", 1),
        ("👩", 1),
        ("**", 2),
        ("x", 900),
    ] {
        f.check(cx, q, count);
    }
    f.check(cx, "strasse", 3);
    f.view
        .update(cx, |s, w, cx| {
            let p = s.vault_search.as_ref().unwrap();
            assert_eq!(p.hits.iter().map(|h| h.line).collect::<Vec<_>>(), [1, 2, 3]);
            assert_eq!(&p.hits[1].snippet[p.hits[1].ink.clone()], "Straße");
            assert_ne!(p.hits[0].path, p.hits[2].path);
            assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
    f.keys(cx, "down down enter");
    cx.run_until_parked();
    for _ in 0..8 {
        f.draw(cx);
        cx.run_until_parked();
    }
    f.view
        .update(cx, |s, _, cx| {
            let tab = &s.tabs[s.active];
            assert_eq!(tab.path, Path::new("right/A.md"));
            assert_eq!(tab.generation, 0);
            assert_eq!(tab.editor().unwrap().read(cx).committed_text(), RIGHT);
            assert_eq!(
                s.vault_search
                    .as_ref()
                    .unwrap()
                    .decorated
                    .as_ref()
                    .unwrap()
                    .2
                    .status(),
                JumpStatus::Visible
            );
        })
        .unwrap();
    assert_eq!(
        fs::read(f.root.join("right/A.md")).unwrap(),
        RIGHT.as_bytes()
    );
}

#[gpui::test]
fn vault_search_rejects_stale_disk_and_superseded_publications(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    for operation in ["replace", "rename", "delete"] {
        fs::write(f.root.join("left/A.md"), LEFT).unwrap();
        f.check(cx, "strasse", 3);
        match operation {
            "delete" => fs::remove_file(f.root.join("left/A.md")).unwrap(),
            "rename" => fs::rename(f.root.join("left/A.md"), f.root.join("left/tmp")).unwrap(),
            _ => fs::write(f.root.join("left/A.md"), "completely different bytes").unwrap(),
        }
        f.keys(cx, "enter");
        cx.run_until_parked();
        f.draw(cx);
        f.view
            .update(cx, |s, _, _| {
                assert!(s.tabs.is_empty());
                assert!(
                    s.vault_search
                        .as_ref()
                        .unwrap()
                        .message
                        .as_deref()
                        .is_some_and(|s| s.contains("unavailable"))
                );
            })
            .unwrap();
    }
    f.query(cx, "x");
    let (t, weak) = f
        .view
        .update(cx, |s, _, _| {
            let p = s.vault_search.as_ref().unwrap();
            (p.ticket.clone(), p.field.downgrade())
        })
        .unwrap();
    f.query(cx, "東京");
    assert!(t.load(Ordering::Relaxed));
    f.view
        .update(cx, |s, _, cx| {
            s.stop_search(cx);
            s.publish_search(
                &t,
                Batch {
                    counts: Counts {
                        files: 999,
                        matches: 0,
                        skipped: 0,
                    },
                    hits: vec![],
                },
                true,
                cx,
            );
            assert_eq!(s.vault_search.as_ref().unwrap().counts.files, 0);
        })
        .unwrap();
    let next = f.temp.path().join("another");
    fs::create_dir(&next).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.install_vault(Vault::open(&next).unwrap(), w, cx)
        })
        .unwrap();
    f.settle(cx);
    assert!(weak.upgrade().is_none());
    f.view
        .update(cx, |s, _, _| {
            assert!(s.search_worker.is_none() && s.vault_search.is_none())
        })
        .unwrap();
}

#[gpui::test]
fn vault_search_missing_dirty_authority_and_composition(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let ed = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let ed = s.tabs[i].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.replace_range(0..LEFT.len(), "draft 東京", cx));
            fs::remove_file(f.root.join("left/A.md")).unwrap();
            assert!(s.checkpoint_now(i, cx).is_ok());
            ed
        })
        .unwrap();
    f.check(cx, "strasse", 1);
    f.check(cx, "draft", 1);
    let slot = f
        .view
        .update(cx, |s, _, _| s.tabs[s.active].generation)
        .unwrap();
    f.keys(cx, "enter");
    f.draw(cx);
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(s.tabs.len(), 1);
            assert_eq!(s.tabs[0].editor(), Some(&ed));
            assert_eq!(s.tabs[0].generation, slot);
            ed.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "provisional", None, w, cx)
            });
            s.sync_vault_search(false, cx);
        })
        .unwrap();
    f.settle(cx);
    f.view
        .update(cx, |s, _, _| {
            let p = s.vault_search.as_ref().unwrap();
            assert_eq!(p.counts.matches, 0);
            assert!(p.counts.skipped >= 3);
        })
        .unwrap();
    assert!(!f.root.join("left/A.md").exists());
    f.view
        .update(cx, |_, w, cx| ed.update(cx, |e, cx| e.unmark_text(w, cx)))
        .unwrap();
    f.query(cx, "provisional");
    f.settle(cx);
    f.keys(cx, "ctrl-p");
    f.draw(cx);
    f.view
        .update(cx, |s, _, _| {
            assert!(s.quick_open.is_some() && s.vault_search.is_none())
        })
        .unwrap();
}

#[cfg(unix)]
#[test]
fn redirected_catalog_aliases_cannot_supply_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("vault");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("ok.md"), "ok").unwrap();
    fs::write(temp.path().join("outside.md"), "outside").unwrap();
    let vault = Vault::open(&root).unwrap();
    for target in [root.join("ok.md"), temp.path().join("outside.md")] {
        std::os::unix::fs::symlink(target, root.join("old.md")).unwrap();
        assert!(
            vault
                .read_catalog_snapshot(Path::new("old.md"), FILE_LIMIT)
                .is_err()
        );
        fs::remove_file(root.join("old.md")).unwrap();
    }
}

#[gpui::test]
fn vault_search_revisions_conflicts_and_durable_draft(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let ed = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            s.tabs[i].editor().unwrap().clone()
        })
        .unwrap();
    f.view
        .update(cx, |_, _, cx| {
            ed.update(cx, |e, cx| e.replace_range(0..LEFT.len(), "one token", cx))
        })
        .unwrap();
    fs::write(f.root.join("left/A.md"), "external token disk-only").unwrap();
    let draft = f
        .view
        .update(cx, |s, _, cx| {
            assert!(!s.save_tab(0, cx));
            assert!(s.tabs[0].issue.is_some());
            assert_eq!(s.tabs[0].generation, s.tabs[0].checkpoint);
            fs::read_dir(s.recovery_root())
                .unwrap()
                .map(|e| e.unwrap().path().join("draft.json"))
                .find(|p| p.is_file())
                .unwrap()
        })
        .unwrap();
    let before = fs::read(&draft).unwrap();
    f.check(cx, "disk-only", 0);
    f.check(cx, "token", 1);
    let (ticket, stale) = f
        .view
        .update(cx, |s, _, _| {
            let p = s.vault_search.as_ref().unwrap();
            (p.ticket.clone(), p.hits[0].request.clone())
        })
        .unwrap();
    assert_eq!(fs::read(&draft).unwrap(), before);
    f.view
        .update(cx, |_, _, cx| {
            ed.update(cx, |e, cx| e.replace_range(0..3, "two", cx))
        })
        .unwrap();
    f.view
        .update(cx, |s, w, cx| {
            assert!(matches!(
                s.navigate(stale, w, cx),
                Err(NavigationError::Stale)
            ));
            s.activate_search(&ticket, 0, w, cx);
            assert!(ticket.load(Ordering::Relaxed));
            assert!(s.navigation.is_none());
        })
        .unwrap();
    f.settle(cx);
    f.keys(cx, "escape");
    f.keys(cx, "ctrl-z");
    assert_eq!(
        f.view
            .update(cx, |_, _, cx| ed.read(cx).committed_text().to_owned())
            .unwrap(),
        "one token"
    );
    assert_eq!(
        fs::read(f.root.join("left/A.md")).unwrap(),
        b"external token disk-only"
    );
}

#[cfg(unix)]
#[gpui::test]
fn vault_search_access_denied_is_an_incomplete_result(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(cx);
    let path = f.root.join("right/A.md");
    let original = fs::metadata(&path).unwrap().permissions();
    fs::set_permissions(&path, fs::Permissions::from_mode(0)).unwrap();
    // Privileged test hosts may bypass mode bits. Exercise the denial on
    // ordinary accounts and leave the executable Windows controls independent.
    if fs::File::open(&path).is_err() {
        f.query(cx, "strasse");
        f.settle(cx);
        f.view
            .update(cx, |s, _, _| {
                let p = s.vault_search.as_ref().unwrap();
                assert_eq!(p.counts.matches, 2);
                assert_eq!(p.counts.skipped, 3);
            })
            .unwrap();
    }
    fs::set_permissions(path, original).unwrap();
}

#[gpui::test]
fn vault_search_reveal_retires_if_the_user_moves_before_paint(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let ed = f
        .view
        .update(cx, |s, w, cx| {
            let i = s
                .navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab;
            s.tabs[i].editor().unwrap().clone()
        })
        .unwrap();
    f.view
        .update(cx, |_, _, cx| {
            ed.update(cx, |e, cx| e.replace_range(0..0, "draft ", cx))
        })
        .unwrap();
    f.check(cx, "strasse", 3);
    let receipt = f
        .view
        .update(cx, |s, w, cx| {
            let t = s.vault_search.as_ref().unwrap().ticket.clone();
            s.activate_search(&t, 0, w, cx);
            let receipt = s
                .vault_search
                .as_ref()
                .unwrap()
                .decorated
                .as_ref()
                .unwrap()
                .2
                .clone();
            ed.update(cx, |e, cx| e.set_cursor(0, cx));
            receipt
        })
        .unwrap();
    for _ in 0..3 {
        f.draw(cx);
        cx.run_until_parked();
    }
    assert_eq!(receipt.status(), JumpStatus::Cancelled);
}

mod activation;
mod focus;

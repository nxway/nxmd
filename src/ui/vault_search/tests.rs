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

#[gpui::test]
fn ia_disk_activation_retired_by_query_vault_and_dismiss(cx: &mut TestAppContext) {
    for mode in ["query","vault","dismiss","refresh","tab"] {
        let f=Fixture::new(cx); f.check(cx,"strasse",3);
        let alt=f.temp.path().join("elsewhere");
        fs::create_dir(&alt).unwrap();
        fs::write(alt.join("A.md"),LEFT).unwrap();
        f.view.update(cx,|s,w,cx|{
            let p=s.vault_search.as_ref().unwrap();
            let ticket=p.ticket.clone();
            let field=p.field.clone();
            s.activate_search(&ticket,2,w,cx);
            assert!(s.search_open.is_some());
            match mode {
                "query"=>{field.update(cx,|e,cx|e.set_text("東京",cx));s.sync_vault_search(false,cx);}
                "vault"=>s.install_vault(Vault::open(&alt).unwrap(),w,cx),
                "dismiss"=>s.dismiss_vault_search(cx),
                "refresh"=>{s.sync_vault_search(true,cx);s.sync_vault_search(true,cx);}
                _=>{s.navigate(s.document("left/A.md".into()),w,cx).unwrap();}
            }
        }).unwrap();
        cx.run_until_parked(); f.settle(cx);
        f.view.update(cx,|s,_,_|{
            assert!(s.search_open.is_none()); assert!(s.navigation.is_none());
            assert!(s.tabs.iter().all(|t|t.path!=Path::new("right/A.md")),"{mode}");
            if mode=="query" {assert_eq!(s.vault_search.as_ref().unwrap().counts.matches,1);}
            if matches!(mode,"vault"|"dismiss"){assert!(s.vault_search.is_none());}
        }).unwrap();
    }
}

#[gpui::test]
fn ia_newer_result_activation_while_first_disk_read_pending(cx: &mut TestAppContext) {
    let f=Fixture::new(cx); f.check(cx,"strasse",3);
    f.view.update(cx,|s,w,cx|{
        let p=s.vault_search.as_ref().unwrap();let token=p.ticket.clone();
        assert_eq!(&*p.hits[0].path,Path::new("left/A.md"));
        assert_eq!(&*p.hits[2].path,Path::new("right/A.md"));
        s.activate_search(&token,0,w,cx);
        assert!(s.search_open.is_some());
        // Both normal row click handlers call this method. Queue gesture B while A's read is pending.
        s.activate_search(&token,2,w,cx);
    }).unwrap();
    cx.run_until_parked(); f.draw(cx);
    f.view.update(cx,|s,_,_|{
        assert_eq!(s.tabs[s.active].path,Path::new("right/A.md"),"The second result was the last explicit activation");
    }).unwrap();
}

#[gpui::test]
fn ia_autosave_transition_and_cancel_refresh_boundaries(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);
    let ed=f.view.update(cx,|s,w,cx|{
        let i=s.navigate(s.document("right/A.md".into()),w,cx).unwrap().tab;
        s.tabs[i].editor().unwrap().clone()
    }).unwrap();
    f.view.update(cx,|_,_,cx|ed.update(cx,|e,cx|e.replace_range(0..0,"unique-IA\r\n",cx))).unwrap();
    f.query(cx,"unique-IA"); f.settle(cx);
    f.view.update(cx,|s,_,cx|{
        let p=s.vault_search.as_ref().unwrap();
        assert!(!p.hits[0].disk);let t=p.ticket.clone();
        s.tabs[0].dirty=Some(Instant::now()-Duration::from_secs(2));
        s.tick(cx);
        assert!(s.tabs[0].dirty.is_none());s.sync_vault_search(false,cx);
        assert!(t.load(Ordering::Relaxed));
    }).unwrap();
    f.settle(cx);
    f.view.update(cx,|s,_,cx|{
        let p=s.vault_search.as_ref().unwrap();assert_eq!(p.counts.matches,1);assert!(p.hits[0].disk);
        assert_eq!(p.hits[0].range,0..9);
        let t=p.ticket.clone();s.stop_search(cx);s.sync_vault_search(true,cx);assert!(t.load(Ordering::Relaxed));
    }).unwrap();f.settle(cx);
    let disk=fs::read(f.root.join("right/A.md")).unwrap();assert_eq!(disk,format!("unique-IA\r\n{RIGHT}").as_bytes());
    for (q,too_long) in [("я".repeat(2048),false),("я".repeat(2048)+"x",true)]{
        f.query(cx,&q);f.settle(cx);
        f.view.update(cx,|s,_,_|{
            let p=s.vault_search.as_ref().unwrap();assert_eq!(p.message.as_deref()==Some("Query exceeds 4 KiB"),too_long);
            assert_eq!(p.counts.files==0,too_long);
        }).unwrap();
    }
}

#[gpui::test]
fn ia_hidden_table_rule_exposes_truthful_reveal_status(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);f.check(cx,"---",2);
    f.keys(cx,"enter");cx.run_until_parked();
    for _ in 0..10 {f.draw(cx);cx.run_until_parked();}
    f.view.update(cx,|s,w,cx|{
        let p=s.vault_search.as_ref().unwrap();let e=s.tabs[s.active].editor().unwrap().read(cx);
        eprintln!("hidden table rule receipt {:?} projection {:?}",p.decorated.as_ref().unwrap().2.status(),e.find_ink(w));
        assert_eq!(p.decorated.as_ref().unwrap().2.status(),JumpStatus::Visible);
        assert_eq!(e.find_ink(w),Some(zorite_editor::FindInk::Readable));
        assert!(e.has_source_caret_at(RIGHT.find("---").unwrap()));assert_eq!(s.tabs[s.active].generation,0);
    }).unwrap();
    f.query(cx,"|");f.settle(cx);
    f.view.update(cx,|s,w,cx|{
        let p=s.vault_search.as_ref().unwrap();
        let i=p.hits.iter().position(|h|h.path.as_path()==Path::new("right/A.md") && h.range.start==RIGHT.rfind('|').unwrap()).unwrap();
        let t=p.ticket.clone();s.activate_search(&t,i,w,cx);
    }).unwrap();cx.run_until_parked();
    for _ in 0..10 {f.draw(cx);cx.run_until_parked();}
    f.view.update(cx,|s,w,cx|{
        let p=s.vault_search.as_ref().unwrap();let e=s.tabs[s.active].editor().unwrap().read(cx);
        eprintln!("hidden structural pipe receipt {:?} projection {:?}",p.decorated.as_ref().unwrap().2.status(),e.find_ink(w));
        assert_eq!(p.decorated.as_ref().unwrap().2.status(),JumpStatus::Unavailable);
        assert_eq!(e.find_ink(w),Some(zorite_editor::FindInk::SourceOnly));
    }).unwrap();
    f.keys(cx,"ctrl-f");f.draw(cx);
    f.view.update(cx,|s,_,_|{assert!(s.find.is_some() && s.vault_search.is_none());}).unwrap();
    f.keys(cx,"escape");
    f.query(cx,"straße");f.settle(cx);
    f.view.update(cx,|s,w,cx|s.toggle_sidebar(&ToggleSidebar,w,cx)).unwrap();
    assert!(f.view.update(cx,|s,_,_|s.vault_search.is_none() && !s.sidebar).unwrap());
    assert_eq!(fs::read(f.root.join("right/A.md")).unwrap(),RIGHT.as_bytes());
}

#[cfg(unix)]
#[gpui::test]
fn ia_snapshot_eligibility_and_catalog_skip_accounting(cx:&mut TestAppContext){
    use std::os::unix::fs::{symlink,PermissionsExt};
    let f=Fixture::new(cx);
    let snap=f.view.update(cx,|s,_,_|s.catalog.as_ref().unwrap().snapshot()).unwrap();
    let reader=f.view.update(cx,|s,_,_|s.snapshot_reader().unwrap()).unwrap();
    let original=f.root.join("left/A.md");fs::remove_file(&original).unwrap();
    let outside=f.temp.path().join("another.md");fs::write(&outside,"needle out").unwrap();symlink(outside,&original).unwrap();
    let mut disk=DiskNotes::new(&snap,Default::default(),reader);
    let mut counts=0;let mut skips=0;
    loop{let (b,done)=disk.batch("needle out",ROW_LIMIT,&Default::default());counts+=b.counts.matches;skips+=b.counts.skipped;if done{break}}
    assert_eq!(counts,0);assert_eq!(skips,3);
    let permission=f.root.join("right");
    let old=fs::metadata(&permission).unwrap().permissions();
    fs::set_permissions(&permission,fs::Permissions::from_mode(0)).unwrap();
    if fs::read_dir(&permission).is_err(){
        let catalog=nxmd::catalog::Catalog::new(Vault::open(&f.root).unwrap());let mut snap=catalog.snapshot();
        for _ in 0..300 {if snap.ready{break}std::thread::sleep(Duration::from_millis(5));snap=catalog.snapshot();}
        assert!(snap.ready);assert!(snap.unreadable.contains(Path::new("right")));eprintln!("actual EACCES subtree recorded");
    }
    fs::set_permissions(&permission,old).unwrap();
}

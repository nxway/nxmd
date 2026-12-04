use super::*;
use core::prelude::v1::test;
use std::{fs, sync::Arc};

#[test]
fn ranking_is_bounded_and_independent_of_entry_order() {
    let mut snapshot = Snapshot::default();
    let mut entries: Vec<_> = (0..100)
        .map(|i| Entry {
            directory: false,
            path: format!("group/{i}/Plan.md.bak.md").into(),
        })
        .collect();
    for path in [
        "東京/ПЛАН.md",
        "b/plan.md",
        "a/plan.md",
        "δ/midPlan.md",
        "Plan.md folder/大阪.png",
    ] {
        entries.push(Entry {
            directory: false,
            path: path.into(),
        });
    }
    entries.push(Entry {
        directory: true,
        path: "Plan.md".into(),
    });
    snapshot
        .directories
        .insert(PathBuf::new(), Arc::new(entries.clone()));
    let m = matches(&snapshot, "PLAN.MD");
    assert_eq!(m.total, 104);
    assert_eq!(m.paths.len(), LIMIT);
    assert_eq!(
        &m.paths[..2],
        &[PathBuf::from("a/plan.md"), PathBuf::from("b/plan.md")]
    );
    entries.reverse();
    snapshot
        .directories
        .insert(PathBuf::new(), Arc::new(entries));
    assert_eq!(m.paths, matches(&snapshot, "plan.md").paths);
    assert_eq!(
        matches(&snapshot, "план").paths,
        [PathBuf::from("東京/ПЛАН.md")]
    );
    assert_eq!(matches(&snapshot, "東京\\пл").total, 1);
    assert_eq!(matches(&snapshot, "大阪").total, 1);
    assert_eq!(matches(&snapshot, "missing").total, 0);
    assert_eq!(matches(&snapshot, "").total, 105);
}

#[test]
fn folds_expanded_and_contextual_unicode_forms() {
    let mut snapshot = Snapshot::default();
    snapshot.directories.insert(
        PathBuf::new(),
        Arc::new(vec![Entry {
            directory: false,
            path: "Straße/ΟΣ.md".into(),
        }]),
    );
    for q in ["STRASSE/οσ", "ΟΣ", "ος", "οσ"] {
        assert_eq!(matches(&snapshot, q).total, 1, "{q}");
    }
}

struct Fixture {
    _temp: tempfile::TempDir,
    root: PathBuf,
    view: WindowHandle<Workspace>,
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("vault");
        for name in ["left", "right"] {
            fs::create_dir_all(root.join(name)).unwrap();
            fs::write(root.join(name).join("A.md"), name.as_bytes()).unwrap();
        }
        let profile =
            Rc::new(nxmd::portable::Portable::acquire(temp.path().join("portable")).unwrap());
        profile.prepare().unwrap();
        cx.update(|cx| {
            zorite_editor::bind_keys(cx);
            bind_keys(cx);
        });
        let view = cx.open_window(size(px(800.), px(520.)), |w, cx| {
            Workspace::from_session(
                w,
                cx,
                Session::default(),
                Some(Vault::open(&root).unwrap()),
                profile,
            )
        });
        let f = Self {
            _temp: temp,
            root,
            view,
        };
        f.until(cx, |s| s.catalog.as_ref().unwrap().snapshot().ready);
        f
    }
    fn until(&self, cx: &mut TestAppContext, predicate: impl Fn(&Workspace) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            if self
                .view
                .update(cx, |s, _, cx| {
                    s.poll_images(cx);
                    predicate(s)
                })
                .unwrap()
            {
                return;
            }
            assert!(Instant::now() < deadline, "catalog publication timeout");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn keys(&self, cx: &mut TestAppContext, keys: &str) {
        cx.update_window(self.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        cx.simulate_keystrokes(self.view.into(), keys);
    }
}

#[gpui::test]
fn keyboard_clipboard_preedit_and_dirty_editor_identity(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let note = f
        .view
        .update(cx, |s, w, cx| {
            let tab = s
                .navigate(s.document("right/A.md".into()), w, cx)
                .unwrap()
                .tab;
            let ed = s.tabs[tab].editor().unwrap().clone();
            ed.update(cx, |e, cx| e.replace_range(0..0, "unsaved ", cx));
            ed
        })
        .unwrap();
    f.keys(cx, "ctrl-p");
    f.view
        .update(cx, |s, w, cx| {
            let p = s.quick_open.as_ref().unwrap();
            assert!(p.field.read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(p.results.total, 2);
            cx.write_to_clipboard(ClipboardItem::new_string("A.md".into()));
        })
        .unwrap();
    f.keys(cx, "ctrl-v");
    f.keys(cx, "ctrl-a ctrl-c");
    f.view
        .update(cx, |s, w, cx| {
            assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), "A.md");
            let p = s.quick_open.as_ref().unwrap();
            p.field.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "東京", None, w, cx);
                assert_eq!(e.committed_text(), "A.md");
                e.replace_text_in_range(None, "", w, cx);
                assert_eq!(e.text(), "A.md");
            });
            assert_eq!(s.tabs[0].generation, 1);
        })
        .unwrap();
    f.keys(cx, "down");
    f.keys(cx, "enter");
    f.view
        .update(cx, |s, w, cx| {
            assert!(s.quick_open.is_none());
            assert_eq!(s.tabs.len(), 1);
            assert_eq!(s.tabs[0].editor(), Some(&note));
            assert_eq!(note.read(cx).text(), "unsaved right");
            assert!(note.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
    for _ in 0..24 {
        f.keys(cx, "ctrl-p");
        let weak = f
            .view
            .update(cx, |s, _, _| {
                s.quick_open.as_ref().unwrap().field.downgrade()
            })
            .unwrap();
        f.keys(cx, "escape");
        cx.run_until_parked();
        assert!(weak.upgrade().is_none(), "dismissed query retained");
    }
}

#[gpui::test]
fn catalog_updates_missing_targets_and_stale_vault_clicks(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.keys(cx, "ctrl-p");
    fs::rename(f.root.join("left/A.md"), f.root.join("renamed.md")).unwrap();
    f.view
        .update(cx, |s, _, _| s.catalog.as_ref().unwrap().refresh())
        .unwrap();
    f.until(cx, |s| {
        s.quick_open
            .as_ref()
            .unwrap()
            .results
            .paths
            .contains(&PathBuf::from("renamed.md"))
    });
    let old = f
        .view
        .update(cx, |s, _, _| {
            let p = s.quick_open.as_ref().unwrap();
            assert!(!p.results.paths.contains(&PathBuf::from("left/A.md")));
            p.field.entity_id()
        })
        .unwrap();
    fs::remove_file(f.root.join("renamed.md")).unwrap();
    f.view
        .update(cx, |s, w, cx| {
            s.accept_picker(old, "renamed.md".into(), w, cx);
            assert!(s.tabs.is_empty());
            assert!(s.status.contains("no longer exists"));
            let other = f.root.join("new");
            fs::create_dir(&other).unwrap();
            fs::write(other.join("renamed.md"), "unrelated").unwrap();
            s.install_vault(Vault::open(other).unwrap(), w, cx);
            s.show_quick_open(&QuickOpen, w, cx);
        })
        .unwrap();
    f.until(cx, |s| {
        s.quick_open
            .as_ref()
            .unwrap()
            .results
            .paths
            .contains(&PathBuf::from("renamed.md"))
    });
    f.view
        .update(cx, |s, w, cx| {
            s.accept_picker(old, "renamed.md".into(), w, cx);
            assert!(s.tabs.is_empty());
            assert!(s.quick_open.is_some());
        })
        .unwrap();
}

#[gpui::test]
fn composition_commit_and_unreadable_note_leave_source_intact(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    fs::write(f.root.join("東京.md"), [0xff]).unwrap();
    f.view
        .update(cx, |s, _, _| s.catalog.as_ref().unwrap().refresh())
        .unwrap();
    f.until(cx, |s| {
        s.catalog.as_ref().unwrap().snapshot().directories[Path::new("")]
            .iter()
            .any(|e| e.path == Path::new("東京.md"))
    });
    f.keys(cx, "ctrl-p");
    f.view
        .update(cx, |s, w, cx| {
            let p = s.quick_open.as_ref().unwrap();
            p.field.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "とう", None, w, cx);
                e.replace_and_mark_text_in_range(None, "東京", None, w, cx);
                assert_eq!(e.committed_text(), "");
                e.replace_text_in_range(None, "東京", w, cx);
            });
        })
        .unwrap();
    cx.run_until_parked();
    f.view
        .update(cx, |s, _, _| {
            assert_eq!(
                s.quick_open.as_ref().unwrap().results.paths,
                [PathBuf::from("東京.md")]
            )
        })
        .unwrap();
    f.keys(cx, "enter");
    f.view
        .update(cx, |s, w, _| {
            assert!(s.quick_open.is_none());
            assert!(s.tabs.is_empty());
            assert!(s.focus.is_focused(w));
            assert!(s.status.contains("UTF-8"));
        })
        .unwrap();
    assert_eq!(fs::read(f.root.join("東京.md")).unwrap(), [0xff]);
}

#[gpui::test]
fn independent_selected_path_survives_reorder_and_source_undo(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let ed = f.view.update(cx, |s,w,cx| {
        let i=s.navigate(s.document("right/A.md".into()),w,cx).unwrap().tab;
        let ed=s.tabs[i].editor().unwrap().clone();
        ed.update(cx, |e,cx| e.replace_range(0..0,"changed\r\n東京 ",cx));
        ed
    }).unwrap();
    f.keys(cx,"ctrl-p");
    f.keys(cx,"down");
    fs::write(f.root.join("00.md"),"another").unwrap();
    f.view.update(cx,|s,_,_|s.catalog.as_ref().unwrap().refresh()).unwrap();
    f.until(cx,|s|s.quick_open.as_ref().unwrap().results.total==3);
    f.view.update(cx,|s,_,_|{
        let p=s.quick_open.as_ref().unwrap();
        assert_eq!(p.results.paths[p.selected],Path::new("right/A.md"));
        assert_eq!(p.selected,2);
    }).unwrap();
    f.keys(cx,"enter");
    f.view.update(cx,|s,w,cx|{
        assert_eq!(s.tabs.len(),1);
        assert!(ed.read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(ed.read(cx).text(),"changed\r\n東京 right");
    }).unwrap();
    f.keys(cx,"ctrl-z");
    f.view.update(cx,|_,_,cx|assert_eq!(ed.read(cx).text(),"right")).unwrap();
}

#[gpui::test]
fn independent_multiline_clipboard_routes_by_focused_entity(cx: &mut TestAppContext) {
    let f=Fixture::new(cx);
    let ed=f.view.update(cx,|s,w,cx|{
        let i=s.navigate(s.document("left/A.md".into()),w,cx).unwrap().tab;
        s.tabs[i].editor().unwrap().clone()
    }).unwrap();
    let clip="Ö\r\nя\n東京";
    f.keys(cx,"ctrl-p");
    f.view.update(cx,|_,_,cx|cx.write_to_clipboard(ClipboardItem::new_string(clip.into()))).unwrap();
    f.keys(cx,"ctrl-v");
    f.view.update(cx,|s,_,cx|{
        let p=s.quick_open.as_ref().unwrap();
        assert_eq!(p.field.read(cx).text(),"Ö я 東京");
        assert_eq!(ed.read(cx).text(),"left");
        assert_eq!(s.tabs[0].generation,0);
    }).unwrap();
    f.keys(cx,"escape");
    f.keys(cx,"ctrl-v");
    f.view.update(cx,|s,_,cx|{
        assert_eq!(ed.read(cx).text(),format!("{clip}left"));
        assert_eq!(s.tabs[0].generation,1);
    }).unwrap();
}

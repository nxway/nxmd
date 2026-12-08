//! Replays production document, editor and presentation operations with an independent byte ledger.
use super::*;
use std::io::Write;
use std::time::Instant;

#[derive(Default)]
struct Model {
    source: String,
    disk: String,
    undo: Vec<String>,
    redo: Vec<String>,
    generation: u64,
}

#[gpui::test]
#[ignore = "opt-in seeded cross-feature diagnostic"]
fn torture_workspace(cx: &mut TestAppContext) {
    let count: usize = std::env::var("NXMD_STEPS")
        .unwrap_or("2500".into())
        .parse()
        .unwrap();
    let seed: u64 = std::env::var("NXMD_SEED")
        .unwrap_or("20261208".into())
        .parse()
        .unwrap();
    let mut random = seed;
    let mut journal = fs::File::create_new(std::env::var("NXMD_JOURNAL").unwrap()).unwrap();
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        crate::ui::bind_workspace_keys(cx);
    });
    let f = Fixture::new(cx);
    let paths = ["left/A.md", "right/A.md"];
    let mut models = paths.map(|p| {
        let source = fs::read_to_string(f.dir.path().join("vault").join(p)).unwrap();
        Model {
            disk: source.clone(),
            source,
            ..Default::default()
        }
    });
    let mut active = 0;
    f.view
        .update(cx, |s, w, cx| {
            s.navigate(s.document(paths[0].into()), w, cx).unwrap();
        })
        .unwrap();
    for step in 0..count {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let kind = [
            "append",
            "prepend",
            "replace",
            "same",
            "open",
            "missing",
            "caret",
            "save",
            "undo",
            "redo",
            "copy",
            "find",
            "picker",
            "history",
            "checkpoint",
            "supersede",
        ][(random % 16) as usize];
        let now = Instant::now();
        writeln!(journal,"{}",serde_json::json!({"step":step,"seed":seed,"random":random,"operation":kind,"state":"attempt","doc":active})).unwrap();
        let m = &mut models[active];
        let path = paths[active];
        let token =
            ["東", "ש", "👩‍💻", "e\u{301}", "**α**", "\r\n", "| 5 |"][((random >> 24) % 7) as usize];
        let keys = |cx: &mut TestAppContext, keys: &str| {
            cx.update_window(f.view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            cx.simulate_keystrokes(f.view.into(), keys);
        };
        match kind {
            "append" | "prepend" | "replace" | "same" => {
                let (range, value) = match kind {
                    "prepend" => (0..0, token),
                    "replace" => (0..m.source.len(), token),
                    "same" => (0..0, ""),
                    _ => (m.source.len()..m.source.len(), token),
                };
                if &m.source[range.clone()] != value {
                    m.undo.push(m.source.clone());
                    m.redo.clear();
                    m.source.replace_range(range.clone(), value);
                    m.generation += 1;
                }
                f.view
                    .update(cx, |s, _, cx| {
                        s.tabs[s.active]
                            .editor()
                            .unwrap()
                            .clone()
                            .update(cx, |ed, cx| ed.replace_range(range, value, cx))
                    })
                    .unwrap();
            }
            "undo" | "redo" => {
                let history = if kind == "undo" {
                    m.undo.pop()
                } else {
                    m.redo.pop()
                };
                if let Some(previous) = history {
                    let old = std::mem::replace(&mut m.source, previous);
                    if kind == "undo" {
                        m.redo.push(old)
                    } else {
                        m.undo.push(old)
                    }
                    m.generation += 1;
                }
                keys(cx, if kind == "undo" { "ctrl-z" } else { "ctrl-y" });
            }
            "copy" => {
                keys(cx, "ctrl-a ctrl-c");
                cx.update(|cx| {
                    assert_eq!(
                        cx.read_from_clipboard().and_then(|i| i.text()),
                        Some(m.source.clone())
                    )
                });
                keys(cx, "end");
            }
            "find" => {
                keys(cx, "ctrl-f");
                keys(cx, "ctrl-a x enter escape");
            }
            "picker" => {
                keys(cx, "ctrl-p");
                keys(cx, "x escape");
            }
            "missing" => {
                f.view
                    .update(cx, |s, w, cx| {
                        assert!(s.navigate(s.document("missing.md".into()), w, cx).is_err())
                    })
                    .unwrap();
            }
            "caret" => {
                let at = if random & 256 == 0 { 0 } else { m.source.len() };
                f.view
                    .update(cx, |s, _, cx| {
                        s.tabs[s.active]
                            .editor()
                            .unwrap()
                            .clone()
                            .update(cx, |ed, cx| {
                                assert!(ed.place_source_caret(at, cx));
                                assert!(ed.has_source_caret_at(at));
                            })
                    })
                    .unwrap();
            }
            "save" => {
                f.view
                    .update(cx, |s, _, cx| assert!(s.save_tab(s.active, cx)))
                    .unwrap();
                m.disk = m.source.clone();
            }
            "checkpoint" => {
                f.view
                    .update(cx, |s, _, cx| {
                        s.checkpoint_now(s.active, cx).unwrap();
                        if s.tabs[s.active].dirty.is_some() {
                            let found = fs::read_dir(s.recovery_root())
                                .unwrap()
                                .flatten()
                                .filter_map(|e| fs::read(e.path().join("draft.json")).ok())
                                .map(|b| serde_json::from_slice::<serde_json::Value>(&b).unwrap())
                                .any(|j| {
                                    let d = &j["draft"];
                                    d["note"].as_str() == Some(path)
                                        && d["generation"] == m.generation
                                        && d["text"] == m.source
                                });
                            assert!(
                                found,
                                "missing independently modeled checkpoint at step {step}"
                            );
                        }
                    })
                    .unwrap();
            }
            "open" => {
                active = 1 - active;
                f.view
                    .update(cx, |s, w, cx| {
                        s.navigate(s.document(paths[active].into()), w, cx).unwrap();
                    })
                    .unwrap();
            }
            "history" => {
                f.view
                    .update(cx, |s, w, cx| {
                        s.navigate(s.document(paths[1 - active].into()), w, cx)
                            .unwrap();
                    })
                    .unwrap();
                f.visible(cx, |s, w, cx| s.travel_history(false, w, cx));
                f.view
                    .update(cx, |s, _, _| {
                        assert_eq!(s.tabs[s.active].path, Path::new(path))
                    })
                    .unwrap();
                f.visible(cx, |s, w, cx| s.travel_history(true, w, cx));
                active = 1 - active;
            }
            "supersede" => {
                let (a, b) = f
                    .view
                    .update(cx, |s, w, cx| {
                        let live = s.live_document(s.active, cx).unwrap();
                        let a = s.navigate(live.clone().at(0), w, cx).unwrap().jump.unwrap();
                        let b = s
                            .navigate(live.at(m.source.len()), w, cx)
                            .unwrap()
                            .jump
                            .unwrap();
                        (a, b)
                    })
                    .unwrap();
                f.frames(cx, &b);
                assert_eq!(a.status(), JumpStatus::Cancelled);
                assert_eq!(b.status(), JumpStatus::Visible);
                f.view
                    .update(cx, |s, _, cx| {
                        assert!(
                            s.tabs[s.active]
                                .editor()
                                .unwrap()
                                .read(cx)
                                .has_source_caret_at(m.source.len())
                        )
                    })
                    .unwrap();
            }
            _ => unreachable!(),
        }
        f.view
            .update(cx, |s, _, cx| {
                assert_eq!(
                    s.tabs[s.active].path,
                    Path::new(paths[active]),
                    "active step {step}"
                );
                for tab in &s.tabs {
                    let idx = paths.iter().position(|p| Path::new(p) == tab.path).unwrap();
                    let model = &models[idx];
                    let ed = tab.editor().unwrap().read(cx);
                    assert_eq!(
                        ed.committed_text(),
                        model.source,
                        "source step {step} {kind}"
                    );
                    assert!(
                        ed.accepts_source_offset(ed.cursor()),
                        "invalid caret step {step}"
                    );
                    assert_eq!(
                        tab.generation, model.generation,
                        "generation step {step} {kind}"
                    );
                    assert_eq!(
                        fs::read(f.dir.path().join("vault").join(paths[idx])).unwrap(),
                        model.disk.as_bytes(),
                        "disk step {step}"
                    );
                }
            })
            .unwrap();
        writeln!(journal,"{}",serde_json::json!({"step":step,"operation":kind,"state":if kind=="missing" {"rejected_expected"} else {"verified"},"doc":active,"us":now.elapsed().as_micros(),"source_hash":nxmd::recovery::fingerprint(models[active].source.as_bytes())})).unwrap();
    }
}

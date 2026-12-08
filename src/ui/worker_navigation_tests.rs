use super::*;

fn note(cx: &mut TestAppContext, path: &str, bytes: &[u8]) -> (Fixture, Entity<EditorState>) {
    let lab = Fixture::new(cx);
    fs::write(lab.dir.path().join("vault").join(path), bytes).unwrap();
    let editor = lab
        .view
        .update(cx, |s, w, cx| {
            let i = s.navigate(s.document(path.into()), w, cx).unwrap().tab;
            s.tabs[i].editor().unwrap().clone()
        })
        .unwrap();
    (lab, editor)
}

fn draw(lab: &Fixture, cx: &mut TestAppContext) {
    cx.update_window(lab.view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
}

#[cfg(target_os = "linux")]
fn ui_ns() -> u64 {
    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanos: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: i32, stamp: *mut Timespec) -> i32;
    }
    let mut stamp = Timespec {
        seconds: 0,
        nanos: 0,
    };
    // Linux x86_64 CLOCK_THREAD_CPUTIME_ID. The experiment records UI thread CPU separately.
    assert_eq!(unsafe { clock_gettime(3, &mut stamp) }, 0);
    (stamp.seconds * 1_000_000_000 + stamp.nanos) as u64
}

#[cfg(target_os = "linux")]
#[gpui::test]
#[ignore = "isolated workspace edit through GPUI draw"]
fn worker_edit_frame(cx: &mut TestAppContext) {
    let bytes = fs::read(std::env::var("NXMD_WORKER_NOTE").unwrap()).unwrap();
    let (lab, doc) = note(cx, "left/A.md", &bytes);
    for _ in 0..3 {
        draw(&lab, cx);
    }
    let rounds = std::env::var("NXMD_WORKER_ROUNDS")
        .unwrap()
        .parse()
        .unwrap();
    for step in 0..rounds {
        // Descending safe offsets for a fixed pair. Undo writes use the real host in the oracle.
        let mut at = [bytes.len() / 8, bytes.len() / 2, bytes.len() * 7 / 8][step / 2 % 3];
        while !std::str::from_utf8(&bytes).unwrap().is_char_boundary(at) {
            at -= 1;
        }
        while at > 0 && !bytes[at - 1].is_ascii_alphanumeric() {
            at -= 1;
        }
        let start = std::time::Instant::now();
        let cpu = ui_ns();
        lab.view
            .update(cx, |_, _, cx| {
                doc.update(cx, |e, cx| {
                    if step % 2 == 0 {
                        e.replace_range(at..at, "x\n", cx);
                    } else {
                        e.replace_range(at..at + 2, "", cx);
                    }
                })
            })
            .unwrap();
        let edit_cpu = ui_ns() - cpu;
        let edit_wall = start.elapsed().as_nanos();
        draw(&lab, cx);
        let frame_cpu = ui_ns() - cpu;
        let frame_wall = start.elapsed().as_nanos();
        lab.view
            .update(cx, |_, _, cx| {
                let e = doc.read(cx);
                if step % 2 == 1 {
                    assert_eq!(e.text().as_bytes(), bytes);
                }
                assert!(e.worker_rows_current(), "edit published stale rows");
            })
            .unwrap();
        println!("action {step} {at} {edit_wall} {edit_cpu} {frame_wall} {frame_cpu}");
    }
}

#[gpui::test]
#[ignore = "seeded per-revision recomputation and native input API"]
fn worker_edit_oracle(cx: &mut TestAppContext) {
    use sha2::{Digest, Sha256};
    let rich = "\u{feff}title\r\n===\n1. e\u{301}\n2. שלום 👩‍💻\n> [!NOTE]-\n> body\n\n| key | val |\n| --- | --- |\n| 東京 | 2 |\n\nkey:: 世界\n```mermaid\na-->b\n```\n$$\nx\n$$\r\n";
    let (lab, doc) = note(cx, "left/A.md", rich.as_bytes());
    lab.view
        .update(cx, |_, w, cx| {
            doc.update(cx, |e, cx| {
                let mut state = std::env::var("NXMD_WORKER_SEED")
                    .unwrap()
                    .parse::<u64>()
                    .unwrap();
                let mut next = || {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    state
                };
                let mut h = Sha256::new();
                let mut count = 0;
                let mut check = |e: &EditorState| {
                    e.check_worker_oracles();
                    for text in [e.text(), e.committed_text()] {
                        h.update(text.len().to_le_bytes());
                        h.update(text.as_bytes());
                    }
                    h.update(e.cursor().to_le_bytes());
                    h.update(e.source_revision().unwrap_or(u64::MAX).to_le_bytes());
                    count += 1;
                };
                check(e);
                let fragments = [
                    "",
                    "ab",
                    "界",
                    "e\u{301}",
                    "👩‍💻",
                    "\r",
                    "\n",
                    "\r\n",
                    "\u{feff}",
                    "שלום",
                    "```\n",
                    "| -- |\n",
                ];
                for i in 0..480 {
                    let mut offsets = e.text().char_indices().map(|(i, _)| i).collect::<Vec<_>>();
                    offsets.push(e.text().len());
                    let start = next() as usize % offsets.len();
                    let end = (start + next() as usize % 5).min(offsets.len() - 1);
                    let f = fragments[next() as usize % fragments.len()];
                    match i % 16 {
                        0 => e.set_text(rich, cx),
                        1..=4 => e.replace_range(offsets[start]..offsets[start], f, cx),
                        5 => e.replace_range(offsets[start]..offsets[end], "", cx),
                        6 | 7 => e.replace_range(offsets[start]..offsets[end], f, cx),
                        8 => e.worker_history(false, w, cx),
                        9 => e.worker_history(true, w, cx),
                        10 | 12 => {
                            let before = e.committed_text().to_owned();
                            e.set_cursor(offsets[start], cx);
                            e.replace_and_mark_text_in_range(None, "に", None, w, cx);
                            check(e);
                            assert_eq!(e.committed_text(), before);
                            e.replace_and_mark_text_in_range(None, "日本\r\n", None, w, cx);
                            check(e);
                            if i % 16 == 10 {
                                e.unmark_text(w, cx);
                                assert_eq!(e.committed_text(), before);
                            } else {
                                e.replace_text_in_range(None, "東京", w, cx);
                            }
                        }
                        11 => e.replace_range(0..e.text().len(), "\u{feff}\r\n", cx),
                        13 => e.replace_range(0..e.text().len(), rich, cx),
                        _ => e.replace_text_in_range(None, f, w, cx),
                    }
                    check(e);
                }
                println!("oracle {count} {:x}", h.finalize());
            })
        })
        .unwrap();
}

#[cfg(target_os = "linux")]
#[gpui::test]
#[ignore = "matched real polling cycles against disposable notes"]
fn worker_poll(cx: &mut TestAppContext) {
    let count: usize = std::env::var("NXMD_WORKER_FILES").unwrap().parse().unwrap();
    let size = if count == 100 { 8192 } else { 1024 * 1024 };
    let lab = Fixture::new(cx);
    let bytes = vec![b'x'; size];
    for i in 0..count {
        let path = format!("t{i}.md");
        fs::write(lab.dir.path().join("vault").join(&path), &bytes).unwrap();
        lab.view
            .update(cx, |s, w, cx| {
                s.navigate(s.document(path.into()), w, cx).unwrap()
            })
            .unwrap();
    }
    let poll = |cx: &mut TestAppContext| {
        lab.view
            .update(cx, |s, _, cx| {
                s.next_external_check = std::time::Instant::now();
                let t = std::time::Instant::now();
                let cpu = ui_ns();
                s.tick(cx);
                let cpu = ui_ns() - cpu;
                let wall = t.elapsed().as_nanos();
                let issues = s.tabs.iter().filter(|tab| tab.issue.is_some()).count();
                (wall, cpu, issues)
            })
            .unwrap()
    };
    for i in 0..36 {
        let (wall, cpu, issues) = poll(cx);
        assert_eq!(issues, 0);
        println!("poll {i} {wall} {cpu}");
    }
    use std::fs::{File, FileTimes};
    let path = lab.dir.path().join("vault/t0.md");
    let time = fs::metadata(&path).unwrap().modified().unwrap();
    for change in [
        "first", "last", "smaller", "larger", "replace", "empty", "missing", "alias",
    ] {
        let mut modified = bytes.clone();
        match change {
            "first" => modified[0] = b'y',
            "last" | "replace" => modified[size - 1] = b'z',
            "smaller" => {
                modified.pop();
            }
            "larger" => modified.push(0),
            "empty" => modified.clear(),
            _ => {}
        }
        match change {
            "missing" => fs::remove_file(&path).unwrap(),
            "alias" => {
                fs::remove_file(&path).unwrap();
                let outside = lab.dir.path().join("outside.md");
                fs::write(&outside, &bytes).unwrap();
                std::os::unix::fs::symlink(outside, &path).unwrap();
            }
            "replace" => {
                let tmp = path.with_extension("tmp");
                fs::write(&tmp, &modified).unwrap();
                fs::rename(tmp, &path).unwrap();
            }
            _ => fs::write(&path, &modified).unwrap(),
        }
        if !matches!(change, "missing" | "alias") {
            File::open(&path)
                .unwrap()
                .set_times(FileTimes::new().set_modified(time))
                .unwrap();
            assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), time);
        }
        let (_, _, issues) = poll(cx);
        assert_eq!(issues, 1, "{change}");
        if change == "alias" {
            fs::remove_file(&path).unwrap();
        }
        fs::write(&path, &bytes).unwrap();
        lab.view
            .update(cx, |s, _, _| s.tabs[0].issue = None)
            .unwrap();
        assert_eq!(poll(cx).2, 0);
        println!("change {change} detected");
    }
}

//! Isolated file-reader and matcher timings. This opt-in Linux control can
//! evict its own fixture pages without disturbing the system page cache.
use super::tests::Fixture;
use super::*;
use core::prelude::v1::test;
use std::fs;
use zorite_editor::LiteralMatches;

fn io_bytes() -> u64 {
    fs::read_to_string("/proc/self/io")
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("read_bytes: "))
        .unwrap()
        .parse()
        .unwrap()
}

#[gpui::test]
#[ignore = "creates up to 10,000 disposable Markdown files"]
fn vault_search_cache_matrix(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    for count in [250usize, 1000, 10000] {
        let root = tempfile::tempdir().unwrap();
        let mut bytes = 0;
        let mut expected = 0;
        let mut paths = Vec::new();
        for i in 0..count {
            let dir = root.path().join(format!("Group {:02}/東京", i % 32));
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join(format!("Note {}.md", i / 32));
            let repeats = if i == 0 {
                4096
            } else if i % 20 == 0 {
                32
            } else {
                1
            };
            let text = format!(
                "# Note {i}\r\n{}",
                "Local prose **dense-key** · 東京 · café · Привет\r\n".repeat(repeats)
            );
            fs::write(&path, &text).unwrap();
            bytes += text.len();
            expected += repeats;
            paths.push(path);
        }
        let reader = f
            .view
            .update(cx, |s, w, cx| {
                s.install_vault(Vault::open(root.path()).unwrap(), w, cx);
                s.snapshot_reader().unwrap()
            })
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let catalog = loop {
            let snapshot = f
                .view
                .update(cx, |s, _, _| s.catalog.as_ref().unwrap().snapshot())
                .unwrap();
            if snapshot.ready {
                break snapshot;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        };
        for path in &paths {
            let file = fs::File::open(path).unwrap();
            file.sync_all().unwrap();
            rustix::fs::fadvise(&file, 0, None, rustix::fs::Advice::DontNeed).unwrap();
        }
        for mode in ["eviction-requested", "warm-1", "warm-2", "warm-3"] {
            let mut scanned = 0;
            let mut total = 0;
            let mut room = ROW_LIMIT;
            let mut first = None;
            let physical = io_bytes();
            let start = Instant::now();
            let mut notes = DiskNotes::new(&catalog, Default::default(), reader.clone());
            let token = Ticket::default();
            loop {
                let (batch, done) = notes.batch("dense-key", room, &token);
                if first.is_none() && !batch.hits.is_empty() {
                    first = Some(start.elapsed())
                }
                room -= batch.hits.len();
                total += batch.counts.matches;
                scanned += batch.counts.files;
                if done {
                    break;
                }
            }
            let elapsed = start.elapsed();
            assert_eq!((scanned, total, room), (count, expected, 0));
            println!(
                "S43 {count} {mode} logical_bytes={bytes} physical_bytes={} matches={total} first_ms={:.2} completed_ms={:.2}",
                io_bytes() - physical,
                first.unwrap().as_secs_f64() * 1000.,
                elapsed.as_secs_f64() * 1000.
            );
        }
        let mut time = Duration::ZERO;
        let mut matches = 0;
        for path in &paths {
            let text = fs::read_to_string(path).unwrap();
            let now = Instant::now();
            matches += LiteralMatches::scan(&text, "dense-key", || false)
                .unwrap()
                .len();
            time += now.elapsed();
        }
        assert_eq!(matches, expected);
        println!(
            "S43 {count} matcher_only_ms={:.2}",
            time.as_secs_f64() * 1000.
        );
    }
}

#[path = "../../../scripts/diagnostics/catalog-stress.rs"]
mod system_diagnostics;

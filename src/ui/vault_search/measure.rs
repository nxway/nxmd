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

#[gpui::test]
#[ignore = "bounded real catalog and complete vault scan with exact Unicode result oracle"]
fn worker_catalog_and_search(cx: &mut TestAppContext) {
    use std::collections::BTreeMap;
    let f = Fixture::new(cx);
    let root = tempfile::tempdir().unwrap();
    let count = 512;
    let mut expected = BTreeMap::new();
    let mut manifest = String::new();
    for i in 0..count {
        let path = PathBuf::from(format!("g{:02}/n{i:04}.md", i % 32));
        fs::create_dir_all(root.path().join(path.parent().unwrap())).unwrap();
        let body = format!("# {i}\r\nStraße · 東京 · e\u{301} · 👩‍💻\r\nzz Straße{}", " ".repeat(i % 200));
        manifest.push_str(&format!("{} {}\n",path.display(), nxmd::recovery::fingerprint(body.as_bytes())));
        fs::write(root.path().join(&path), &body).unwrap();
        expected.insert(path, body);
    }
    let start = Instant::now();
    let reader = f.view.update(cx, |s,w,cx| {
        s.install_vault(Vault::open(root.path()).unwrap(),w,cx);
        s.snapshot_reader().unwrap()
    }).unwrap();
    let snapshot = || f.view;
    let catalog = loop {
        let snap = snapshot().update(cx, |s,_,_| s.catalog.as_ref().unwrap().snapshot()).unwrap();
        if snap.ready { break snap; }
        assert!(start.elapsed() < Duration::from_secs(8));
        std::thread::sleep(Duration::from_millis(1));
    };
    println!("catalog {} {} {}", catalog.directories.len(), start.elapsed().as_nanos(), nxmd::recovery::fingerprint(manifest.as_bytes()));
    let wanted = catalog.directories.values().flat_map(|rows| rows.iter()).filter_map(|row| {
        expected.get(&row.path).map(|body| body.match_indices("Straße").map(|(i,m)| (row.path.clone(),i..i+m.len())).collect::<Vec<_>>())
    }).flatten().collect::<Vec<_>>();
    assert_eq!(wanted.len(), count*2);
    for trial in 0..12 {
        nxmd::worker_profile::reset();
        let start = Instant::now();
        let mut disk = DiskNotes::new(&catalog, Default::default(), reader.clone());
        let mut hits = vec![];
        let (mut files, mut matches,mut skipped) = (0,0,0);
        let token = Ticket::default();
        loop {
            let (batch,done) = disk.batch("STRASSE",ROW_LIMIT-hits.len(),&token);
            files += batch.counts.files;
            matches += batch.counts.matches;
            skipped += batch.counts.skipped;
            hits.extend(batch.hits);
            if done {break;}
        }
        let ns = start.elapsed().as_nanos();
        let [read,hash,matcher,clone] = nxmd::worker_profile::finish();
        assert_eq!((files, matches, skipped, hits.len()), (count, count*2, 0, ROW_LIMIT));
        for (i,(hit,(path,range))) in hits.iter().zip(&wanted).enumerate() {
            assert_eq!(hit.path.as_ref(),path);
            assert_eq!(&hit.range,range);
            assert_eq!(hit.line,2+i%2);
            assert_eq!(&hit.snippet[hit.ink.clone()],"Straße");
        }
        println!("search {trial} {ns} {read} {hash} {matcher} {clone} {files} {matches} {}",hits.len());
    }
    let old = catalog.clone();
    fs::write(root.path().join("g00/new.md"), "new").unwrap();
    let start = Instant::now();
    let fresh = loop {
        let snap = f.view.update(cx, |s,_,_| s.catalog.as_ref().unwrap().snapshot()).unwrap();
        if snap.directories.get(Path::new("g00")).is_some_and(|v| v.iter().any(|e| e.path.ends_with("new.md"))) { break snap; }
        assert!(start.elapsed() < Duration::from_secs(8));
        std::thread::sleep(Duration::from_millis(5));
    };
    let shared = fresh.directories.iter().filter(|(k,entries)| Arc::ptr_eq(&old.directories[*k],entries)).count();
    assert_eq!(shared + 1, fresh.directories.len());
    assert!(old.directories[Path::new("g00")].iter().all(|e|!e.path.ends_with("new.md")));
    println!("ownership {} {} {} {}",fresh.directories.len(), shared, start.elapsed().as_nanos(), Arc::ptr_eq(&old.images,&fresh.images));
}

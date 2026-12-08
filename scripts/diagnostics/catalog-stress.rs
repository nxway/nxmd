use super::tests::Fixture;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::process::Command;

#[gpui::test]
#[ignore = "opt-in real catalog, watcher and vault search scale diagnostic"]
fn torture_catalog(cx: &mut TestAppContext) {
    let count: usize = std::env::var("NXMD_NOTES").unwrap().parse().unwrap();
    let mut out = fs::File::create_new(std::env::var("NXMD_JOURNAL").unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    let manifest = dir.path().join("manifest.json");
    assert!(
        Command::new("python3")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/scripts/diagnostics/fixtures.py"
            ))
            .arg(&root)
            .arg(&manifest)
            .args(["--count", &count.to_string()])
            .status()
            .unwrap()
            .success()
    );
    let spec: serde_json::Value = serde_json::from_slice(&fs::read(manifest).unwrap()).unwrap();
    let expected: BTreeMap<String, usize> = serde_json::from_value(spec["hits"].clone()).unwrap();
    let paths: BTreeSet<String> = serde_json::from_value(spec["paths"].clone()).unwrap();
    assert_eq!(paths.len(), count);
    let f = Fixture::new(cx);
    let start = Instant::now();
    let reader = f
        .view
        .update(cx, |s, w, cx| {
            s.install_vault(Vault::open(&root).unwrap(), w, cx);
            s.snapshot_reader().unwrap()
        })
        .unwrap();
    let mut root_ms = None;
    let catalog = loop {
        let c = f
            .view
            .update(cx, |s, _, _| s.catalog.as_ref().unwrap().snapshot())
            .unwrap();
        if c.directories.contains_key(Path::new("")) && root_ms.is_none() {
            root_ms = Some(start.elapsed().as_millis())
        }
        if c.ready {
            break c;
        }
        assert!(start.elapsed() < Duration::from_secs(90));
        std::thread::sleep(Duration::from_millis(5));
    };
    let ready_ms = start.elapsed().as_millis();
    let actual: BTreeSet<String> = catalog
        .directories
        .values()
        .flat_map(|v| v.iter())
        .filter(|e| !e.directory && e.path.extension().is_some_and(|x| x == "md"))
        .map(|e| e.path.to_str().unwrap().to_owned())
        .collect();
    assert_eq!(actual, paths);
    writeln!(out,"{}",serde_json::json!({"event":"catalog","fixture":spec["ordered_manifest_hash"],"bytes":spec["note_bytes"],"count":count,"root_ms":root_ms,"ready_ms":ready_ms})).unwrap();
    let mut notes = DiskNotes::new(&catalog, Default::default(), reader);
    let token = Ticket::default();
    let start = Instant::now();
    let mut seen = BTreeMap::new();
    let (mut scanned, mut skips, mut batches) = (0, 0, 0);
    let mut first = None;
    loop {
        let (b, done) = notes.batch("tortureneedless", ROW_LIMIT - seen.len(), &token);
        batches += 1;
        scanned += b.counts.files;
        skips += b.counts.skipped;
        for hit in b.hits {
            first.get_or_insert_with(|| start.elapsed().as_millis());
            let path = hit.path.to_str().unwrap();
            assert_eq!(hit.range.len(), "TortureNeedleß".len());
            assert!(seen.insert(path.to_owned(), hit.range.start).is_none());
        }
        if done {
            break;
        }
    }
    assert_eq!(scanned, count);
    assert_eq!(skips, 0);
    assert_eq!(seen, expected);
    writeln!(out,"{}",serde_json::json!({"event":"search","count":count,"scanned":scanned,"batches":batches,"hits":seen.len(),"first_ms":first,"done_ms":start.elapsed().as_millis()})).unwrap();
    let added = Path::new("Group 00/東京/Notes/Published.md");
    let moved = Path::new("Group 01/東京/Notes/Renamed.md");
    for action in ["create", "rename", "delete"] {
        let start = Instant::now();
        match action {
            "create" => fs::write(root.join(added), "checkpoint").unwrap(),
            "rename" => fs::rename(root.join(added), root.join(moved)).unwrap(),
            _ => fs::remove_file(root.join(moved)).unwrap(),
        }
        loop {
            let c = f
                .view
                .update(cx, |s, _, _| s.catalog.as_ref().unwrap().snapshot())
                .unwrap();
            let has = |p: &Path| {
                c.directories
                    .get(p.parent().unwrap())
                    .unwrap()
                    .iter()
                    .any(|e| e.path == p)
            };
            if has(added) == (action == "create") && has(moved) == (action == "rename") {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(15),
                "watcher {action} {count}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        writeln!(
            out,
            "{}",
            serde_json::json!({"event":action,"count":count,"ms":start.elapsed().as_millis()})
        )
        .unwrap();
    }
}

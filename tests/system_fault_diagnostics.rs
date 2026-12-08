//! Opt-in process termination barriers around the actual vault and recovery APIs.
use nxmd::{
    recovery::{self, Draft, Slot},
    vault::Vault,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

const BASE: &str = "\u{feff}# Draft\r\noriginal e\u{301} 東京\r\n";
const FIRST: &str = "\u{feff}# Draft\r\ncheckpoint 1 👩‍💻\r\n";
fn latest() -> String {
    format!("{FIRST}{}", "שָלוֹם|東京|👩‍💻\r\n".repeat(145_000))
}

fn barrier(root: &Path, stage: &str) {
    fs::write(root.join(stage), []).unwrap();
    let start = Instant::now();
    while !root.join(format!("{stage}.continue")).exists() {
        assert!(start.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
#[ignore = "internal subprocess for torture_fault_boundaries"]
fn torture_fault_worker() {
    let path = PathBuf::from(std::env::var_os("NXMD_FAULT_ROOT").expect("parent-created root"));
    assert!(path.join("disposable.marker").is_file());
    let vault = Vault::open(path.join("vault")).unwrap();
    let slot = Slot::new(&path.join("recovery")).unwrap();
    let mut doc = vault.load(Path::new("one.md")).unwrap();
    let mut d = Draft {
        version: 1,
        vault: vault.root.clone(),
        note: doc.path.clone(),
        generation: 1,
        baseline: doc.baseline_digest().to_owned(),
        text: FIRST.into(),
        updated: SystemTime::UNIX_EPOCH,
    };
    slot.checkpoint(&d).unwrap();
    barrier(&path, "published-1");
    d.text = latest();
    d.generation = 2;
    barrier(&path, "before-2");
    slot.checkpoint(&d).unwrap();
    barrier(&path, "published-2");
    doc.text = d.text;
    vault.save(&mut doc).unwrap();
    barrier(&path, "saved");
    slot.retire(2).unwrap();
    barrier(&path, "retired");
}

struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "kills only its own disposable child processes"]
fn torture_fault_boundaries() {
    let mut journal = fs::File::create_new(std::env::var_os("NXMD_JOURNAL").unwrap()).unwrap();
    for cut in [
        "published-1",
        "before-2",
        "checkpoint-staging",
        "published-2",
        "save-staging",
        "saved",
        "retired",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("disposable.marker"), []).unwrap();
        fs::create_dir(root.join("vault")).unwrap();
        fs::write(root.join("vault/one.md"), BASE).unwrap();
        let mut child = OwnedChild(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "torture_fault_worker", "--ignored"])
                .env("NXMD_FAULT_ROOT", root)
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let mut observed_size = None;
        for stage in ["published-1", "before-2", "published-2", "saved", "retired"] {
            let start = Instant::now();
            while !root.join(stage).exists() {
                assert!(
                    child.0.try_wait().unwrap().is_none()
                        && start.elapsed() < Duration::from_secs(30)
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            if stage == cut {
                break;
            }
            let staging = match (stage, cut) {
                ("before-2", "checkpoint-staging") => Some(
                    fs::read_dir(root.join("recovery"))
                        .unwrap()
                        .next()
                        .unwrap()
                        .unwrap()
                        .path(),
                ),
                ("published-2", "save-staging") => Some(root.join("vault")),
                _ => None,
            };
            fs::write(root.join(format!("{stage}.continue")), []).unwrap();
            if let Some(directory) = staging {
                let t = Instant::now();
                loop {
                    for e in fs::read_dir(&directory).unwrap().flatten() {
                        if !["lease", "draft.json", "one.md"]
                            .iter()
                            .any(|name| e.file_name() == *name)
                        {
                            if let Ok(metadata) = e.metadata() {
                                observed_size = Some(metadata.len());
                            }
                        }
                    }
                    if observed_size.is_some() || t.elapsed() > Duration::from_secs(2) {
                        break;
                    }
                }
                break;
            }
        }
        child.0.kill().unwrap();
        child.0.wait().unwrap();
        let disk = fs::read(root.join("vault/one.md")).unwrap();
        let (drafts, errors) = recovery::discover(&root.join("recovery")).unwrap();
        assert!(errors.is_empty(), "{errors:?}");
        let new = latest();
        let expected_disk = match cut {
            "saved" | "retired" => new.as_bytes(),
            "save-staging" if disk != BASE.as_bytes() => new.as_bytes(),
            _ => BASE.as_bytes(),
        };
        assert_eq!(disk, expected_disk);
        let generation = match cut {
            "retired" => None,
            "published-1" | "before-2" => Some(1),
            "checkpoint-staging" if drafts.first().is_some_and(|c| c.draft.generation == 1) => {
                Some(1)
            }
            _ => Some(2),
        };
        assert_eq!(drafts.len(), usize::from(generation.is_some()));
        if let Some(g) = generation {
            let draft = &drafts[0].draft;
            assert_eq!(draft.generation, g);
            assert_eq!(
                draft.text.as_bytes(),
                if g == 1 {
                    FIRST.as_bytes()
                } else {
                    new.as_bytes()
                }
            );
            assert_eq!(draft.baseline, recovery::fingerprint(BASE.as_bytes()));
            assert_eq!(draft.note, Path::new("one.md"));
        }
        writeln!(journal,"{}",serde_json::json!({"cut":cut,"staging_size_observed":observed_size,"generation":generation,"disk_sha256":recovery::fingerprint(&disk),"dirty_sha256":drafts.first().map(|c|recovery::fingerprint(c.draft.text.as_bytes())),"pid":child.0.id()})).unwrap();
    }
}

/// Randomize occupancy, filenames and operations while the real catalog watches the same vault.
#[test]
#[ignore = "opt-in storage, catalog and held document lifetime model"]
fn torture_vault_churn() {
    use std::collections::{BTreeMap, BTreeSet};
    let root = tempfile::tempdir().unwrap();
    let vault = Vault::open(root.path()).unwrap();
    for dir in ["one", "two", "東京"] {
        vault.create(Path::new(dir), true).unwrap();
    }
    let catalog = nxmd::catalog::Catalog::new(vault.clone());
    let mut files = BTreeMap::<PathBuf, String>::new();
    let mut trash = BTreeMap::<PathBuf, String>::new();
    let mut rng = 48920381u64;
    let mut out = fs::File::create_new(std::env::var_os("NXMD_JOURNAL").unwrap()).unwrap();
    for step in 0..512 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let name = |n: u64| {
            PathBuf::from(["one", "two", "東京"][(n % 3) as usize])
                .join(format!("Café-{}.md", (n / 3) % 8))
        };
        let path = name(rng >> 8);
        let dest = name(rng >> 32);
        let token = format!("\u{feff}# {step}\r\n[[Café-0#東京]]\n**שָׁלוֹם** | 👩‍💻 | e\u{301}\n");
        let kind = if !files.contains_key(&path) {
            "create"
        } else {
            [
                "save",
                "copy",
                "move",
                "trash",
                "conflict",
                "replaced-handle",
                "create",
            ][rng as usize % 7]
        };
        let mut rejected = false;
        writeln!(
            out,
            "{}",
            serde_json::json!({"state":"attempt","step":step,"op":kind,"from":path,"to":dest})
        )
        .unwrap();
        match kind {
            "create" => {
                let r = vault.create(&path, false);
                if files.contains_key(&path) {
                    assert!(r.is_err());
                    rejected = true
                } else {
                    r.unwrap();
                    files.insert(path.clone(), String::new());
                }
            }
            "save" => {
                let mut d = vault.load(&path).unwrap();
                assert_eq!(files[&path], d.text);
                d.text = token.clone();
                vault.save(&mut d).unwrap();
                files.insert(path.clone(), token);
            }
            "copy" | "move" => {
                let r = if kind == "copy" {
                    vault.save_copy(&dest, &files[&path])
                } else {
                    vault.move_note(&path, &dest)
                };
                if files.contains_key(&dest) {
                    assert!(r.is_err(), "overwrote destination {step}");
                    rejected = true
                } else {
                    r.unwrap();
                    let bytes = if kind == "move" {
                        files.remove(&path).unwrap()
                    } else {
                        files[&path].clone()
                    };
                    files.insert(dest, bytes);
                }
            }
            "trash" => {
                let p = vault.trash(&path).unwrap();
                assert!(trash.insert(p, files.remove(&path).unwrap()).is_none());
            }
            "conflict" => {
                let mut d = vault.load(&path).unwrap();
                d.text.push_str("unsaved");
                fs::write(root.path().join(&path), token.as_bytes()).unwrap();
                files.insert(path.clone(), token);
                assert!(vault.save(&mut d).is_err());
                rejected = true;
            }
            "replaced-handle" => {
                let d = vault.load(&path).unwrap();
                let handle = vault.open_move_source(&path).unwrap();
                // Atomically substitute identical bytes under a NEW file identity.
                let staging = tempfile::NamedTempFile::new_in(root.path()).unwrap();
                fs::write(staging.path(), files[&path].as_bytes()).unwrap();
                staging.persist(root.path().join(&path)).unwrap();
                assert!(
                    vault
                        .move_document(&d, &handle, Path::new("trap.md"))
                        .is_err()
                );
                assert!(!root.path().join("trap.md").exists());
                rejected = true;
            }
            _ => unreachable!(),
        }
        let mut seen = BTreeMap::new();
        for dir in ["one", "two", "東京"] {
            for e in fs::read_dir(root.path().join(dir)).unwrap().flatten() {
                seen.insert(
                    PathBuf::from(dir).join(e.file_name()),
                    fs::read_to_string(e.path()).unwrap(),
                );
            }
        }
        assert_eq!(seen, files, "step {step}");
        writeln!(out,"{}",serde_json::json!({"step":step,"state":if rejected{"rejected_expected"}else{"verified"},"live":files.len(),"trash":trash.len()})).unwrap();
    }
    for (p, s) in &trash {
        assert_eq!(fs::read(p).unwrap(), s.as_bytes());
    }
    let start = Instant::now();
    loop {
        let c = catalog.snapshot();
        let actual: BTreeSet<_> = c
            .directories
            .values()
            .flat_map(|r| r.iter())
            .filter(|e| !e.directory)
            .map(|e| e.path.clone())
            .collect();
        if c.ready && actual == files.keys().cloned().collect() {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(8));
        std::thread::sleep(Duration::from_millis(10));
    }
}

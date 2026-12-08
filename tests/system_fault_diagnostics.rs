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

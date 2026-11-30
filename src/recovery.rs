//! A locked slot belongs to one live document. Startup may claim abandoned slots.
//! Slot names are generated locally; record paths are descriptive, never write authority.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

#[derive(Serialize, Deserialize, Clone)]
pub struct Draft {
    pub version: u8,
    pub vault: PathBuf,
    pub note: PathBuf,
    pub generation: u64,
    pub baseline: String,
    pub text: String,
    pub updated: SystemTime,
}
#[derive(Serialize, Deserialize)]
struct Record<T> {
    draft: T,
    text_sha256: String,
}

pub fn fingerprint(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone)]
pub struct Slot(Arc<Inner>);
struct Inner {
    dir: PathBuf,
    lease: Option<File>,
    state: Mutex<State>,
}
struct State {
    durable: u64,
    retired: u64,
}
impl Drop for Inner {
    fn drop(&mut self) {
        // Delete only an empty, owned slot. Never sweep recovery contents.
        if matches!(self.dir.join("draft.json").try_exists(), Ok(false)) {
            // A separate lease is held through removal. Windows handles opened
            // by Rust allow delete sharing.
            let _ = fs::remove_file(self.dir.join("lease"));
            drop(self.lease.take());
            let _ = fs::remove_dir(&self.dir);
        }
    }
}
// Recovery discovery and legacy import consider only doc-* directories.
const PREFLIGHT_PREFIX: &str = ".preflight-";

impl Slot {
    pub fn new(root: &Path) -> Result<Self> {
        Self::create(root, "doc-")
    }

    fn create(root: &Path, prefix: &str) -> Result<Self> {
        fs::create_dir_all(root)
            .with_context(|| format!("Create recovery root {}", root.display()))?;
        crate::portable::plain(root, true)
            .with_context(|| format!("Inspect recovery root {}", root.display()))?;
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(root)
            .with_context(|| format!("Create recovery slot directory in {}", root.display()))?;
        let path = dir.path().join("lease");
        let lease = File::create_new(&path)
            .with_context(|| format!("Create recovery lease {}", path.display()))?;
        lease
            .lock()
            .with_context(|| format!("Lock recovery lease {}", path.display()))?;
        Ok(Self(Arc::new(Inner {
            dir: dir.keep(),
            lease: Some(lease),
            state: Mutex::new(State {
                durable: 0,
                retired: 0,
            }),
        })))
    }
    pub fn checkpoint(&self, d: &Draft) -> Result<()> {
        self.checkpoint_with_sync(d, File::sync_all)
    }
    fn checkpoint_with_sync(
        &self,
        d: &Draft,
        sync: impl FnOnce(&File) -> std::io::Result<()>,
    ) -> Result<()> {
        let mut s = self
            .0
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Draft writer stopped"))?;
        if d.generation <= s.durable.max(s.retired) {
            return Ok(());
        }
        let mut temp =
            tempfile::NamedTempFile::new_in(&self.0.dir).context("Create recovery staging file")?;
        {
            let mut w = BufWriter::new(temp.as_file_mut());
            serde_json::to_writer(
                &mut w,
                &Record {
                    draft: d,
                    text_sha256: fingerprint(d.text.as_bytes()),
                },
            )
            .context("Serialize and write recovery record")?;
            w.flush().context("Flush recovery record")?;
        }
        sync(temp.as_file()).context("Sync recovery staging file")?;
        temp.persist(self.0.dir.join("draft.json"))
            .context("Publish recovery staging file as draft.json")?;
        s.durable = d.generation;
        Ok(())
    }
    pub fn retire(&self, generation: u64) -> Result<()> {
        let mut s = self
            .0
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Draft writer stopped"))?;
        if s.durable > generation {
            bail!("A newer recovery generation exists")
        }
        let path = self.0.dir.join("draft.json");
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        s.retired = s.retired.max(generation);
        Ok(())
    }
}
/// Exercise the same per-document I/O before an editable window is opened.
/// The reserved prefix also keeps a killed process's synthetic checkpoint out of recovery.
pub(crate) fn preflight(root: &Path) -> Result<()> {
    let slot = Slot::create(root, PREFLIGHT_PREFIX)?;
    let dir = slot.0.dir.clone();
    let mut draft = Draft {
        version: 1,
        vault: root.to_owned(),
        note: "preflight.md".into(),
        generation: 1,
        baseline: fingerprint(b""),
        text: String::new(),
        updated: SystemTime::now(),
    };
    slot.checkpoint(&draft)
        .with_context(|| format!("Publish recovery checkpoint in {}", dir.display()))?;
    draft.generation = 2;
    draft.text.push('2');
    slot.checkpoint(&draft)
        .with_context(|| format!("Replace recovery checkpoint in {}", dir.display()))?;
    slot.retire(draft.generation)
        .with_context(|| format!("Retire recovery checkpoint in {}", dir.display()))?;
    // Normal slot teardown is best-effort. At startup, any leftover lease or
    // directory means we cannot certify cleanup. Never sweep a recovery root.
    drop(slot);
    anyhow::ensure!(
        !dir.try_exists()
            .with_context(|| format!("Verify recovery slot removal at {}", dir.display()))?,
        "Could not remove recovery slot and lease at {}",
        dir.display()
    );
    Ok(())
}

pub struct Candidate {
    pub slot: Slot,
    pub draft: Draft,
}
pub(crate) fn read_draft(reader: impl std::io::Read) -> Result<Draft> {
    let record: Record<Draft> = serde_json::from_reader(reader).context("Invalid draft JSON")?;
    let draft = record.draft;
    if fingerprint(draft.text.as_bytes()) != record.text_sha256 {
        bail!("Recovery text checksum mismatch");
    }
    if draft.version != 1
        || draft.generation == 0
        || draft.generation == u64::MAX
        || !draft.vault.is_absolute()
        || draft.note.as_os_str().is_empty()
        || !draft
            .note
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        bail!("Unsupported recovery record")
    }
    Ok(draft)
}
pub fn discover(root: &Path) -> Result<(Vec<Candidate>, Vec<String>)> {
    let mut out = vec![];
    let mut errors = vec![];
    let entries = match fs::read_dir(root) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((out, errors)),
        Err(e) => return Err(e.into()),
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push(e.to_string());
                continue;
            }
        };
        if !entry.file_name().to_string_lossy().starts_with("doc-") {
            continue;
        }
        let dir = entry.path();
        let record = dir.join("draft.json");
        let load = || -> Result<Option<Candidate>> {
            if !entry.file_type()?.is_dir() {
                return Ok(None);
            }
            crate::portable::plain(&dir, true)?;
            crate::portable::plain(&dir.join("lease"), false)?;
            let lease = File::options()
                .read(true)
                .write(true)
                .open(dir.join("lease"))?;
            match lease.try_lock() {
                Ok(()) => {}
                Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
                Err(e) => return Err(e.into()),
            }
            if !record.try_exists()? {
                // Empty abandoned leases have no user content. Leave unfamiliar
                // staging files in place and surface their location.
                if fs::read_dir(&dir)?.any(|e| e.map_or(true, |e| e.file_name() != "lease")) {
                    bail!("Incomplete recovery checkpoint retained");
                }
                return Ok(None);
            }
            crate::portable::plain(&record, false)?;
            let draft = read_draft(BufReader::new(File::open(&record)?))?;
            let durable = draft.generation;
            Ok(Some(Candidate {
                draft,
                slot: Slot(Arc::new(Inner {
                    dir: dir.clone(),
                    lease: Some(lease),
                    state: Mutex::new(State {
                        durable,
                        retired: 0,
                    }),
                })),
            }))
        };
        match load() {
            Ok(Some(c)) => out.push(c),
            Ok(None) => {}
            Err(e) => errors.push(format!("{}: {e:#}", record.display())),
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.draft.updated));
    Ok((out, errors))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_crash_restore_and_stale_completion() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let a = Slot::new(root)?;
        let mut d = Draft {
            version: 1,
            vault: root.into(),
            note: "A.md".into(),
            generation: 1,
            baseline: fingerprint(b"base"),
            text: "\u{feff}editor\r\n".into(),
            updated: SystemTime::now(),
        };
        a.checkpoint(&d)?;
        assert!(discover(root)?.0.is_empty());
        drop(a);
        for _ in 0..2 {
            let items = discover(root)?.0;
            assert_eq!(items[0].draft.text, d.text);
        }
        let c = discover(root)?.0.pop().unwrap();
        d.generation = 2;
        d.text.push('2');
        c.slot.checkpoint(&d)?;
        assert!(c.slot.retire(1).is_err());
        drop(c);
        let c = discover(root)?.0.pop().unwrap();
        assert_eq!(c.draft.text, d.text);
        c.slot.retire(2)?;
        c.slot.checkpoint(&d)?;
        drop(c);
        assert!(discover(root)?.0.is_empty());
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn corrupt_record_does_not_hide_a_valid_draft() -> Result<()> {
    let root = tempfile::tempdir()?;
    let bad = root.path().join("doc-incomplete");
    fs::create_dir(&bad)?;
    File::create(bad.join("lease"))?;
    fs::write(bad.join("draft.json"), b"{")?;
    let slot = Slot::new(root.path())?;
    let d = Draft {
        version: 1,
        vault: root.path().into(),
        note: "B.md".into(),
        generation: 1,
        baseline: fingerprint(b""),
        text: "valid".into(),
        updated: SystemTime::now(),
    };
    slot.checkpoint(&d)?;
    drop(slot);
    let (available, warnings) = discover(root.path())?;
    assert_eq!(available[0].draft.text, "valid");
    assert_eq!(warnings.len(), 1);
    assert_eq!(fs::read(bad.join("draft.json"))?, b"{");
    Ok(())
}

#[cfg(test)]
#[test]
fn failed_checkpoint_preserves_the_last_durable_generation() -> Result<()> {
    let profile = tempfile::tempdir()?;
    let slot = Slot::new(profile.path())?;
    let mut draft = Draft {
        version: 1,
        vault: profile.path().into(),
        note: "Note.md".into(),
        generation: 1,
        baseline: fingerprint(b""),
        text: "first".into(),
        updated: SystemTime::now(),
    };
    slot.checkpoint(&draft)?;
    draft.generation = 2;
    draft.text = "later".into();
    let failed = slot.checkpoint_with_sync(&draft, |_| {
        Err(std::io::Error::from(std::io::ErrorKind::StorageFull))
    });
    assert!(failed.is_err());
    drop(slot);
    let candidate = discover(profile.path())?.0.pop().unwrap();
    assert_eq!(candidate.draft.generation, 1);
    assert_eq!(candidate.draft.text, "first");
    candidate.slot.checkpoint(&draft)?;
    drop(candidate);
    assert_eq!(
        discover(profile.path())?.0.pop().unwrap().draft.text,
        "later"
    );
    Ok(())
}

#[test]
fn interrupted_preflight_cannot_present_a_draft_or_displace_user_data() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut draft = Draft {
        version: 1,
        vault: root.into(),
        note: "Note.md".into(),
        generation: 1,
        baseline: fingerprint(b""),
        text: "user draft\r\n東京".into(),
        updated: SystemTime::now(),
    };
    let user = Slot::new(root)?;
    user.checkpoint(&draft)?;
    let record = user.0.dir.join("draft.json");
    let bytes = fs::read(&record)?;
    drop(user);

    // Reproduce the on-disk state after process death between replace and retire.
    let interrupted = Slot::create(root, PREFLIGHT_PREFIX)?;
    draft.text = "synthetic".into();
    interrupted.checkpoint(&draft)?;
    draft.generation += 1;
    interrupted.checkpoint(&draft)?;
    let synthetic = interrupted.0.dir.join("draft.json");
    drop(interrupted);
    assert_eq!(read_draft(File::open(&synthetic)?)?.generation, 2);

    for _ in 0..3 {
        preflight(root)?;
        assert_eq!(fs::read_dir(root)?.count(), 2);
        let (items, warnings) = discover(root)?;
        assert!(warnings.is_empty());
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].draft.text, "user draft\r\n東京");
        assert_eq!(fs::read(&record)?, bytes);
    }
    Ok(())
}

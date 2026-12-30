//! The executable owns one data directory. Only an explicit import reads an old profile.
use anyhow::{Context, Result, ensure};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub mod publication;

use crate::{config::Session, recovery, vault::Vault};
mod preferences;
mod single;
pub use single::SingleFile;

pub fn data_root() -> Result<PathBuf> {
    let exe = dunce::canonicalize(std::env::current_exe()?)?;
    Ok(exe
        .parent()
        .context("Missing executable directory")?
        .join("data"))
}

pub(crate) fn plain(path: &Path, directory: bool) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    let linked = {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let linked = meta.file_type().is_symlink();
    if linked
        || !(if directory {
            meta.is_dir()
        } else {
            meta.is_file()
        })
    {
        return Err(io::Error::other(format!(
            "Unexpected file type or link at {}",
            path.display()
        )));
    }
    Ok(())
}

pub(crate) fn directory(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => plain(path, true),
        Err(e) => Err(e),
    }
}

fn optional_file(path: &Path) -> io::Result<bool> {
    match plain(path, false) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub struct Portable {
    root: PathBuf,
    _owner: File,
}
impl Portable {
    pub fn acquire(root: PathBuf) -> Result<Self> {
        directory(&root)?;
        // Compare vaults and the data directory in the same canonical namespace.
        let root = dunce::canonicalize(root)?;
        let path = root.join("instance.lock");
        optional_file(&path)?;
        let mut options = File::options();
        options.create(true).truncate(false).read(true).write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
            options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
        }
        let owner = options.open(path)?;
        owner.try_lock().context("Cannot take ownership of portable data. Close other NXMD instances using this installation and retry")?;
        Ok(Self {
            root,
            _owner: owner,
        })
    }

    pub fn session_path(&self) -> PathBuf {
        self.root.join("profile/session.json")
    }

    pub fn recovery_root(&self) -> PathBuf {
        self.root.join("profile/recovery-v1")
    }

    pub fn open_vault(&self, path: &Path) -> Result<Vault> {
        let vault = Vault::open(path)?;
        ensure!(
            !vault.root.starts_with(&self.root) && !self.root.starts_with(&vault.root),
            "Choose a vault separate from NXMD's portable data directory"
        );
        Ok(vault)
    }

    /// Check real create/write/flush/remove operations before constructing an editable window.
    pub fn prepare(&self) -> Result<PathBuf> {
        let profile = self.root.join("profile");
        if !profile.try_exists()? {
            for entry in fs::read_dir(&self.root)? {
                ensure!(
                    !entry?.file_name().to_string_lossy().starts_with(".import-"),
                    "Interrupted legacy import. Retry --migrate-legacy before launching the editor, or set this extraction aside for inspection"
                );
            }
        }
        directory(&profile)?;
        let session = self.session_path();
        optional_file(&session)?;
        let recovery = self.recovery_root();
        directory(&recovery)
            .with_context(|| format!("Prepare recovery directory {}", recovery.display()))?;
        let mut probe = tempfile::NamedTempFile::new_in(&profile)
            .with_context(|| format!("Create session test file in {}", profile.display()))?;
        probe
            .write_all(b"nxmd")
            .with_context(|| format!("Write session test file in {}", profile.display()))?;
        probe
            .as_file()
            .sync_all()
            .with_context(|| format!("Sync session test file in {}", profile.display()))?;
        probe
            .close()
            .with_context(|| format!("Remove session test file in {}", profile.display()))?;
        recovery::preflight(&recovery)?;
        Ok(session)
    }

    /// Publish an entire validated snapshot at once. Only a fresh destination accepts an import.
    pub fn import(&self, legacy: &Path) -> Result<()> {
        self.import_with(legacy, || {})
    }

    fn import_with(&self, legacy: &Path, before_publish: impl FnOnce()) -> Result<()> {
        plain(legacy, true)?;
        let legacy = dunce::canonicalize(legacy)?;
        let root = dunce::canonicalize(&self.root)?;
        ensure!(
            !legacy.starts_with(&root) && !root.starts_with(&legacy),
            "Source and destination profiles overlap"
        );
        let profile = root.join("profile");
        ensure!(
            matches!(fs::symlink_metadata(&profile),Err(e) if e.kind()==io::ErrorKind::NotFound),
            "Portable profile already exists. Import into a fresh extraction. Existing portable data was retained"
        );
        let stage = tempfile::Builder::new()
            .prefix(".import-")
            .tempdir_in(&root)?;
        let session = legacy.join("session.json");
        let get_session = || -> Result<Option<Vec<u8>>> {
            if optional_file(&session)? {
                Ok(Some(crate::config::read_limited(&File::open(&session)?)?))
            } else {
                Ok(None)
            }
        };
        let captured = get_session()?;
        if let Some(bytes) = &captured {
            // Import still copies the original bytes, including incomplete legacy
            // seeds. Protected profiles must pass the complete versioned reader.
            if serde_json::from_slice::<Session>(bytes).is_err() {
                crate::config::decode(bytes).context("Invalid legacy session")?;
            }
            write_new(&stage.path().join("session.json"), bytes)?;
        }
        let source = legacy.join("recovery-v1");
        let target = stage.path().join("recovery-v1");
        directory(&target)?;
        let slots = legacy_slots(&source)?;
        let mut leases = Vec::new();
        let mut copied = 0;
        for dir in &slots {
            plain(dir, true)?;
            let lease = dir.join("lease");
            plain(&lease, false)?;
            let lease = File::open(lease)?;
            lease.try_lock().with_context(|| {
                format!(
                    "Busy legacy recovery slot {}. Close the legacy editor and retry",
                    dir.display()
                )
            })?;
            leases.push(lease);
            let record = dir.join("draft.json");
            if !optional_file(&record)? {
                ensure!(
                    fs::read_dir(dir)?.all(|e| e.is_ok_and(|e| e.file_name() == "lease")),
                    "Incomplete legacy slot retained at {}",
                    dir.display()
                );
                continue;
            }
            let bytes = fs::read(record)?;
            recovery::read_draft(bytes.as_slice())?;
            let dest = target.join(dir.file_name().unwrap());
            directory(&dest)?;
            write_new(&dest.join("lease"), b"")?;
            write_new(&dest.join("draft.json"), &bytes)?;
            copied += 1;
        }
        ensure!(
            captured.is_some() || copied > 0,
            "No legacy session or recoverable drafts found"
        );
        ensure!(
            slots == legacy_slots(&source)? && captured == get_session()?,
            "Legacy profile changed during import. Close the legacy editor and retry"
        );
        // Both editors and imports take the data-root lock. The destination never exists
        // during a supported import. A killed process leaves only inactive staging data.
        before_publish();
        publish_new_profile(stage.path(), &profile)
            .context("Cannot publish imported portable profile")?;
        Ok(())
    }
}

/// Keep even an empty directory installed by another writer.
fn publish_new_profile(source: &Path, dest: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::MoveFileW;
        let wide = |p: &Path| {
            p.as_os_str()
                .encode_wide()
                .chain(Some(0))
                .collect::<Vec<_>>()
        };
        let source = wide(source);
        let dest = wide(dest);
        if unsafe { MoveFileW(source.as_ptr(), dest.as_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(any(target_os = "linux", target_vendor = "apple"))]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        Ok(renameat_with(
            CWD,
            source,
            CWD,
            dest,
            RenameFlags::NOREPLACE,
        )?)
    }
    #[cfg(not(any(windows, target_os = "linux", target_vendor = "apple")))]
    Err(io::Error::other(
        "This platform lacks a supported no-overwrite directory rename",
    ))
}

fn legacy_slots(root: &Path) -> Result<Vec<PathBuf>> {
    match plain(root, true) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with("doc-") {
            paths.push(entry.path());
        }
    }
    paths.sort();
    Ok(paths)
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{process::Command, time::SystemTime};

    #[test]
    fn exclusive_owner_blocks_second_editor_and_releases_on_drop() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("Portable 東京");
        let a = Portable::acquire(root.clone())?;
        let path = a.prepare()?;
        assert_eq!(
            path,
            dunce::canonicalize(&root)?.join("profile/session.json")
        );
        assert!(Portable::acquire(root.clone()).is_err());
        assert!(a.open_vault(&root).is_err());
        assert!(a.open_vault(temp.path()).is_err());
        drop(a);
        let b = Portable::acquire(root)?;
        assert_eq!(b.prepare()?, path);
        Ok(())
    }

    #[test]
    fn import_preserves_original_and_active_lease_then_retirement_is_independent() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let src = temp.path().join("old");
        let slots = src.join("recovery-v1");
        let a = recovery::Slot::new(&slots)?;
        let text = "\u{feff}Москва 東京\r\n";
        a.checkpoint(&recovery::Draft {
            version: 1,
            vault: temp.path().into(),
            note: "A.md".into(),
            generation: 7,
            baseline: recovery::fingerprint(b"base"),
            text: text.into(),
            updated: SystemTime::now(),
        })?;
        let session = br#"{"active":2}"#;
        fs::write(src.join("session.json"), session)?;
        fs::write(src.join("foreign.txt"), b"ignore")?;
        let data = temp.path().join("data");
        let owner = Portable::acquire(data.clone())?;
        assert!(owner.import(&src).is_err());
        assert!(!data.join("profile").exists());
        drop(a);
        owner.import(&src)?;
        let loaded = owner.prepare()?;
        assert_eq!(fs::read(&loaded)?, session);
        assert!(owner.import(&src).is_err());
        assert!(!loaded.with_file_name("foreign.txt").exists());
        let draft = recovery::discover(&loaded.with_file_name("recovery-v1"))?
            .0
            .pop()
            .unwrap();
        assert_eq!(draft.draft.text, text);
        draft.slot.retire(7)?;
        drop(draft);
        assert_eq!(recovery::discover(&slots)?.0[0].draft.text, text);
        assert_eq!(fs::read(src.join("session.json"))?, session);
        Ok(())
    }

    // Child exits without Drop after all copies are durable, immediately before publication.
    #[test]
    fn interrupted_import_has_one_publication_point() -> Result<()> {
        const CHILD: &str = "NXMD_TEST_INTERRUPT_IMPORT";
        if let Some(dir) = std::env::var_os(CHILD) {
            let path = PathBuf::from(dir);
            let owner = Portable::acquire(path.join("data"))?;
            owner.import_with(&path.join("old"), || std::process::exit(19))?;
            panic!("expected child interruption");
        }
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        fs::create_dir(&source)?;
        let bytes = b"{\"active\":9}";
        fs::write(source.join("session.json"), bytes)?;
        let status = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "portable::tests::interrupted_import_has_one_publication_point",
            ])
            .env(CHILD, temp.path())
            .status()?;
        assert_eq!(status.code(), Some(19));
        let root = temp.path().join("data");
        let owner = Portable::acquire(root.clone())?;
        assert!(!root.join("profile").exists());
        assert!(owner.prepare().is_err());
        owner.import(&source)?;
        assert_eq!(fs::read(owner.prepare()?)?, bytes);
        assert_eq!(fs::read(source.join("session.json"))?, bytes);
        Ok(())
    }

    #[test]
    fn malformed_draft_blocks_entire_import_without_overwriting_either_profile() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("legacy");
        let slot = source.join("recovery-v1/doc-broken");
        fs::create_dir_all(&slot)?;
        fs::write(slot.join("lease"), b"")?;
        fs::write(slot.join("draft.json"), b"broken")?;
        fs::write(source.join("session.json"), b"{}")?;
        let root = temp.path().join("data");
        let owner = Portable::acquire(root.clone())?;
        assert!(owner.import(&source).is_err());
        assert!(!root.join("profile").exists());
        assert_eq!(fs::read(slot.join("draft.json"))?, b"broken");
        let path = owner.prepare()?;
        fs::write(&path, b"existing destination")?;
        assert!(owner.import(&source).is_err());
        assert_eq!(fs::read(path)?, b"existing destination");
        Ok(())
    }

    #[test]
    fn concurrent_empty_destination_is_not_replaced() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        fs::create_dir(&source)?;
        fs::write(source.join("session.json"), b"{}")?;
        let data = temp.path().join("data");
        let p = Portable::acquire(data.clone())?;
        let destination = data.join("profile");
        assert!(
            p.import_with(&source, || fs::create_dir(&destination).unwrap())
                .is_err()
        );
        assert_eq!(fs::read_dir(destination)?.count(), 0);
        assert_eq!(fs::read(source.join("session.json"))?, b"{}");
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn junction_and_alternate_case_cannot_open_data_as_a_vault() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("Data");
        let p = Portable::acquire(root.clone())?;
        let session = p.prepare()?;
        let alias = temp.path().join("alias");
        let status = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&alias)
            .arg(&root)
            .status()?;
        assert!(status.success());
        assert!(p.open_vault(&alias).is_err());
        assert!(p.open_vault(&alias.join("profile")).is_err());
        assert!(p.open_vault(&temp.path().join("DATA")).is_err());
        assert_eq!(
            session.parent().unwrap(),
            dunce::canonicalize(alias.join("profile"))?
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn linked_state_is_rejected_without_writing_to_target() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let outside = temp.path().join("outside");
        fs::create_dir(&outside)?;
        let data = temp.path().join("data");
        std::os::unix::fs::symlink(&outside, &data)?;
        assert!(Portable::acquire(data.clone()).is_err());
        fs::remove_file(&data)?;
        let owner = Portable::acquire(data.clone())?;
        std::os::unix::fs::symlink(&outside, data.join("profile"))?;
        assert!(owner.prepare().is_err());
        assert_eq!(fs::read_dir(&outside)?.count(), 0);
        Ok(())
    }
}

//! A folder is one directory entry, never a sequence of child moves. The
//! workspace excludes active descendants for the duration of this operation.
mod references;

use crate::{
    attachments::DirectoryPins,
    note_move::identity,
    portable,
    vault::{Vault, validate_relative},
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// A successful kernel call followed by incomplete readback. Never retry
/// automatically, recreate the source, or attempt a compensating rename.
#[derive(Debug)]
pub struct UnverifiedFolder(pub PathBuf);

impl std::fmt::Display for UnverifiedFolder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Folder moved but verification failed. Inspect both paths, including {}. Reopen the vault before further folder changes.",
            self.0.display()
        )
    }
}

/// Keep an object alive across a prompt. A later object with the same name
/// (even with identical children) does not inherit permission to move.
pub struct Folder {
    source: PathBuf,
    vault: Vault,
    key: String,
    original: File,
    protected_bytes: usize,
    live: Vec<OpenFile>,
}

struct OpenFile {
    path: PathBuf,
    note: Option<(String, Vec<u8>)>,
}

pub fn visible_path(path: &Path) -> Result<()> {
    validate_relative(path)?;
    let raw = path.to_str().context("Use a Unicode filename")?;
    ensure!(
        !raw.is_empty()
            && raw
                .split(std::path::is_separator)
                .all(|s| !s.trim().is_empty()
                    && !s.starts_with('.')
                    && s.encode_utf16().count() <= 255)
            && path.iter().count() <= 64
            && raw.len() <= 4096,
        "Use visible names without . or .. and at most 64 levels"
    );
    Ok(())
}

pub fn below(path: &Path, prefix: &Path) -> bool {
    let mut parts = path.iter();
    prefix.iter().all(|part| {
        parts.next().is_some_and(|p| {
            p.to_string_lossy().to_uppercase() == part.to_string_lossy().to_uppercase()
        })
    })
}

fn open_dir(path: &Path, _rename: bool) -> Result<File> {
    portable::plain(path, true)?;
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::*;
        options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
        if _rename {
            options
                .access_mode(FILE_READ_ATTRIBUTES | DELETE)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
        } else {
            options.access_mode(FILE_READ_ATTRIBUTES);
        }
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    ensure!(meta.is_dir(), "Missing directory");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::*;
        ensure!(
            meta.file_attributes()
                & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_REPARSE_POINT)
                == 0,
            "Hidden, system and reparse folders are protected"
        );
    }
    Ok(file)
}

// Use the same handle-pinned namespace as imports. On Linux the returned
// paths address open directories via /proc, including the actual renameat.
fn pin(pins: &mut DirectoryPins, vault: &Vault, dir: &Path) -> Result<PathBuf> {
    let mut current = pins.pin(&vault.root, &vault.root, true)?;
    let mut expected = vault.root.clone();
    for part in dir {
        expected.push(part);
        current = pins.pin(&current.join(part), &expected, false)?;
    }
    Ok(current)
}

fn absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
        Ok(_) => bail!("A file or folder already has that name"),
    }
}

fn no_drafts(root: &Path) -> Result<()> {
    portable::plain(root, true)?;
    // A record can be leased by a review window or retained after a
    // failed cleanup. Only a proven abandoned, lease-only slot is inert.
    for (i, entry) in fs::read_dir(root)?.enumerate() {
        ensure!(i < 4096, "Too many recovery entries to inspect");
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with("doc-") {
            continue;
        }
        let dir = entry.path();
        portable::plain(&dir, true)?;
        let lease = dir.join("lease");
        portable::plain(&lease, false)?;
        let lock = File::open(&lease)?;
        lock.try_lock().with_context(|| {
            format!(
                "Resolve active drafts before changing folders ({})",
                dir.display()
            )
        })?;
        for file in fs::read_dir(&dir)? {
            ensure!(
                file?.file_name() == "lease",
                "Resolve retained recovery data before changing folders ({})",
                dir.display()
            );
        }
    }
    Ok(())
}

impl Folder {
    pub fn select(vault: &Vault, key: &str, source: &Path) -> Result<Self> {
        visible_path(source)?;
        ensure!(
            vault.explorer_identity()? == key,
            "Vault changed. Reopen the vault"
        );
        let mut pins = DirectoryPins::default();
        let parent = pin(&mut pins, vault, source.parent().unwrap())?;
        let path = parent.join(source.file_name().unwrap());
        let original = open_dir(&path, false)?;
        ensure!(
            dunce::canonicalize(path)? == vault.root.join(source),
            "Indirect folder name"
        );
        Ok(Self {
            source: source.into(),
            original,
            live: Vec::new(),
            protected_bytes: 0,
            vault: vault.clone(),
            key: key.to_owned(),
        })
    }

    /// Bounded snapshots of clean tabs outside the subtree. Recheck
    /// committed text against the scan that determines link ownership.
    pub fn protect_open(
        &mut self,
        path: &Path,
        doc: Option<&crate::vault::Document>,
    ) -> Result<()> {
        ensure!(
            self.live.len() < 1024,
            "Close some tabs before moving folders"
        );
        let note = if let Some(doc) = doc {
            ensure!(doc.path == path, "The open note changed");
            let id = doc
                .location()
                .context("Reopen the note to verify its identity")?;
            self.protected_bytes = self.protected_bytes.saturating_add(doc.baseline().len());
            ensure!(
                self.protected_bytes <= 16 * 1024 * 1024,
                "Close large notes before changing folders"
            );
            Some((id.to_owned(), doc.baseline().to_vec()))
        } else {
            None
        };
        self.live.push(OpenFile {
            path: path.into(),
            note,
        });
        Ok(())
    }

    /// Run off the UI thread, with navigation, mutation and exit fenced.
    /// None allocates a fresh in-vault trash slot. Return its relative path.
    pub fn relocate(self, target: Option<&Path>, recovery: &Path) -> Result<PathBuf> {
        self.transact(target, recovery, || Ok(()), || Ok(()))
    }

    fn transact(
        self,
        target: Option<&Path>,
        recovery: &Path,
        before: impl FnOnce() -> Result<()>,
        after: impl FnOnce() -> Result<()>,
    ) -> Result<PathBuf> {
        let vault = &self.vault;
        let old = &self.source;
        ensure!(
            vault.explorer_identity()? == self.key,
            "Vault identity changed"
        );
        no_drafts(recovery)?;
        let mut pins = DirectoryPins::default();
        let source_parent = pin(&mut pins, vault, old.parent().unwrap())?;
        let source = source_parent.join(old.file_name().unwrap());
        let file = open_dir(&source, false)?;
        ensure!(
            identity(&file)? == identity(&self.original)?,
            "Selected folder was replaced"
        );
        let requested = if let Some(new) = target {
            visible_path(new)?;
            ensure!(
                !below(new, old),
                "Cannot move a folder into itself or a descendant"
            );
            let parent = pin(&mut pins, vault, new.parent().unwrap())?;
            absent(&parent.join(new.file_name().unwrap()))?;
            Some((new.to_path_buf(), parent))
        } else {
            None
        };
        let initial = references::Snapshot::read(vault, old)?;
        initial.check(old, target)?;
        for tab in &self.live {
            ensure!(
                !below(&tab.path, old) && !target.is_some_and(|p| below(&tab.path, p)),
                "Close {} before changing its folder",
                tab.path.display()
            );
            initial.check_tab(vault, tab)?;
        }
        before()?;
        ensure!(
            initial == references::Snapshot::read(vault, old)?,
            "Vault changed during folder checks. Retry after editing stops"
        );
        no_drafts(recovery)?;
        let (new, parent) = if let Some(dest) = requested {
            dest
        } else {
            let root = pin(&mut pins, vault, Path::new(""))?;
            let trash = root.join(".nxmd-trash");
            portable::directory(&trash)?;
            let trash = pins.pin(&trash, &vault.root.join(".nxmd-trash"), false)?;
            // Never drop a TempDir pointing at retained user data.
            let slot = tempfile::Builder::new()
                .prefix("deleted-")
                .tempdir_in(&trash)?
                .keep();
            let rel = Path::new(".nxmd-trash").join(slot.file_name().unwrap());
            let parent = pins.pin(&slot, &vault.root.join(&rel), false)?;
            (rel.join(old.file_name().unwrap()), parent)
        };
        let dest = parent.join(new.file_name().unwrap());
        absent(&dest)?;
        let file = open_dir(&source, true)?;
        ensure!(
            identity(&file)? == identity(&self.original)?,
            "Selected folder was replaced"
        );
        ensure!(
            vault.explorer_identity()? == self.key
                && dunce::canonicalize(&source)? == vault.root.join(old)
                && dunce::canonicalize(&parent)? == vault.root.join(new.parent().unwrap())
                && identity(&open_dir(&source, false)?)? == identity(&file)?,
            "Folder or destination changed. Refresh the vault"
        );
        #[cfg(windows)]
        crate::note_move::rename_handle(&file, &dest)
            .context("Cannot move folder without replacing the destination")?;
        #[cfg(any(target_os = "linux", target_vendor = "apple"))]
        {
            use rustix::fs::{CWD, RenameFlags, renameat_with};
            renameat_with(CWD, &source, CWD, &dest, RenameFlags::NOREPLACE)
                .context("Cannot move folder without replacing the destination")?;
        }
        #[cfg(not(any(windows, target_os = "linux", target_vendor = "apple")))]
        bail!("No supported no-overwrite rename on this platform");
        (|| -> Result<()> {
            after()?;
            ensure!(
                dunce::canonicalize(&dest)? == vault.root.join(&new)
                    && identity(&file)? == identity(&open_dir(&dest, false)?)?
                    && vault.explorer_identity()? == self.key,
                "Folder destination changed"
            );
            // The verification walk pins ancestors without delete sharing.
            // Retain the original identity witness, release the DELETE access.
            drop(file);
            initial.verify_tree(vault, old, &new)?;
            ensure!(
                identity(&self.original)? == identity(&open_dir(&dest, false)?)?,
                "Destination changed during readback"
            );
            Ok(())
        })()
        .with_context(|| UnverifiedFolder(new.clone()))?;
        Ok(new)
    }
}

/// For inline creation, refuse indirect folders and never replace a file.
pub fn create(vault: &Vault, key: &str, path: &Path, directory: bool) -> Result<()> {
    visible_path(path)?;
    ensure!(vault.explorer_identity()? == key, "Vault changed");
    let mut pins = DirectoryPins::default();
    let parent = pin(&mut pins, vault, path.parent().unwrap())?;
    let dest = parent.join(path.file_name().unwrap());
    ensure!(vault.explorer_identity()? == key, "Vault changed");
    if directory {
        fs::create_dir(&dest)?;
    } else {
        File::create_new(&dest)?.sync_all()?;
    }
    portable::plain(&dest, directory)?;
    ensure!(
        dunce::canonicalize(dest)? == vault.root.join(path),
        "Check the newly created path before continuing"
    );
    Ok(())
}

#[cfg(test)]
mod tests;

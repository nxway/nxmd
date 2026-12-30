//! Vault boundaries and optimistic, atomic persistence. No Markdown reserialization.
pub use crate::note_move::UnverifiedMove;
use anyhow::{Context, Result, bail};
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

#[derive(Clone)]
pub struct Vault {
    pub root: PathBuf,
    // Keep the original directory alive across all clones of this vault.
    #[cfg(windows)]
    root_witness: std::sync::Arc<std::sync::OnceLock<fs::File>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub directory: bool,
}
pub struct Document {
    pub path: PathBuf,
    pub text: String,
    baseline: Vec<u8>,
    digest: std::sync::OnceLock<String>,
    // Optional presentation identity. Never grants authority to save or open.
    location: Option<String>,
    #[cfg(windows)]
    exfat: Option<fs::File>,
}
impl Document {
    pub fn from_bytes(path: PathBuf, baseline: Vec<u8>) -> Result<Self> {
        let text = String::from_utf8(baseline.clone()).context("Note is not UTF-8")?;
        Ok(Self {
            path,
            text,
            baseline,
            digest: Default::default(),
            location: None,
            #[cfg(windows)]
            exfat: None,
        })
    }
    #[cfg(windows)]
    fn check_witness(&self, named: &fs::File) -> Result<()> {
        if let Some(live) = &self.exfat {
            let key = presentation_id(live)?;
            anyhow::ensure!(
                self.location() == Some(&key) && key == presentation_id(named)?,
                "Note moved or replaced. Save a copy and reopen the note."
            );
        }
        Ok(())
    }

    /// Only after a verified handle rename. Retain the old key for moving
    /// a committed bookmark, never use it to identify the new directory entry.
    pub fn follow_move(&mut self, _destination: &Path) -> Result<Option<String>> {
        #[cfg(windows)]
        if let Some(live) = &self.exfat {
            let key = presentation_id(live)?;
            let named = crate::portable::publication::open(_destination, false, false)?;
            anyhow::ensure!(presentation_id(&named)? == key, "Moved note replaced");
            return Ok(self.location.replace(key));
        }
        Ok(None)
    }

    pub fn location(&self) -> Option<&str> {
        self.location.as_deref()
    }
    pub fn baseline_digest(&self) -> &str {
        self.digest
            .get_or_init(|| crate::recovery::fingerprint(&self.baseline))
    }
    pub fn baseline(&self) -> &[u8] {
        &self.baseline
    }
}
pub(crate) fn validate_relative(relative: &Path) -> Result<()> {
    if relative
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        bail!("Path must stay inside the vault");
    }
    if relative.components().any(|c| {
        c.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(".obsidian")
    }) {
        bail!("Protected configuration directory.");
    }
    for component in relative.components() {
        if let Component::Normal(name) = component {
            let name = name.to_string_lossy();
            let stem = name
                .split('.')
                .next()
                .unwrap_or("")
                .trim_end()
                .to_ascii_uppercase();
            let reserved = matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
            ) || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|n| {
                    matches!(
                        n,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            });
            if reserved
                || name.chars().any(char::is_control)
                || name.contains([':', '\\', '<', '>', '"', '|', '?', '*'])
                || name.ends_with(['.', ' '])
            {
                bail!("Unsupported Windows filename");
            }
        }
    }
    Ok(())
}
impl Vault {
    pub fn save_copy(&self, relative: &Path, text: &str) -> Result<()> {
        let path = self.resolve(relative)?;
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path)?;
        Ok(())
    }
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = dunce::canonicalize(root.as_ref())?;
        if !root.is_dir() {
            bail!("Vault must be a directory");
        }
        Ok(Self {
            root,
            #[cfg(windows)]
            root_witness: Default::default(),
        })
    }
    pub fn resolve(&self, relative: &Path) -> Result<PathBuf> {
        validate_relative(relative)?;
        let path = self.root.join(relative);
        let mut parent = path.as_path();
        while !parent.exists() {
            parent = parent.parent().context("Invalid path")?;
        }
        self.contained(parent)?;
        Ok(path)
    }
    // Existing files need no search for a future parent. Use the same
    // canonical path for the boundary decision and the caller's comparison.
    fn contained(&self, path: &Path) -> Result<PathBuf> {
        let canonical = dunce::canonicalize(path)?;
        let inside = canonical
            .strip_prefix(&self.root)
            .context("Symlink escapes vault")?;
        if inside.components().any(|c| {
            c.as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(".obsidian")
        }) {
            bail!("Protected configuration directory. This path points to it through an alias.");
        }
        Ok(canonical)
    }
    pub fn entries(&self, dir: &Path) -> Result<Vec<Entry>> {
        self.entries_until(dir, |_| false)?
            .context("Unexpected cancellation")
    }
    // Cancellation is neither a missing directory nor a successful partial scan.
    pub(crate) fn entries_until(
        &self,
        dir: &Path,
        cancel: impl Fn(&'static str) -> bool,
    ) -> Result<Option<Vec<Entry>>> {
        let directory_path = self.resolve(dir)?;
        let metadata = fs::symlink_metadata(&directory_path)?;
        if metadata.file_type().is_symlink() {
            bail!("Linked directories are not enumerated");
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                bail!("Reparse directories are not enumerated");
            }
        }
        let mut out = Vec::new();
        let mut listing = fs::read_dir(directory_path)?;
        loop {
            if cancel("enumerate") {
                return Ok(None);
            }
            let Some(entry) = listing.next() else { break };
            let entry = entry?;
            let name = entry.file_name();
            let kind = match entry.file_type() {
                Ok(k) => k,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            if name.to_string_lossy().starts_with('.') || kind.is_symlink() {
                continue;
            }
            let directory = kind.is_dir();
            let absolute = entry.path();
            let path = absolute.strip_prefix(&self.root)?.to_path_buf();
            // Never enumerate reparse points (including Windows junctions), hidden
            // metadata, or aliases that cannot pass the normal vault boundary.
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if entry.metadata()?.file_attributes() & (0x400 | 0x2 | 0x4) != 0 {
                    continue;
                }
            }
            if cancel("resolve") {
                return Ok(None);
            }
            if directory
                || crate::images::supported(&path)
                || path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                if validate_relative(&path).is_ok() && self.contained(&absolute).is_ok() {
                    out.push(Entry { path, directory });
                }
            }
        }
        drop(listing);
        Ok(sorted_entries(out, cancel))
    }
    pub fn create(&self, path: &Path, directory: bool) -> Result<()> {
        let path = self.resolve(path)?;
        if directory {
            fs::create_dir(path)?;
        } else {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?
                .sync_all()?;
        }
        Ok(())
    }
    pub fn load(&self, path: &Path) -> Result<Document> {
        let source = self.resolve(path)?;
        let mut file = fs::File::open(&source)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let mut doc = Document::from_bytes(path.into(), bytes)?;
        if let Ok(id) = crate::note_move::identity(&file) {
            #[cfg(windows)]
            {
                doc.exfat = id.witness(&source)?;
            }
            doc.location = presentation_key(&file, id).ok();
        }
        Ok(doc)
    }

    /// Prepared navigation snapshots and newly replaced files have no reusable
    /// read handle. Bind one time against the exact saved bytes.
    pub fn bind_location(&self, doc: &mut Document) {
        doc.location = self.inspect_location(doc, true).and_then(|(key, _file)| {
            #[cfg(windows)]
            {
                doc.exfat = crate::note_move::identity(&_file)?.witness(&self.resolve(&doc.path)?)?;
            }
            Ok(key)
        }).ok();
    }

    pub fn checked_location(&self, doc: &Document, verify_bytes: bool) -> Result<String> {
        Ok(self.inspect_location(doc, verify_bytes)?.0)
    }

    fn inspect_location(&self, doc: &Document, verify_bytes: bool) -> Result<(String, fs::File)> {
        let path = self.resolve(&doc.path)?;
        let mut component = self.root.clone();
        for part in doc.path.iter() {
            component.push(part);
            crate::portable::plain(&component, component != path)?;
        }
        anyhow::ensure!(dunce::canonicalize(&path)? == path, "Indirect note path");
        let mut file = fs::File::open(&path)?;
        #[cfg(windows)]
        doc.check_witness(&file)?;
        let key = presentation_id(&file)?;
        if verify_bytes {
            let mut data = Vec::new();
            (&mut file)
                .take(doc.baseline.len() as u64 + 1)
                .read_to_end(&mut data)?;
            anyhow::ensure!(data == doc.baseline, "Note changed");
            anyhow::ensure!(
                key == presentation_id(&fs::File::open(path)?)?,
                "Note replaced"
            );
        }
        Ok((key, file))
    }

    /// Read through the resolved pathname, keeping the read handle live until
    /// its identity is checked against the contained pathname after the read.
    pub fn read_source_snapshot(&self, relative: &Path) -> Result<(PathBuf, Vec<u8>)> {
        self.read_snapshot(relative, None)
    }

    /// Catalog entries can disappear or become aliases between listing and
    /// opening. Search only reads the original visible Markdown target.
    pub fn read_catalog_snapshot(
        &self,
        relative: &Path,
        max_bytes: usize,
    ) -> Result<(PathBuf, Vec<u8>)> {
        self.read_snapshot(relative, Some(max_bytes))
    }

    fn read_snapshot(&self, relative: &Path, limit: Option<usize>) -> Result<(PathBuf, Vec<u8>)> {
        validate_relative(relative)?;
        let target = self.contained(&self.root.join(relative))?;
        let path = target.strip_prefix(&self.root)?.to_owned();
        if limit.is_some() {
            anyhow::ensure!(
                path == relative
                    && path
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                    && !path
                        .components()
                        .any(|c| c.as_os_str().to_string_lossy().starts_with('.')),
                "Not a visible catalog note"
            );
            anyhow::ensure!(target.is_file(), "Expected a regular note");
        }
        // Preserve the fresh resolution immediately before open, including
        // for non-catalog callers that started from an in-vault alias.
        validate_relative(&path)?;
        anyhow::ensure!(
            self.contained(&target)? == target,
            "Snapshot target changed"
        );
        let mut file = fs::File::open(&target)?;
        let metadata = file.metadata()?;
        anyhow::ensure!(metadata.is_file(), "Expected a regular note");
        let mut bytes = Vec::new();
        if let Some(max) = limit {
            anyhow::ensure!(
                metadata.len() <= max as u64,
                "Note exceeds search size limit"
            );
            (&mut file)
                .take((max as u64).saturating_add(1))
                .read_to_end(&mut bytes)?;
            anyhow::ensure!(bytes.len() <= max, "Note exceeds search size limit");
        } else {
            file.read_to_end(&mut bytes)?;
        }
        let checked = self.contained(&target)?;
        anyhow::ensure!(
            checked == target
                && crate::note_move::identity(&file)?
                    == crate::note_move::identity(&fs::File::open(checked)?)?,
            "Snapshot target changed while reading"
        );
        Ok((path, bytes))
    }
    pub fn save(&self, doc: &mut Document) -> Result<()> {
        self.save_checked(doc, |_, _| Ok(()))
    }

    // A standalone file also has a lifetime-bound identity, independent of
    // its bytes. Check it after staging, immediately before replacement.
    pub(crate) fn save_checked(
        &self,
        doc: &mut Document,
        before_replace: impl FnOnce(&Document, &fs::File) -> Result<()>,
    ) -> Result<()> {
        let path = self.resolve(&doc.path)?;
        self.verify(doc)?;
        if doc.text.as_bytes() == doc.baseline {
            return Ok(());
        }
        #[cfg(windows)]
        if self.root_witness.get().is_some() {
            anyhow::ensure!(
                doc.exfat.is_some(),
                "Cannot verify the original note. Save a copy and reopen the note."
            );
        }
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
        temp.write_all(doc.text.as_bytes())?;
        temp.as_file().sync_all()?;
        // Recheck after preparing the replacement. Non-cooperating writers can still race.
        if fs::read(&path)? != doc.baseline {
            bail!("External change detected during save");
        }
        #[cfg(windows)]
        if doc.exfat.is_some() {
            doc.check_witness(&fs::File::open(&path)?)?;
        }
        before_replace(doc, temp.as_file())?;
        #[cfg(windows)]
        crate::windows_save::commit(&path, temp, &doc.baseline, doc.text.as_bytes(), &mut doc.exfat)?;
        #[cfg(not(windows))]
        temp.persist(&path).map_err(|e| e.error)?;
        doc.baseline = doc.text.as_bytes().to_vec();
        doc.digest.take();
        doc.location = None;
        #[cfg(windows)]
        if let Some(live) = &doc.exfat {
            doc.location = Some(presentation_id(live)?);
        }
        Ok(())
    }
    /// Move into a newly allocated recovery directory; no destructive deletion.
    pub fn trash(&self, relative: &Path) -> Result<PathBuf> {
        let source = self.resolve(relative)?;
        if source == self.root {
            bail!("Cannot delete the vault root");
        }
        let trash = self.resolve(Path::new(".nxmd-trash"))?;
        fs::create_dir_all(&trash)?;
        let slot = tempfile::Builder::new()
            .prefix("deleted-")
            .tempdir_in(trash)?
            .keep();
        let dest = slot.join(source.file_name().context("Missing filename")?);
        fs::rename(source, &dest)?;
        Ok(dest)
    }
    pub fn move_note(&self, from: &Path, to: &Path) -> Result<()> {
        #[cfg(windows)]
        let _parents = self.pin_move_parents(to)?;
        crate::note_move::move_note(&self.resolve(from)?, &self.resolve(to)?, None)
    }

    /// Keep the original file ID live while the destination picker is open.
    pub fn open_move_source(&self, path: &Path) -> Result<fs::File> {
        Ok(fs::File::open(self.resolve(path)?)?)
    }

    /// The picker handle must represent the editor's file, even if a
    /// replacement has identical contents. Check before any dirty save too.
    pub fn checked_move_source(&self, doc: &Document) -> Result<fs::File> {
        let handle = self.open_move_source(&doc.path)?;
        let key = doc.location().context("Missing source identity")?;
        anyhow::ensure!(
            key == presentation_id(&handle)? && key == self.checked_location(doc, false)?,
            "Source replaced or redirected"
        );
        Ok(handle)
    }

    /// Keep the validated parent stable as the tab's canonical spelling.
    pub fn move_destination(&self, relative: &Path) -> Result<PathBuf> {
        let dest = self.resolve(relative)?;
        let parent = dest.parent().context("Missing destination parent")?;
        #[cfg(windows)]
        {
            let mut dir = self.root.clone();
            for component in parent.strip_prefix(&self.root)? {
                dir.push(component);
                crate::portable::plain(&dir, true)?;
            }
        }
        let parent = dunce::canonicalize(parent)?;
        Ok(parent
            .strip_prefix(&self.root)
            .context("Canonical destination parent is outside the vault")?
            .join(dest.file_name().context("Missing destination filename")?))
    }

    // Hold each directory against replacement during the source read, the
    // kernel rename and the identity check. Never follow a redirected parent.
    #[cfg(windows)]
    pub(crate) fn pin_move_parents(&self, to: &Path) -> Result<Vec<fs::File>> {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use windows_sys::Win32::Storage::FileSystem::*;
        validate_relative(to)?;
        let mut path = self.root.clone();
        let mut pins = Vec::new();
        let parent = to.parent().context("Missing Move parent")?;
        for component in std::iter::once(None).chain(parent.iter().map(Some)) {
            if let Some(name) = component {
                path.push(name);
            }
            let handle = fs::File::options()
                .read(true)
                // The kernel needs to add the new directory entry. Deny
                // deletion/replacement of the directory, not child creation.
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&path)?;
            let info = handle.metadata()?;
            anyhow::ensure!(
                info.is_dir() && info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
                "Unexpected Move directory or reparse point"
            );
            pins.push(handle);
        }
        Ok(pins)
    }

    /// Move the saved version the tab expects. Revalidate on the rename handle.
    pub fn move_document(&self, doc: &Document, original: &fs::File, to: &Path) -> Result<()> {
        anyhow::ensure!(
            doc.location() == Some(presentation_id(original)?.as_str())
                && doc.location() == Some(self.checked_location(doc, false)?.as_str()),
            "Source file was replaced while choosing the destination"
        );
        anyhow::ensure!(
            self.move_destination(to)? == to,
            "Destination parent changed"
        );
        #[cfg(windows)]
        let _parents = self.pin_move_parents(to)?;
        crate::note_move::transact(
            &self.resolve(&doc.path)?,
            &self.resolve(to)?,
            Some((original, doc.baseline())),
            || {
                anyhow::ensure!(self.move_destination(to)? == to, "Move parent redirected");
                Ok(())
            },
        )
    }
    pub fn verify(&self, doc: &Document) -> Result<()> {
        validate_relative(&doc.path)?;
        let path = self.root.join(&doc.path);
        if let Err(error) = self.contained(&path) {
            // If replacement removed the target, preserve the unresolved
            // transaction warning after validating its surviving parent.
            #[cfg(windows)]
            crate::windows_save::check_pending(&self.resolve(&doc.path)?)?;
            return Err(error).with_context(|| format!("Cannot read {}", doc.path.display()));
        }
        #[cfg(windows)]
        crate::windows_save::check_pending(&path)?;
        // Read every byte through EOF on a match. If an external writer
        // replaces a small note with a huge file, one extra byte is enough
        // to prove a conflict without allocating the size of its replacement.
        let limit = doc.baseline.len() + 1;
        let mut bytes = Vec::with_capacity(limit);
        let file = fs::File::open(path)
            .with_context(|| format!("Cannot read {}", doc.path.display()))?;
        #[cfg(windows)]
        doc.check_witness(&file)?;
        file.take(limit as u64).read_to_end(&mut bytes)
            .with_context(|| format!("Cannot read {}", doc.path.display()))?;
        if bytes != doc.baseline {
            bail!("External change detected in {}", doc.path.display())
        }
        Ok(())
    }
    pub fn changed(&self, doc: &Document) -> bool {
        self.resolve(&doc.path)
            .and_then(|p| Ok(fs::read(p)?))
            .map_or(true, |b| b != doc.baseline)
    }
}

// Keep the cached natural key and stable ordering. Bound the indivisible
// sort to one run, then merge adjacent runs with cancellation between picks.
// An inconsistent comparator on cancellation would violate sort's contract.
fn sorted_entries(
    entries: Vec<Entry>,
    cancel: impl Fn(&'static str) -> bool,
) -> Option<Vec<Entry>> {
    const RUN: usize = 2048;
    let key = |e: &Entry| {
        (
            !e.directory,
            crate::natural::NaturalKey::new(
                &e.path.file_name().unwrap_or_default().to_string_lossy(),
            ),
        )
    };
    if cancel("sort") {
        return None;
    }
    if entries.len() <= RUN {
        let mut entries = entries;
        entries.sort_by_cached_key(key);
        return (!cancel("sorted")).then_some(entries);
    }
    let mut runs = Vec::new();
    let mut input = entries.into_iter();
    while input.len() > 0 {
        let mut run: Vec<_> = input.by_ref().take(RUN).map(|e| (key(&e), e)).collect();
        if cancel("run") {
            return None;
        }
        run.sort_by(|a, b| a.0.cmp(&b.0));
        runs.push(run);
    }
    while runs.len() > 1 {
        let mut next = Vec::with_capacity(runs.len().div_ceil(2));
        let mut pairs = runs.into_iter();
        while let Some(left) = pairs.next() {
            let Some(right) = pairs.next() else {
                next.push(left);
                break;
            };
            let mut merged = Vec::with_capacity(left.len() + right.len());
            let mut a = left.into_iter().peekable();
            let mut b = right.into_iter().peekable();
            while let (Some(x), Some(y)) = (a.peek(), b.peek()) {
                if cancel("merge") {
                    return None;
                }
                merged.push(if x.0 <= y.0 {
                    a.next().unwrap()
                } else {
                    b.next().unwrap()
                });
            }
            merged.extend(a);
            merged.extend(b);
            next.push(merged);
        }
        runs = next;
    }
    let mut sorted = Vec::with_capacity(runs[0].len());
    for (_, entry) in runs.pop().unwrap() {
        if cancel("sorted") {
            return None;
        }
        sorted.push(entry);
    }
    Some(sorted)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_order_matches_cached_keys_and_cancels_inside_sort() {
        let entries: Vec<_> = (0..10037)
            .rev()
            .map(|n| Entry {
                // Different paths can have equal sort keys. Keep input order for ties.
                path: format!(
                    "{n}/第{}a{}.md",
                    if n % 3 == 0 { "٤" } else { "４" },
                    n % 701
                )
                .into(),
                directory: n % 5 == 0,
            })
            .collect();
        let mut reference = entries.clone();
        reference.sort_by_cached_key(|e| {
            (
                !e.directory,
                crate::natural::NaturalKey::new(&e.path.file_name().unwrap().to_string_lossy()),
            )
        });
        assert_eq!(
            sorted_entries(entries.clone(), |_| false).unwrap(),
            reference
        );
        for when in ["run", "merge", "sorted"] {
            let count = std::cell::Cell::new(0);
            let result = sorted_entries(entries.clone(), |stage| {
                if stage != when {
                    return false;
                }
                count.set(count.get() + 1);
                count.get() == 3
            });
            assert!(result.is_none());
            assert_eq!(count.get(), 3);
        }
    }

    #[cfg(windows)]
    #[test]
    fn move_parent_stays_pinned_only_during_the_operation() -> Result<()> {
        let d = tempfile::tempdir()?;
        let vault = Vault::open(d.path())?;
        let original = vault.root.join("nested");
        let alternate = vault.root.join("retired");
        fs::create_dir_all(original.join("leaf"))?;
        let pins = vault.pin_move_parents(Path::new("nested/leaf/Moved.md"))?;
        assert_eq!(pins.len(), 3);
        assert!(fs::rename(&original, &alternate).is_err());
        assert!(fs::rename(original.join("leaf"), vault.root.join("other")).is_err());
        drop(pins);
        fs::rename(original, alternate)?;
        Ok(())
    }

    #[test]
    fn preserves_markdown_bytes() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let raw = "\u{feff}# 日本語\r\n\r\n**bold**  \r\n![[photo.png]]\r\n";
        fs::write(d.path().join("a.md"), raw)?;
        let mut doc = v.load(Path::new("a.md"))?;
        v.save(&mut doc)?;
        assert_eq!(fs::read(d.path().join("a.md"))?, raw.as_bytes());
        Ok(())
    }
    #[test]
    fn conflict_preserves_both_versions() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        v.create(Path::new("a.md"), false)?;
        let mut doc = v.load(Path::new("a.md"))?;
        doc.text = "mine".into();
        fs::write(d.path().join("a.md"), "theirs")?;
        assert!(v.save(&mut doc).is_err());
        assert_eq!(doc.text, "mine");
        assert_eq!(fs::read_to_string(d.path().join("a.md"))?, "theirs");
        Ok(())
    }
    #[test]
    fn exact_existing_reads_do_not_trust_size_time_or_new_target() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let path = Path::new("Σ.md");
        let absolute = v.root.join(path);
        fs::write(&absolute, b"saved")?;
        let stamp = fs::metadata(&absolute)?.modified()?;
        let doc = v.load(path)?;
        v.verify(&doc)?;
        for version in [b"Saved".as_slice(), b"saveD", b"save", b"saved!", b""] {
            fs::write(&absolute, version)?;
            fs::File::options()
                .write(true)
                .open(&absolute)?
                .set_modified(stamp)?;
            assert_eq!(fs::metadata(&absolute)?.modified()?, stamp);
            assert!(v.verify(&doc).is_err());
            assert_eq!(fs::read(&absolute)?, version);
        }
        let other = v.root.join("before.md");
        fs::rename(&absolute, &other)?;
        assert!(v.verify(&doc).is_err());
        fs::write(&absolute, b"saved")?;
        fs::File::options()
            .write(true)
            .open(&absolute)?
            .set_len(64 << 20)?;
        assert!(v.verify(&doc).is_err());
        assert_eq!(fs::metadata(&absolute)?.len(), 64 << 20);
        assert!(v.read_catalog_snapshot(path, 8 << 20).is_err());
        fs::write(&absolute, b"saved")?;
        v.verify(&doc)?;
        assert_eq!(
            v.read_catalog_snapshot(path, 5)?,
            (path.into(), b"saved".to_vec())
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn existing_path_rejects_external_and_protected_redirects() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let path = Path::new("safe.md");
        let absolute = v.root.join(path);
        fs::write(&absolute, b"base")?;
        let doc = v.load(path)?;
        fs::remove_file(&absolute)?;
        let outside = tempfile::tempdir()?;
        let hidden = v.root.join(".obsidian");
        fs::create_dir(&hidden)?;
        for dir in [outside.path(), hidden.as_path()] {
            fs::write(dir.join("same.md"), b"base")?;
            std::os::unix::fs::symlink(dir.join("same.md"), &absolute)?;
            assert!(v.verify(&doc).is_err());
            assert!(v.read_source_snapshot(path).is_err());
            assert!(v.read_catalog_snapshot(path, 5).is_err());
            fs::remove_file(&absolute)?;
        }
        Ok(())
    }

    #[test]
    fn boundary_and_collision() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        assert!(v.resolve(Path::new("../escape")).is_err());
        assert!(v.resolve(Path::new(".obsidian/config")).is_err());
        v.create(Path::new("a.md"), false)?;
        assert!(v.create(Path::new("a.md"), false).is_err());
        Ok(())
    }
}

impl Vault {
    /// Presentation key only. It never grants access or locates a moved vault.
    pub fn explorer_identity(&self) -> Result<String> {
        use crate::portable::plain;
        plain(&self.root, true)?;
        anyhow::ensure!(
            dunce::canonicalize(&self.root)? == self.root,
            "Vault redirected"
        );
        let mut options = fs::File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::{os::windows::fs::OpenOptionsExt, path::Prefix};
            use windows_sys::Win32::Storage::FileSystem::*;
            anyhow::ensure!(
                matches!(self.root.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_) | Prefix::VerbatimDisk(_))),
                "Expected a local drive"
            );
            options
                .access_mode(FILE_READ_ATTRIBUTES)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
        }
        let file = options.open(&self.root)?;
        let metadata = file.metadata()?;
        anyhow::ensure!(metadata.is_dir(), "Vault is no longer a directory");
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            anyhow::ensure!(
                metadata.file_attributes() & 0x400 == 0,
                "Vault is a reparse point"
            );
        }
        let id = crate::note_move::identity(&file)?;
        let key = presentation_key(&file, id)?;
        #[cfg(windows)]
        if id.is_exfat() || self.root_witness.get().is_some() {
            let original = self.root_witness.get_or_init(|| file);
            anyhow::ensure!(crate::note_move::identity(original)? == id, "Vault replaced");
        }
        Ok(key)
    }

    /// A filtered or inaccessible path is not a deletion. Never walk through
    /// an alias while checking a missing catalog row.
    pub fn confirm_missing_folder(&self, relative: &Path) -> bool {
        if validate_relative(relative).is_err() {
            return false;
        }
        let mut current = self.root.clone();
        for part in relative.components() {
            current.push(part);
            if let Err(e) = crate::portable::plain(&current, true) {
                return e.kind() == std::io::ErrorKind::NotFound;
            }
        }
        false
    }
}

// Volume, OS file ID and creation instant. Missing evidence disables reuse.
pub(crate) fn presentation_id(file: &fs::File) -> Result<String> {
    presentation_key(file, crate::note_move::identity(file)?)
}

fn presentation_key(file: &fs::File, id: crate::note_move::Id) -> Result<String> {
    let metadata = file.metadata()?;
    let birth = metadata
        .created()?
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    #[cfg(unix)]
    let mut bytes = [id.0.to_le_bytes(), id.1.to_le_bytes()].concat();
    #[cfg(windows)]
    let mut bytes = id.bytes();
    bytes.extend(birth.to_le_bytes());
    Ok(crate::recovery::fingerprint(&bytes))
}

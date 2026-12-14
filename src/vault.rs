//! Vault boundaries and optimistic, atomic persistence. No Markdown reserialization.
use anyhow::{Context, Result, bail};
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

#[derive(Clone)]
pub struct Vault {
    pub root: PathBuf,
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
}
impl Document {
    pub fn from_bytes(path: PathBuf, baseline: Vec<u8>) -> Result<Self> {
        let text = String::from_utf8(baseline.clone()).context("Note is not UTF-8")?;
        Ok(Self {
            path,
            text,
            baseline,
            digest: Default::default(),
        })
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
        bail!("Obsidian configuration is protected");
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
        Ok(Self { root })
    }
    pub fn resolve(&self, relative: &Path) -> Result<PathBuf> {
        validate_relative(relative)?;
        let path = self.root.join(relative);
        let mut parent = path.as_path();
        while !parent.exists() {
            parent = parent.parent().context("Invalid path")?;
        }
        let canonical_parent = dunce::canonicalize(parent)?;
        let inside = canonical_parent
            .strip_prefix(&self.root)
            .context("Symlink escapes vault")?;
        if inside.components().any(|c| {
            c.as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(".obsidian")
        }) {
            bail!("Obsidian configuration is protected through filesystem aliases too");
        }
        Ok(path)
    }
    pub fn entries(&self, dir: &Path) -> Result<Vec<Entry>> {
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
        for entry in fs::read_dir(directory_path)? {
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
            let path = entry.path().strip_prefix(&self.root)?.to_path_buf();
            // Never enumerate reparse points (including Windows junctions), hidden
            // metadata, or aliases that cannot pass the normal vault boundary.
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if entry.metadata()?.file_attributes() & (0x400 | 0x2 | 0x4) != 0 {
                    continue;
                }
            }
            if self.resolve(&path).is_err() {
                continue;
            }
            if directory
                || crate::images::supported(&path)
                || path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                out.push(Entry { path, directory });
            }
        }
        out.sort_by_cached_key(|e| {
            (
                !e.directory,
                crate::natural::NaturalKey::new(
                    &e.path.file_name().unwrap_or_default().to_string_lossy(),
                ),
            )
        });
        Ok(out)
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
        Document::from_bytes(path.into(), fs::read(self.resolve(path)?)?)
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
        let target = dunce::canonicalize(self.resolve(relative)?)?;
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
        let mut file = fs::File::open(self.resolve(&path)?)?;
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
        let checked = dunce::canonicalize(self.resolve(&path)?)?;
        anyhow::ensure!(
            checked == target
                && crate::note_move::identity(&file)?
                    == crate::note_move::identity(&fs::File::open(checked)?)?,
            "Snapshot target changed while reading"
        );
        Ok((path, bytes))
    }
    pub fn save(&self, doc: &mut Document) -> Result<()> {
        let path = self.resolve(&doc.path)?;
        self.verify(doc)?;
        if doc.text.as_bytes() == doc.baseline {
            return Ok(());
        }
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
        temp.write_all(doc.text.as_bytes())?;
        temp.as_file().sync_all()?;
        // Recheck after preparing the replacement. Non-cooperating writers can still race.
        if fs::read(&path)? != doc.baseline {
            bail!("External change detected during save");
        }
        #[cfg(windows)]
        crate::windows_save::commit(&path, temp, &doc.baseline, doc.text.as_bytes())?;
        #[cfg(not(windows))]
        temp.persist(&path).map_err(|e| e.error)?;
        doc.baseline = doc.text.as_bytes().to_vec();
        doc.digest.take();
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
        crate::note_move::move_note(&self.resolve(from)?, &self.resolve(to)?, None)
    }

    /// Keep the original file ID live while the destination picker is open.
    pub fn open_move_source(&self, path: &Path) -> Result<fs::File> {
        Ok(fs::File::open(self.resolve(path)?)?)
    }

    /// Move the saved version the tab expects. Revalidate on the rename handle.
    pub fn move_document(&self, doc: &Document, original: &fs::File, to: &Path) -> Result<()> {
        crate::note_move::move_note(
            &self.resolve(&doc.path)?,
            &self.resolve(to)?,
            Some((original, doc.baseline())),
        )
    }
    pub fn verify(&self, doc: &Document) -> Result<()> {
        let path = self.resolve(&doc.path)?;
        #[cfg(windows)]
        crate::windows_save::check_pending(&path)?;
        let bytes =
            fs::read(path).with_context(|| format!("Cannot read {}", doc.path.display()))?;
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

#[cfg(test)]
mod tests {
    use super::*;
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
        let (volume, id) = crate::note_move::identity(&file)?;
        #[cfg(unix)]
        let id = id.to_le_bytes();
        let birth = metadata
            .created()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let mut bytes = volume.to_le_bytes().to_vec();
        bytes.extend(id);
        bytes.extend(birth.to_le_bytes());
        Ok(crate::recovery::fingerprint(&bytes))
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

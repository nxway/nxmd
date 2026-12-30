//! Authority for one explicitly selected Markdown file, never a catalog root.
use super::{Portable, publication::open};
use crate::{
    note_move::identity,
    vault::{Document, Vault, presentation_id},
};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct SingleFile {
    path: PathBuf,
    parent: Vault, // Reuse the checked file operations only. Never expose a Vault to callers.
    directory_id: String,
    file_id: String,
}

fn target(owner: &Portable, path: &Path) -> Result<PathBuf> {
    let candidate = owner.local_target(path, "md")?;
    let canonical = dunce::simplified(&candidate).to_owned();
    ensure!(
        !canonical.components().any(|c| {
            c.as_os_str()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(".nxmd-save-")
        }),
        "Choose a note outside recovery transactions"
    );
    Ok(canonical)
}

impl SingleFile {
    /// Disambiguate an explicitly supplied vault directory named "notes.md".
    /// Do not stat a UNC path, device path or redirected parent to guess its type.
    pub fn file_argument(path: &Path) -> Result<Option<PathBuf>> {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            return Ok(None);
        }
        ensure!(
            !path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
            "Use a direct Markdown path"
        );
        #[cfg(windows)]
        ensure!(
            path.is_absolute()
                || (!path.has_root()
                    && !matches!(
                        path.components().next(),
                        Some(std::path::Component::Prefix(_))
                    )),
            "Choose a local file with an unambiguous drive"
        );
        let path = std::path::absolute(path)?;
        #[cfg(windows)]
        ensure!(
            super::preferences::local_drive(&path),
            "Choose a file on a local drive"
        );
        let mut dir = PathBuf::new();
        for part in path.components() {
            dir.push(part);
            if dir.is_absolute() && dir != path {
                super::plain(&dir, true)?;
            }
        }
        if fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir()) {
            super::plain(&path, true)?;
            return Ok(None);
        }
        Ok(Some(path))
    }

    /// Resolve the selected *leaf* too. This handles case and short names on
    /// Windows. A second spelling must not be a way around protected paths.
    pub fn select(owner: &Portable, path: &Path) -> Result<Self> {
        let path = target(owner, path)?;
        let file = open(&path, false, false)?;
        let canonical = dunce::canonicalize(&path)?;
        ensure!(
            target(owner, &canonical)? == canonical,
            "Indirect note path"
        );
        let parent = Vault::open(canonical.parent().context("Missing parent")?)?;
        let this = Self {
            directory_id: parent.explorer_identity()?,
            file_id: presentation_id(&file)?,
            parent,
            path: canonical,
        };
        this.check(owner)?;
        Ok(this)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn file_id(&self) -> &str {
        &self.file_id
    }
    fn relative(&self) -> &Path {
        Path::new(self.path.file_name().unwrap())
    }

    fn check(&self, owner: &Portable) -> Result<()> {
        ensure!(
            target(owner, &self.path)? == self.path
                && self.parent.explorer_identity()? == self.directory_id,
            "File folder changed. Save a copy and reopen the file."
        );
        let file = open(&self.path, false, false)?;
        ensure!(
            presentation_id(&file)? == self.file_id
                && dunce::canonicalize(&self.path)? == self.path,
            "File replaced. Save a copy and reopen the file."
        );
        #[cfg(windows)]
        crate::windows_save::check_pending(&self.path)?;
        Ok(())
    }

    pub fn load(&self, owner: &Portable) -> Result<Document> {
        self.check(owner)?;
        let doc = self.parent.load(self.relative())?;
        self.check(owner)?;
        ensure!(
            doc.location() == Some(&self.file_id),
            "File changed while opening"
        );
        Ok(doc)
    }

    pub fn verify(&self, owner: &Portable, doc: &Document) -> Result<()> {
        self.check(owner)?;
        ensure!(
            doc.path == self.relative() && doc.location() == Some(&self.file_id),
            "This editor no longer owns the selected file"
        );
        self.parent.verify(doc)
    }

    pub fn save(&mut self, owner: &Portable, doc: &mut Document) -> Result<()> {
        #[cfg(windows)]
        let _pins = self.parent.pin_move_parents(self.relative())?;
        self.check(owner)?;
        ensure!(
            doc.path == self.relative() && doc.location() == Some(&self.file_id),
            "This editor no longer owns the selected file"
        );
        let mut staged = None;
        self.parent.save_checked(doc, |_, file| {
            staged = Some(identity(file)?);
            self.check(owner)
        })?;
        if let Some(expected) = staged {
            // The replacement is a *new* file. A subsequent foreign
            // replacement, even byte-identical, cannot acquire this tab.
            let installed = open(&self.path, false, false)?;
            let same = identity(&installed)? == expected;
            #[cfg(windows)]
            let same = if expected.is_exfat() {
                // commit followed the live stage through both renames.
                doc.location() == Some(presentation_id(&installed)?.as_str())
            } else {
                same
            };
            ensure!(
                same,
                "Cannot verify saved file. Keep the draft and inspect disk."
            );
            let next = Self::select(owner, &self.path)?;
            ensure!(
                self.directory_id == next.directory_id
                    && next.file_id == presentation_id(&installed)?,
                "File changed after save"
            );
            next.parent.bind_location(doc);
            next.verify(owner, doc)?;
            *self = next;
        }
        Ok(())
    }

    pub fn copy_destination(owner: &Portable, path: &Path) -> Result<PathBuf> {
        target(owner, path)
    }

    pub fn save_copy(owner: &Portable, path: &Path, text: &str) -> Result<()> {
        let path = target(owner, path)?;
        let parent = Vault::open(path.parent().context("Missing parent")?)?;
        let leaf = Path::new(path.file_name().context("Missing name")?);
        #[cfg(windows)]
        let _pins = parent.pin_move_parents(leaf)?;
        ensure!(
            matches!(fs::symlink_metadata(&path), Err(e) if e.kind()==std::io::ErrorKind::NotFound),
            "Choose a new, unused .md name"
        );
        #[cfg(windows)]
        crate::windows_save::check_pending(&path)?;
        ensure!(target(owner, &path)? == path, "Copy destination changed");
        parent.save_copy(leaf, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_file_bytes_and_identity_across_saves() -> Result<()> {
        let d = tempfile::tempdir()?;
        let p = Portable::acquire(d.path().join("data"))?;
        let path = d.path().join("Résumé 日本.MD");
        let original = "\u{feff}e\u{301}\r\n> עברית\r\n";
        fs::write(&path, original)?;
        let mut f = SingleFile::select(&p, &path)?;
        let mut doc = f.load(&p)?;
        assert_eq!(doc.text, original);
        for ch in ['A', '文'] {
            doc.text.push(ch);
            f.save(&p, &mut doc)?;
            f.verify(&p, &doc)?;
            assert_eq!(fs::read(&path)?, doc.text.as_bytes());
        }
        fs::rename(&path, d.path().join("old.md"))?;
        fs::write(&path, &doc.text)?;
        let saved = fs::read(&path)?;
        doc.text.push('!');
        assert!(f.save(&p, &mut doc).is_err());
        assert_eq!(fs::read(&path)?, saved);
        Ok(())
    }

    #[test]
    fn external_edits_copy_and_protected_destinations() -> Result<()> {
        let d = tempfile::tempdir()?;
        let p = Portable::acquire(d.path().join("data"))?;
        let path = d.path().join("a.md");
        SingleFile::save_copy(&p, &path, "alpha")?;
        let mut file = SingleFile::select(&p, &path)?;
        let mut doc = file.load(&p)?;
        doc.text = "mine".into();
        fs::write(&path, "theirs")?;
        assert!(file.save(&p, &mut doc).is_err());
        assert!(SingleFile::save_copy(&p, &path, &doc.text).is_err());
        assert_eq!(fs::read(&path)?, b"theirs");
        let copy = d.path().join("b.md");
        SingleFile::save_copy(&p, &copy, &doc.text)?;
        assert_eq!(fs::read(copy)?, b"mine");
        for name in ["data", ".obsidian", ".nxmd-trash", ".nxmd-save-transaction"] {
            let dir = d.path().join(name);
            fs::create_dir_all(&dir)?;
            let child = dir.join("x.md");
            assert!(SingleFile::save_copy(&p, &child, "x").is_err());
            fs::write(&child, "old")?;
            assert!(SingleFile::select(&p, &child).is_err());
        }
        fs::hard_link(&path, d.path().join("alias.md"))?;
        assert!(SingleFile::select(&p, &path).is_err());
        assert!(SingleFile::select(&p, Path::new("x.md")).is_err());
        assert!(SingleFile::select(&p, &d.path().join("a.md:stream.md")).is_err());
        Ok(())
    }
}

//! Small, independent portable preferences. Only the installation owner may publish.
use super::{Portable, optional_file, plain};
use anyhow::{Context, Result, ensure};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAX_JSON: usize = 64 * 1024;

fn read_json(path: &Path) -> Result<Vec<u8>> {
    plain(path, false)?;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_JSON as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= MAX_JSON,
        "Theme or settings file exceeds 64 KiB"
    );
    Ok(bytes)
}

fn stage(path: &Path, bytes: &[u8]) -> Result<tempfile::NamedTempFile> {
    ensure!(bytes.len() <= MAX_JSON, "Preferences exceed 64 KiB");
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

impl Portable {
    fn check_root(&self) -> Result<()> {
        plain(&self.root, true)?;
        ensure!(
            dunce::canonicalize(&self.root)? == self.root,
            "Portable directory moved"
        );
        Ok(())
    }

    pub fn settings_bytes(&self) -> Result<Option<Vec<u8>>> {
        self.check_root()?;
        let path = self.root.join("settings.json");
        if !optional_file(&path)? {
            return Ok(None);
        }
        read_json(&path).map(Some)
    }

    pub fn publish_settings(&self, expected: Option<&[u8]>, bytes: &[u8]) -> Result<()> {
        self.check_root()?;
        let path = self.root.join("settings.json");
        let temp = stage(&path, bytes).context("Stage settings")?;
        ensure!(
            self.settings_bytes()?.as_deref() == expected,
            "Settings changed on disk. Reopen NXMD before saving"
        );
        if expected.is_some() {
            temp.persist(&path)
                .map_err(|e| e.error)
                .context("Replace settings.json")?;
        } else {
            temp.persist_noclobber(&path)
                .map_err(|e| e.error)
                .context("Create settings.json")?;
        }
        Ok(())
    }

    // Only explicit file-dialog choices. Never use exports to replace a note,
    // a recovery record, another theme or this installation's settings.
    pub fn theme_directory(&self) -> &Path {
        self.root.parent().unwrap_or(&self.root)
    }

    fn theme_path(&self, path: &Path) -> Result<PathBuf> {
        self.check_root()?;
        ensure!(
            path.is_absolute()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("json")),
            "Choose a .json file"
        );
        let leaf = path.file_name().context("Missing file name")?;
        ensure!(
            !leaf.to_string_lossy().contains(':'),
            "Invalid theme filename"
        );
        let parent = dunce::canonicalize(path.parent().context("Missing directory")?)?;
        ensure!(
            !parent.starts_with(&self.root)
                && !parent
                    .components()
                    .any(|c| c.as_os_str().eq_ignore_ascii_case(".obsidian")),
            "Choose a file outside protected data"
        );
        Ok(parent.join(leaf))
    }

    pub fn import_theme(&self, path: &Path) -> Result<Vec<u8>> {
        read_json(&self.theme_path(path)?)
    }

    pub fn export_theme(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        let path = self.theme_path(path)?;
        stage(&path, bytes)?
            .persist_noclobber(&path)
            .map_err(|e| e.error)
            .context("Choose a new, writable JSON filename")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_snapshot_and_failed_writes_preserve_settings() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().join("data");
        let p = Portable::acquire(data.clone()).unwrap();
        assert!(p.settings_bytes().unwrap().is_none());
        p.publish_settings(None, b"first").unwrap();
        assert!(p.publish_settings(None, b"second").is_err());
        assert!(p.publish_settings(Some(b"stale"), b"second").is_err());
        assert!(
            p.publish_settings(Some(b"first"), &vec![0; MAX_JSON + 1])
                .is_err()
        );
        assert_eq!(p.settings_bytes().unwrap().unwrap(), b"first");
        p.publish_settings(Some(b"first"), b"new").unwrap();
        assert!(
            p.export_theme(&data.join("profile.json"), b"custom")
                .is_err()
        );
        assert!(
            p.export_theme(&d.path().join("note.md"), b"custom")
                .is_err()
        );
        let target = d.path().join("new.json");
        p.export_theme(&target, b"custom").unwrap();
        assert!(p.export_theme(&target, b"override").is_err());
        assert_eq!(p.import_theme(&target).unwrap(), b"custom");
        assert_eq!(std::fs::read(data.join("settings.json")).unwrap(), b"new");
        assert_eq!(std::fs::read_dir(data).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn never_follow_settings_link() {
        let d = tempfile::tempdir().unwrap();
        let p = Portable::acquire(d.path().join("data")).unwrap();
        let other = d.path().join("other.json");
        std::fs::write(&other, b"untouched").unwrap();
        std::os::unix::fs::symlink(&other, p.root.join("settings.json")).unwrap();
        assert!(p.settings_bytes().is_err());
        assert!(p.publish_settings(Some(b"untouched"), b"new").is_err());
        assert_eq!(std::fs::read(other).unwrap(), b"untouched");
    }
}

//! Small, independent portable preferences. Only the installation owner may publish.
use super::{Portable, optional_file, plain, publication::open};
use crate::note_move::identity;
use anyhow::{Context, Result, ensure};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAX_JSON: usize = 64 * 1024;

fn check_name(path: &Path, file: &File, directory: bool) -> Result<()> {
    ensure!(
        identity(&open(path, directory, false)?)? == identity(file)?,
        "File or folder changed during the operation"
    );
    Ok(())
}

fn read_json(path: &Path) -> Result<Vec<u8>> {
    let file = open(path, false, true)?;
    let mut bytes = Vec::new();
    (&file).take(MAX_JSON as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= MAX_JSON,
        "Theme or settings file exceeds 64 KiB"
    );
    check_name(path, &file, false)?;
    Ok(bytes)
}

fn publish(
    path: &Path,
    bytes: &[u8],
    replace: bool,
    check_destination: impl Fn() -> Result<()>,
) -> Result<()> {
    ensure!(bytes.len() <= MAX_JSON, "Preferences exceed 64 KiB");
    let parent = path.parent().context("Missing parent")?;
    let folder = open(parent, true, false)?;
    check_destination()?;
    let mut temp = tempfile::Builder::new()
        .disable_cleanup(true)
        .tempfile_in(parent)?;
    let staging = temp.path().to_owned();
    let pin = temp.as_file().try_clone()?;
    let check_stage = || -> Result<()> {
        check_name(parent, &folder, true)?;
        check_name(&staging, &pin, false)
    };
    let attempt = (|| -> Result<()> {
        check_stage()?;
        temp.write_all(bytes)?;
        temp.as_file().sync_all()?;
        ensure!(read_json(&staging)? == bytes, "Staged JSON changed");
        check_destination()?;
        check_stage()?;
        // A foreign process can still change a name between the last check
        // and rename. Exports always use the no-replace filesystem operation.
        if replace {
            temp.persist(path)
        } else {
            temp.persist_noclobber(path)
        }
        .map_err(|e| e.error)?;
        Ok(())
    })();
    if attempt.is_err() {
        // A substituted folder or temporary name could belong to someone else.
        check_stage().context("Cannot verify temporary file for cleanup")?;
        fs::remove_file(&staging)?;
    }
    attempt
}

// Reject special namespaces before even looking up a user-supplied path.
// A drive letter alone does not exclude a mapped network share.
#[cfg(windows)]
pub(super) fn local_drive(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    let drive = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
    // SAFETY: drive is a NUL-terminated UTF-16 root for the duration of this call.
    // Accept removable, fixed, optical and RAM disks only.
    matches!(unsafe { GetDriveTypeW(drive.as_ptr()) }, 2 | 3 | 5 | 6)
}

fn protected(path: &Path) -> bool {
    path.components().any(|c| {
        c.as_os_str().eq_ignore_ascii_case(".obsidian")
            || c.as_os_str().eq_ignore_ascii_case(".nxmd-trash")
    })
}

impl Portable {
    fn check_root(&self) -> Result<()> {
        plain(&self.root, true)?;
        ensure!(
            dunce::canonicalize(&self.root)? == self.root,
            "Portable directory moved"
        );
        check_name(&self.root.join("instance.lock"), &self._owner, false)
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
        publish(&path, bytes, expected.is_some(), || {
            ensure!(
                self.settings_bytes()?.as_deref() == expected,
                "Settings changed on disk. Reopen NXMD before saving"
            );
            Ok(())
        })
    }

    // The Settings field takes exactly one absolute local filename. No shell
    // expansion, directory creation, link traversal or implicit extension.
    fn theme_path(&self, path: &Path) -> Result<PathBuf> {
        self.local_target(path, "json")
    }

    pub(super) fn local_target(&self, path: &Path, extension: &str) -> Result<PathBuf> {
        ensure!(
            path.is_absolute()
                && path.to_str().is_some_and(|s| {
                    !s.starts_with("//")
                        && !s.ends_with(std::path::is_separator)
                        && !s.ends_with('.')
                })
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(extension)),
            "Enter a full local path ending in .{extension}"
        );
        #[cfg(windows)]
        ensure!(local_drive(path), "Choose a file on a local drive");
        let root = path.ancestors().last().context("Missing drive")?;
        let relative = path.strip_prefix(root)?;
        ensure!(
            !protected(relative),
            "Choose a file outside protected configuration and trash directories."
        );
        // Use the same Windows name, device, stream and traversal rules as notes.
        ensure!(
            crate::vault::validate_relative(relative).is_ok(),
            "Remove special names, invalid characters and .. from the path"
        );
        self.check_root()?;
        let mut dir = root.to_path_buf();
        plain(&dir, true)?;
        for component in relative.parent().context("Missing directory")? {
            dir.push(component);
            plain(&dir, true).context("Choose an existing folder without links")?;
        }
        // Check the resolved spelling too, including Windows short names. Use
        // the same canonical namespace for both sides even for long paths.
        let parent = fs::canonicalize(&dir)?;
        ensure!(
            !parent.starts_with(fs::canonicalize(&self.root)?) && !protected(&parent),
            "Choose a file outside protected data"
        );
        Ok(parent.join(path.file_name().context("Missing file name")?))
    }

    pub fn import_theme(&self, path: &Path) -> Result<Vec<u8>> {
        let target = self.theme_path(path)?;
        let parent = target.parent().context("Missing parent")?;
        let folder = open(parent, true, false)?;
        let bytes = read_json(&target)?;
        ensure!(self.theme_path(path)? == target, "Theme path changed");
        check_name(parent, &folder, true)?;
        Ok(bytes)
    }

    pub fn export_theme(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        let target = self.theme_path(path)?;
        publish(&target, bytes, false, || {
            ensure!(self.theme_path(path)? == target, "Theme path changed");
            ensure!(!optional_file(&target)?, "Choose a new JSON filename");
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hard_links_cannot_publish_or_import_protected_settings() -> Result<()> {
        let d = tempfile::tempdir()?;
        let owner = Portable::acquire(d.path().join("data"))?;
        owner.publish_settings(None, b"preserve")?;
        let settings = owner.root.join("settings.json");
        let alias = d.path().join("alias.json");
        fs::hard_link(&settings, &alias)?;
        assert!(owner.import_theme(&alias).is_err());
        assert!(owner.export_theme(&alias, b"replace").is_err());
        assert!(owner.settings_bytes().is_err());
        assert!(
            owner
                .publish_settings(Some(b"preserve"), b"replace")
                .is_err()
        );
        assert_eq!(fs::read(&settings)?, b"preserve");
        assert_eq!(fs::read(&alias)?, b"preserve");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn a_replaced_parent_cannot_publish_or_unlink_a_foreign_stage() -> Result<()> {
        let d = tempfile::tempdir()?;
        let parent = d.path().join("original");
        fs::create_dir(&parent)?;
        let path = parent.join("theme.json");
        let attempt = publish(&path, b"theme", false, || {
            if let Some(stage) = fs::read_dir(&parent)?.next().transpose()? {
                fs::rename(&parent, d.path().join("moved"))?;
                fs::create_dir(&parent)?;
                fs::write(parent.join(stage.file_name()), b"foreign")?;
            }
            Ok(())
        });
        assert!(attempt.is_err());
        assert!(!path.exists());
        let foreign = fs::read_dir(&parent)?.next().unwrap()?;
        assert_eq!(fs::read(foreign.path())?, b"foreign");
        Ok(())
    }

    #[test]
    fn theme_paths_require_a_plain_local_file_and_leave_protected_data_untouched() -> Result<()> {
        let d = tempfile::tempdir()?;
        let owner = Portable::acquire(d.path().join("data"))?;
        owner.prepare()?;
        owner.publish_settings(None, b"preserve settings")?;
        let recovery = owner.recovery_root().join("draft.json");
        fs::write(&recovery, b"preserve draft")?;
        for folder in [".Obsidian", ".NXMD-trash"] {
            fs::create_dir(d.path().join(folder))?;
        }
        for name in [
            "data/settings.json",
            "data/profile/recovery-v1/draft.json",
            "data/profile/export.json",
            ".Obsidian/x.json",
            ".NXMD-trash/x.json",
            "data/../x.json",
            "a:stream.json",
            "NUL.json",
            "COM1.theme.json",
            "missing/new.json",
            "x.json/",
            "x.json/.",
            "x.md",
        ] {
            let path = d.path().join(name);
            assert!(owner.import_theme(&path).is_err(), "{name}");
            assert!(owner.export_theme(&path, b"unwanted").is_err(), "{name}");
        }
        for name in [
            "relative.json",
            "//server/share/theme.json",
            r"\\server\share\theme.json",
            r"\\?\C:\theme.json",
            r"\\.\C:\theme.json",
            r"C:theme.json",
        ] {
            assert!(owner.theme_path(Path::new(name)).is_err(), "{name}");
        }
        assert_eq!(owner.settings_bytes()?.unwrap(), b"preserve settings");
        assert_eq!(fs::read(recovery)?, b"preserve draft");
        assert!(!d.path().join("missing").exists());
        let theme = d.path().join("Night 夜.JSON");
        assert!(owner.export_theme(&theme, &vec![0; MAX_JSON + 1]).is_err());
        assert!(!theme.exists());
        owner.export_theme(&theme, b"new theme")?;
        assert_eq!(owner.import_theme(&theme)?, b"new theme");
        fs::write(&theme, vec![0; MAX_JSON + 1])?;
        assert!(owner.import_theme(&theme).is_err());
        Ok(())
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn theme_transfer_rejects_directory_aliases_even_to_an_unprotected_location() -> Result<()> {
        let d = tempfile::tempdir()?;
        let owner = Portable::acquire(d.path().join("data"))?;
        let target = d.path().join("themes");
        fs::create_dir(&target)?;
        fs::write(target.join("old.json"), b"original")?;
        let link = d.path().join("alias");
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&link)
                .arg(&target)
                .status()?
                .success()
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link)?;
        assert!(owner.import_theme(&link.join("old.json")).is_err());
        assert!(
            owner
                .export_theme(&link.join("new.json"), b"unexpected")
                .is_err()
        );
        assert!(!target.join("new.json").exists());
        #[cfg(windows)]
        fs::remove_dir(link)?;
        #[cfg(unix)]
        {
            let alias = d.path().join("leaf.json");
            std::os::unix::fs::symlink(target.join("old.json"), &alias)?;
            assert!(owner.import_theme(&alias).is_err());
            assert!(owner.export_theme(&alias, b"unexpected").is_err());
            assert_eq!(fs::read(target.join("old.json"))?, b"original");
        }
        Ok(())
    }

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

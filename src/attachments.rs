use crate::{
    images, portable,
    vault::{Vault, validate_relative},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
pub type ImageIndex = BTreeMap<String, Vec<PathBuf>>;

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentLocation {
    #[default]
    Note,
    Vault,
    VaultFolder,
    NoteFolder,
}

#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachmentSettings {
    #[serde(deserialize_with = "location_string")]
    pub location: AttachmentLocation,
    pub folder: String,
}

// Externally tagged enums can also accept {"note": null}. The setting is a string.
fn location_string<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<AttachmentLocation, D::Error> {
    use serde::de::IntoDeserializer;
    AttachmentLocation::deserialize(String::deserialize(input)?.into_deserializer())
}

impl AttachmentSettings {
    pub fn uses_folder(&self) -> bool {
        matches!(
            self.location,
            AttachmentLocation::VaultFolder | AttachmentLocation::NoteFolder
        )
    }

    /// Settings are portable across vaults. Validate the literal spelling here,
    /// and check the actual filesystem only when importing a new image.
    pub fn validate(&self) -> Result<()> {
        if self.folder.is_empty() {
            ensure!(!self.uses_folder(), "Enter an attachment folder");
            return Ok(());
        }
        // Bound directory creation and retained handles even for a hand-edited
        // preference. This limit does not apply to the existing note hierarchy.
        ensure!(
            self.folder.split('/').count() <= 32,
            "Use at most 32 attachment folder levels"
        );
        // Path::components would silently normalize repeated separators and ".".
        ensure!(
            !self.folder.contains('\\')
                && self
                    .folder
                    .split('/')
                    .all(|part| !part.trim().is_empty() && !part.starts_with('.')),
            "Use visible folder names separated by /, for example Images/Pasted"
        );
        ensure!(
            self.folder
                .split('/')
                .all(|part| part.encode_utf16().count() <= 255),
            "Each attachment folder name must fit in 255 UTF-16 units"
        );
        validate_relative(Path::new(&self.folder))
    }
}

/// Keep the default entry point and the exact note-adjacent Markdown spelling.
pub fn import(vault: &Vault, note: &Path, bytes: &[u8]) -> Result<String> {
    import_with_settings(vault, note, bytes, &AttachmentSettings::default())
}

/// Validate before writing. Publish with no-clobber atomic persistence; a failed
/// write drops its temporary file and never inserts a reference into the note.
pub fn import_with_settings(
    vault: &Vault,
    note: &Path,
    bytes: &[u8],
    settings: &AttachmentSettings,
) -> Result<String> {
    import_for_vault(vault, note, bytes, settings, None)
}

/// Recheck the authorizing workspace identity after decoding and pinning the
/// root, before creating any directories or temporary attachment files.
pub fn import_for_vault(
    vault: &Vault,
    note: &Path,
    bytes: &[u8],
    settings: &AttachmentSettings,
    identity: Option<&str>,
) -> Result<String> {
    settings.validate()?;
    validate_relative(note)?;
    ensure!(
        note.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            && !note
                .iter()
                .any(|name| name.to_string_lossy().starts_with('.')),
        "Expected a visible Markdown note"
    );
    images::decode(bytes)?;
    let ext = match image::guess_format(bytes)? {
        image::ImageFormat::Png => "png",
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::Gif => "gif",
        image::ImageFormat::WebP => "webp",
        _ => bail!("Unsupported image format"),
    };
    let mut pins = DirectoryPins::default();
    let (dir, expected) = pins.destination(vault, note, settings, identity)?;
    let parent = note.parent().context("Missing note directory")?;
    let prefix = markdown_prefix(parent, expected.strip_prefix(&vault.root)?)?;
    let mut temp = tempfile::NamedTempFile::new_in(&dir)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    let staged = crate::note_move::identity(temp.as_file())?;
    ensure!(
        dunce::canonicalize(&dir)? == expected,
        "Attachment folder moved"
    );
    for n in 1..100000 {
        let name = format!("image-{n}.{ext}");
        let target = dir.join(&name);
        // A directory or link can also occupy a name. The atomic operation
        // below still resolves collisions that arrive after this check.
        if fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        match temp.persist_noclobber(&target) {
            Ok(published) => {
                let path = expected.join(&name);
                portable::plain(&path, false)?;
                ensure!(
                    dunce::canonicalize(&path)? == path
                        && crate::note_move::installed(
                            staged, &published, crate::note_move::identity(&fs::File::open(&path)?)?
                        )?,
                    "Cannot verify the imported image"
                );
                return Ok(format!("![]({prefix}{name})"));
            }
            Err(e) if e.error.kind() == ErrorKind::AlreadyExists => temp = e.file,
            Err(e) => return Err(e.error.into()),
        }
    }
    bail!("Attachment name space exhausted")
}

// Pin each validated ancestor through publication. Windows must allow creation
// of children while denying directory replacement. Linux keeps using the open
// directory even if its old name is replaced with a link during the import.
#[derive(Default)]
pub(crate) struct DirectoryPins {
    #[cfg(any(windows, target_os = "linux"))]
    handles: Vec<fs::File>,
}

impl DirectoryPins {
    // Return the pinned write path together with its expected canonical spelling.
    fn destination(
        &mut self,
        vault: &Vault,
        note: &Path,
        settings: &AttachmentSettings,
        identity: Option<&str>,
    ) -> Result<(PathBuf, PathBuf)> {
        let parent = note.parent().context("Missing note directory")?;
        let root = self.pin(&vault.root, &vault.root, true)?;
        if let Some(expected) = identity {
            ensure!(vault.explorer_identity()? == expected, "Vault changed during import");
        }
        let mut dir = root.clone();
        let mut expected = vault.root.clone();
        // Never recreate a missing note directory. Even a vault-relative import
        // must not originate from an indirect note or redirected note directory.
        for part in parent {
            expected.push(part);
            dir = self.pin(&dir.join(part), &expected, false)?;
        }
        let source = dir.join(note.file_name().context("Missing note name")?);
        match portable::plain(&source, false) {
            Ok(()) => ensure!(
                dunce::canonicalize(source)? == vault.root.join(note),
                "Indirect note path"
            ),
            // The receiving note may not have been written yet.
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        if matches!(
            settings.location,
            AttachmentLocation::Vault | AttachmentLocation::VaultFolder
        ) {
            dir = root;
            expected = vault.root.clone();
        }
        if settings.uses_folder() {
            for part in settings.folder.split('/') {
                let child = dir.join(part);
                portable::directory(&child).context("Cannot create the attachment folder")?;
                expected.push(part);
                dir = self.pin(&child, &expected, false)?;
            }
        }
        Ok((dir, expected))
    }

    pub(crate) fn pin(&mut self, path: &Path, expected: &Path, _root: bool) -> Result<PathBuf> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
            use windows_sys::Win32::Storage::FileSystem::*;
            let handle = fs::File::options()
                .read(true)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)?;
            let info = handle.metadata()?;
            let attributes = info.file_attributes();
            ensure!(
                info.is_dir()
                    && attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0
                    && (_root || attributes & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) == 0),
                "Choose a visible directory without links or junctions"
            );
            self.handles.push(handle);
        }
        #[cfg(target_os = "linux")]
        let path = {
            use rustix::fs::{Mode, OFlags, open};
            use std::os::fd::AsRawFd;
            let handle = open(
                path,
                OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .context("Choose a directory without symbolic links")?;
            let pinned = PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd()));
            self.handles.push(handle.into());
            pinned
        };
        #[cfg(not(any(windows, target_os = "linux")))]
        portable::plain(path, true)?;
        ensure!(
            dunce::canonicalize(&path)? == expected,
            "Use the folder's exact name without aliases"
        );
        Ok(path.to_owned())
    }
}

/// Both paths are relative to the same vault root. Escape each component once
/// so spaces, Markdown syntax, URL fragments and literal '%' round-trip.
fn markdown_prefix(parent: &Path, destination: &Path) -> Result<String> {
    use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
    const ESCAPE: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    let shared = parent
        .iter()
        .zip(destination)
        .take_while(|(a, b)| a == b)
        .count();
    let mut prefix = "../".repeat(parent.iter().count() - shared);
    for name in destination.iter().skip(shared) {
        let name = name.to_str().context("Attachment folder must be Unicode")?;
        prefix.extend(utf8_percent_encode(name, ESCAPE));
        prefix.push('/');
    }
    Ok(prefix)
}

pub(crate) fn normalize(base: &Path, src: &str) -> Result<PathBuf> {
    let mut out = base.to_path_buf();
    for part in src.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if !out.pop() {
                    bail!("Image path escapes vault");
                }
            }
            p => {
                if p.starts_with('.')
                    || p.ends_with(['.', ' '])
                    || p.contains([':', '\\', '\0', '|'])
                {
                    bail!("Unsafe image path component");
                }
                out.push(p);
            }
        }
    }
    Ok(out)
}
pub fn resolve(v: &Vault, note: &Path, src: &str) -> Result<PathBuf> {
    resolve_indexed(v, note, src, &ImageIndex::new())
}
pub fn resolve_indexed(v: &Vault, note: &Path, src: &str, index: &ImageIndex) -> Result<PathBuf> {
    v.resolve(note)?;
    let src = percent_encoding::percent_decode_str(src).decode_utf8()?;
    if src.is_empty() || src.contains([':', '\\', '\0', '|']) || src.starts_with('/') {
        bail!("Only vault-local image paths are supported (embed sizing is not supported)");
    }
    if !images::supported(Path::new(src.as_ref())) {
        bail!("Unsupported image extension");
    }
    // An escaping relative path is an error, never retried as a different image.
    let relative = normalize(note.parent().unwrap_or(Path::new("")), &src)?;
    for p in [Some(relative), normalize(Path::new(""), &src).ok()]
        .into_iter()
        .flatten()
    {
        let p = v.resolve(&p)?;
        if p.is_file() {
            return dunce::canonicalize(p).context("Cannot resolve image");
        }
    }
    if !src.contains('/') {
        if let Some(matches) = index.get(&src.to_lowercase()) {
            if matches.len() != 1 {
                bail!(
                    "Ambiguous image filename: {} ({} matches)",
                    src,
                    matches.len()
                );
            }
            let p = v.resolve(&matches[0])?;
            if p.is_file() {
                return Ok(dunce::canonicalize(p)?);
            }
        }
    }
    bail!("Image not found inside vault: {src}")
}
#[cfg(test)]
mod tests {
    use super::*;
    use AttachmentLocation::{Note, NoteFolder, Vault as VaultRoot, VaultFolder};

    const PNG: &[u8] = include_bytes!("../tests/fixtures/sample.png");

    fn settings(location: AttachmentLocation, folder: &str) -> AttachmentSettings {
        AttachmentSettings {
            location,
            folder: folder.into(),
        }
    }

    #[test]
    fn queued_import_refuses_a_replaced_vault_before_creating_directories() -> Result<()> {
        let d = tempfile::tempdir()?;
        let path = d.path().join("vault");
        fs::create_dir(&path)?;
        let vault = Vault::open(&path)?;
        let original = vault.explorer_identity()?;
        fs::rename(&path, d.path().join("original"))?;
        fs::create_dir(&path)?;
        let note = Path::new("Inbox.md");
        fs::write(path.join(note), b"keep")?;
        let target = settings(VaultFolder, "Pending");
        assert!(import_for_vault(&vault, note, PNG, &target, Some(&original)).is_err());
        assert!(!path.join("Pending").exists());
        assert_eq!(fs::read(path.join(note))?, b"keep");
        let current = vault.explorer_identity()?;
        import_for_vault(&vault, note, PNG, &target, Some(&current))?;
        assert_eq!(fs::read(path.join("Pending/image-1.png"))?, PNG);
        Ok(())
    }

    #[test]
    fn all_destinations_round_trip_without_rewriting_existing_files() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let note = Path::new("Work/日本語/n.md");
        let original = "\u{feff}# Source\r\n![[old.png]]\r\n![](../old.png)\r\n";
        fs::create_dir_all(v.root.join(note.parent().unwrap()))?;
        fs::write(v.root.join(note), original)?;
        fs::write(v.root.join("Work/old.png"), b"keep")?;
        assert_eq!(AttachmentSettings::default(), settings(Note, ""));

        for (setting, directory, prefix) in [
            (settings(Note, "Unused"), "Work/日本語", ""),
            (settings(VaultRoot, "Unused"), "", "../../"),
            (
                settings(VaultFolder, "Work/空 白/100% (#1)"),
                "Work/空 白/100% (#1)",
                "../%E7%A9%BA%20%E7%99%BD/100%25%20%28%231%29/",
            ),
            (
                settings(NoteFolder, "Resources/a%2Fb/[test]"),
                "Work/日本語/Resources/a%2Fb/[test]",
                "Resources/a%252Fb/%5Btest%5D/",
            ),
        ] {
            let json = serde_json::to_string(&setting)?;
            assert_eq!(serde_json::from_str::<AttachmentSettings>(&json)?, setting);
            for n in 1..=2 {
                let result = import_with_settings(&v, note, PNG, &setting)?;
                let src = format!("{prefix}image-{n}.png");
                assert_eq!(result, format!("![]({src})"));
                let file = v.root.join(directory).join(format!("image-{n}.png"));
                assert_eq!(resolve(&v, note, &src)?, file);
                assert_eq!(fs::read(file)?, PNG);
            }
        }
        assert!(!v.root.join("Unused").exists());
        assert!(!v.root.join("Work/日本語/Unused").exists());
        assert_eq!(fs::read(v.root.join(note))?, original.as_bytes());
        assert_eq!(fs::read(v.root.join("Work/old.png"))?, b"keep");
        assert_eq!(
            import_with_settings(&v, Path::new("root.md"), PNG, &settings(VaultRoot, ""))?,
            "![](image-3.png)"
        );
        Ok(())
    }

    #[test]
    fn reject_invalid_preferences_before_creating_any_directory() -> Result<()> {
        for input in [
            r#"{"location":"note","folder":"","unknown":1}"#,
            r#"{"location":"note","folder":"","folder":"a"}"#,
            r#"{"location":"absolute","folder":"a"}"#,
            r#"{"location":{"vault":null},"folder":""}"#,
            r#"{"location":"note"}"#,
        ] {
            assert!(serde_json::from_str::<AttachmentSettings>(input).is_err());
        }
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let note = Path::new("n.md");
        settings(NoteFolder, &["a"; 32].join("/")).validate()?;
        for folder in [
            "",
            ".",
            "..",
            "/absolute",
            "C:/file",
            "C:file",
            r"\\host\share",
            r"a\b",
            "a/.",
            "a/../b",
            "a//b",
            "a/b/",
            "a/.OBSIDIAN",
            "a/.nxmd-trash",
            "a/.hidden",
            "a/folder.",
            "a/b ",
            "a/nul.txt",
            "a/COM¹",
            "a/CONOUT$",
            "a/a:stream",
            "a/b?",
            "a/b*",
            "a/b|c",
            "a/\0",
            "a/\n",
            &"a".repeat(256),
            &["a"; 33].join("/"),
        ] {
            for location in [VaultFolder, NoteFolder] {
                let settings = settings(location, folder);
                assert!(settings.validate().is_err(), "{folder:?}");
                assert!(import_with_settings(&v, note, PNG, &settings).is_err());
            }
        }
        assert!(settings(Note, "../unused").validate().is_err());
        let valid = settings(NoteFolder, "New/Images");
        assert!(import_with_settings(&v, note, b"broken", &valid).is_err());
        for path in ["../n.md", ".nxmd-trash/n.md", "missing/n.md", "image.png"] {
            assert!(import_with_settings(&v, Path::new(path), PNG, &valid).is_err());
        }
        assert_eq!(fs::read_dir(&v.root)?.count(), 0);
        fs::write(v.root.join("New"), b"not a directory")?;
        assert!(import_with_settings(&v, note, PNG, &valid).is_err());
        assert_eq!(fs::read(v.root.join("New"))?, b"not a directory");
        Ok(())
    }

    #[test]
    fn simultaneous_imports_do_not_overwrite_neighbors_or_each_other() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let note = Path::new("n.md");
        let dest = settings(VaultFolder, "Media/Shared");
        fs::create_dir_all(v.root.join(&dest.folder))?;
        let occupied = v.root.join("Media/Shared/image-1.png");
        fs::write(&occupied, b"keep")?;
        fs::create_dir(v.root.join("Media/Shared/image-2.png"))?;
        let mut results = std::thread::scope(|s| -> Result<_> {
            let work = || import_with_settings(&v, note, PNG, &dest);
            let one = s.spawn(work);
            let two = s.spawn(work);
            Ok([one.join().unwrap()?, two.join().unwrap()?])
        })?;
        results.sort();
        assert_eq!(
            results,
            [
                "![](Media/Shared/image-3.png)",
                "![](Media/Shared/image-4.png)"
            ]
        );
        assert_eq!(fs::read(occupied)?, b"keep");
        assert_eq!(fs::read_dir(v.root.join(&dest.folder))?.count(), 4);
        Ok(())
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn reject_directory_links_and_junctions_even_inside_the_vault() -> Result<()> {
        let d = tempfile::tempdir()?;
        let outside = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let note = Path::new("A/n.md");
        fs::create_dir(v.root.join("A"))?;
        for target in [
            outside.path().to_owned(),
            v.root.join("Local"),
            v.root.join(".obsidian"),
        ] {
            fs::create_dir_all(&target)?;
            let link = v.root.join("A").join("alias");
            #[cfg(unix)]
            std::os::unix::fs::symlink(&target, &link)?;
            #[cfg(windows)]
            assert!(
                std::process::Command::new("cmd")
                    .args(["/C", "mklink", "/J"])
                    .arg(&link)
                    .arg(&target)
                    .status()?
                    .success()
            );

            for destination in [
                settings(NoteFolder, "alias"),
                settings(NoteFolder, "alias/new"),
                settings(VaultFolder, "A/alias/new"),
            ] {
                assert!(import_with_settings(&v, note, PNG, &destination).is_err());
            }
            assert!(
                import_with_settings(&v, Path::new("A/alias/n.md"), PNG, &settings(VaultRoot, ""))
                    .is_err()
            );
            assert!(!v.root.join("image-1.png").exists());
            assert_eq!(fs::read_dir(&target)?.count(), 0);
            #[cfg(unix)]
            fs::remove_file(link)?;
            #[cfg(windows)]
            fs::remove_dir(link)?;
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn replacing_an_open_parent_cannot_redirect_a_staged_import() -> Result<()> {
        let d = tempfile::tempdir()?;
        let outside = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let src = v.root.join("parent");
        let moved = v.root.join("moved");
        fs::create_dir(&src)?;
        let mut pins = DirectoryPins::default();
        let dir = pins.pin(&src, &src, false)?;
        let mut stage = tempfile::NamedTempFile::new_in(&dir)?;
        stage.write_all(PNG)?;
        fs::rename(&src, &moved)?;
        std::os::unix::fs::symlink(outside.path(), &src)?;
        assert_ne!(dunce::canonicalize(&dir)?, src);
        drop(stage);
        assert_eq!(fs::read_dir(moved)?.count(), 0);
        assert_eq!(fs::read_dir(outside.path())?.count(), 0);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn windows_hidden_directories_and_short_names_cannot_redirect_imports() -> Result<()> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let note = Path::new("n.md");
        let hidden = v.root.join("Hidden");
        fs::create_dir(&hidden)?;
        assert!(
            std::process::Command::new("attrib")
                .arg("+H")
                .arg(&hidden)
                .status()?
                .success()
        );
        assert!(import_with_settings(&v, note, PNG, &settings(VaultFolder, "Hidden/new")).is_err());
        assert_eq!(fs::read_dir(hidden)?.count(), 0);

        let protected = v.root.join(".obsidian");
        fs::create_dir(&protected)?;
        let wide: Vec<_> = protected.as_os_str().encode_wide().chain([0]).collect();
        let mut short = vec![0u16; 32768];
        // SAFETY: NUL-terminated input and a separate, writable WCHAR buffer.
        let n = unsafe { GetShortPathNameW(wide.as_ptr(), short.as_mut_ptr(), short.len() as u32) }
            as usize;
        assert!(n > 0 && n < short.len());
        let short = String::from_utf16(&short[..n])?;
        let alias = Path::new(&short).file_name().unwrap().to_str().unwrap();
        // Modern volumes can disable short name generation entirely.
        if alias != ".obsidian" {
            let dest = settings(VaultFolder, &format!("{alias}/new"));
            assert!(import_with_settings(&v, note, PNG, &dest).is_err());
        }
        assert_eq!(fs::read_dir(protected)?.count(), 0);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn windows_directory_pin_allows_creation_and_denies_replacement() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        let src = v.root.join("parent");
        let moved = v.root.join("moved");
        fs::create_dir(&src)?;
        let mut pins = DirectoryPins::default();
        let dir = pins.pin(&src, &src, false)?;
        fs::create_dir(dir.join("child"))?;
        assert!(fs::rename(&src, &moved).is_err());
        drop(pins);
        fs::rename(src, moved)?;
        Ok(())
    }

    #[test]
    fn resolves_nested_and_rejects_escape() -> Result<()> {
        let d = tempfile::tempdir()?;
        let v = Vault::open(d.path())?;
        std::fs::create_dir(d.path().join("nested"))?;
        std::fs::write(d.path().join("a b.png"), b"test")?;
        std::fs::write(d.path().join("nested/a b.png"), b"wrong image")?;
        let resolved = resolve(&v, Path::new("nested/n.md"), "../a%20b.png")?;
        assert_eq!(
            dunce::canonicalize(&resolved)?,
            dunce::canonicalize(d.path().join("a b.png"))?
        );
        assert_eq!(std::fs::read(resolved)?, b"test");
        assert!(resolve(&v, Path::new("n.md"), "https://example.com/a.png").is_err());
        Ok(())
    }
}

use nxmd::{attachments, vault::Vault};
use std::{fs, path::Path};
#[test]
fn safe_move_and_recoverable_delete() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    fs::write(dir.path().join("one.md"), "# One")?;
    fs::write(dir.path().join("two.md"), "# Two")?;
    assert!(
        v.move_note(Path::new("one.md"), Path::new("two.md"))
            .is_err()
    );
    assert_eq!(fs::read_to_string(dir.path().join("two.md"))?, "# Two");
    v.move_note(Path::new("one.md"), Path::new("renamed.md"))?;
    assert!(!dir.path().join("one.md").exists());
    let recovery = v.trash(Path::new("renamed.md"))?;
    assert_eq!(fs::read_to_string(recovery)?, "# One");
    Ok(())
}
#[test]
fn image_import_does_not_overwrite() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    let mut data = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(1, 1).write_to(&mut data, image::ImageFormat::Png)?;
    fs::create_dir(dir.path().join("nested"))?;
    let a = attachments::import(&v, Path::new("nested/n.md"), data.get_ref())?;
    let b = attachments::import(&v, Path::new("nested/n.md"), data.get_ref())?;
    assert_ne!(a, b);
    assert_eq!(a, "![](image-1.png)");
    assert_eq!(fs::read_dir(dir.path().join("nested"))?.count(), 2);
    Ok(())
}
#[test]
fn windows_aliases_are_rejected() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    for path in [".obsidian./config", "a.md:stream", "../escape.md"] {
        assert!(v.resolve(Path::new(path)).is_err(), "{path}");
    }
    Ok(())
}
#[cfg(unix)]
#[test]
fn symlink_escape_rejected() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    std::os::unix::fs::symlink(outside.path(), dir.path().join("link"))?;
    assert!(v.create(Path::new("link/escape.md"), false).is_err());
    Ok(())
}

#[cfg(windows)]
#[test]
fn native_dialog_paths_match_vault_root() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    // std canonicalize uses the verbatim Windows prefix; dialogs generally don't.
    let verbatim = dir.path().canonicalize()?;
    let v = Vault::open(&verbatim)?;
    let dialog_destination = dunce::canonicalize(dir.path())?.join("new.md");
    let relative = dialog_destination.strip_prefix(&v.root)?;
    v.create(relative, false)?;
    let mut doc = v.load(relative)?;
    doc.text = "# 日本語\r\n".into();
    v.save(&mut doc)?;
    assert_eq!(fs::read_to_string(dialog_destination)?, doc.text);
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_nested_paths_and_dot_normalization() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    v.create(Path::new("folder"), true)?;
    v.create(Path::new(r"folder\note.md"), false)?;
    for path in [r"folder\note.md", "folder/note.md", r".\folder\.\note.md"] {
        assert_eq!(
            dunce::canonicalize(v.resolve(Path::new(path))?)?,
            dunce::canonicalize(dir.path().join("folder/note.md"))?
        );
        assert_eq!(v.load(Path::new(path))?.text, "");
    }
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_traversal_prefixes_and_protected_paths_are_rejected() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    for path in [
        r"..\escape.md",
        r"folder\..\escape.md",
        "folder/../escape.md",
        r"C:\escape.md",
        r"C:escape.md",
        r"\escape.md",
        r"\\server\share\escape.md",
        r"\\?\C:\escape.md",
        r"\\.\NUL",
        r"folder\a.md:stream",
        r".obsidian\config.json",
        r".OBSIDIAN\config.json",
        r"folder\.obsidian\config.json",
        r".\.obsidian\config.json",
        r".obsidian.\config.json",
        r".obsidian \config.json",
    ] {
        assert!(
            v.resolve(Path::new(path)).is_err(),
            "accepted unsafe path: {path}"
        );
    }
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_junctions_cannot_escape_or_access_obsidian() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    fs::create_dir(dir.path().join(".obsidian"))?;
    for (name, target) in [
        ("outside", outside.path().to_path_buf()),
        ("protected", dir.path().join(".obsidian")),
    ] {
        // Directory junctions do not require the symbolic-link privilege.
        let link = dir.path().join(name);
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&target)
            .output()?;
        assert!(
            output.status.success(),
            "junction creation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result = v.create(&Path::new(name).join("escape.md"), false);
        fs::remove_dir(link)?;
        assert!(result.is_err(), "accepted junction: {name}");
        assert!(!target.join("escape.md").exists());
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn symlink_into_obsidian_is_rejected() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    fs::create_dir(dir.path().join(".obsidian"))?;
    std::os::unix::fs::symlink(dir.path().join(".obsidian"), dir.path().join("alias"))?;
    assert!(v.create(Path::new("alias/config.json"), false).is_err());
    assert!(!dir.path().join(".obsidian/config.json").exists());
    Ok(())
}

#[test]
fn explorer_folders_first_and_natural_names() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    for folder in ["48. Millie", "5. St. Nora", "2. Folder"] {
        v.create(Path::new(folder), true)?;
    }
    for file in ["10.md", "2.md", "a.md", "A.md"] {
        // Case-insensitive filesystems cannot contain both a.md and A.md.
        if !dir.path().join(file).exists() {
            v.create(Path::new(file), false)?;
        }
    }
    let entries = v.entries(Path::new(""))?;
    assert_eq!(
        entries[..3]
            .iter()
            .map(|e| e.path.to_string_lossy())
            .collect::<Vec<_>>(),
        vec!["2. Folder", "5. St. Nora", "48. Millie"]
    );
    assert_eq!(entries[3].path, Path::new("2.md"));
    assert_eq!(entries[4].path, Path::new("10.md"));
    Ok(())
}

#[test]
fn sprint2_save_reopen_preserves_source_and_unrelated_bytes() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let vault = Vault::open(dir.path())?;
    for (index, (bom, newline)) in [("", "\n"), ("\u{feff}", "\r\n")].iter().enumerate() {
        let source = format!("{bom}---\ntitle: 'Keep  spaces'\nunknown: [a, b]\n---\n\n07) First  \n9) Original ordinal\n   4. Nested\n\n| **Name** | *Value* |\n| :--- | ---: |\n| escaped \\| pipe | `literal **` |\n\n***both*** and \\*literal\\*\n![[image.png|80]]\n[^unsupported]: untouched\n\nEdit only here.\n").replace('\n', newline);
        let path = format!("preserved-{index}.md");
        fs::write(dir.path().join(&path), source.as_bytes())?;
        let mut doc = vault.load(Path::new(&path))?;
        vault.save(&mut doc)?;
        assert_eq!(fs::read(dir.path().join(&path))?, source.as_bytes());
        let offset = doc.text.find("only").unwrap();
        doc.text.replace_range(offset..offset + 4, "exactly");
        vault.save(&mut doc)?;
        let expected = source.replacen("only", "exactly", 1);
        assert_eq!(fs::read(dir.path().join(&path))?, expected.as_bytes());
        assert_eq!(vault.load(Path::new(&path))?.text, expected);
    }
    Ok(())
}

#[test]
fn unchanged_save_retains_identity_and_rechecks_baseline() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    let p = dir.path().join("note.md");
    fs::write(&p, "source")?;
    let alias = dir.path().join("identity");
    fs::hard_link(&p, &alias)?;
    let mut doc = v.load(Path::new("note.md"))?;
    let timestamp = fs::metadata(&p)?.modified()?;
    v.save(&mut doc)?;
    assert_eq!(fs::metadata(&p)?.modified()?, timestamp);
    fs::write(alias, "external")?;
    assert_eq!(fs::read(&p)?, b"external");
    assert!(v.save(&mut doc).is_err());
    assert_eq!(fs::read(p)?, b"external");
    Ok(())
}

#[test]
fn failed_reads_and_copy_collisions_preserve_original_bytes() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    let name = Path::new("Notes.md");
    let path = dir.path().join(name);
    v.save_copy(name, "base")?;
    let mut doc = v.load(name)?;
    doc.text = "unsaved".into();
    fs::write(&path, [0xff, 0xfe])?;
    assert!(v.load(name).is_err());
    assert!(v.save_copy(name, &doc.text).is_err());
    assert!(v.save(&mut doc).is_err());
    assert_eq!(fs::read(&path)?, [0xff, 0xfe]);
    fs::remove_file(&path)?;
    assert!(v.save(&mut doc).is_err());
    assert!(!path.exists());
    assert_eq!(doc.baseline(), b"base");
    Ok(())
}

#[cfg(windows)]
#[test]
fn locked_replacement_retains_baseline_and_can_be_retried() -> anyhow::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir()?;
    let v = Vault::open(dir.path())?;
    let name = Path::new("locked.md");
    let path = v.root.join(name);
    v.save_copy(name, "base")?;
    let mut doc = v.load(name)?;
    doc.text = "editor".into();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)?;
    assert!(v.save(&mut doc).is_err());
    assert_eq!(doc.baseline(), b"base");
    assert_eq!(fs::read(&path)?, b"base");
    drop(lock);
    v.save(&mut doc)?;
    assert_eq!(fs::read(path)?, b"editor");
    Ok(())
}

#[test]
fn move_uses_the_file_selected_before_the_dialog() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let vault = Vault::open(dir.path())?;
    let src = Path::new("picked.md");
    let dest = Path::new("moved.md");
    fs::write(vault.resolve(src)?, b"original\r\n")?;
    let doc = vault.load(src)?;
    let picked = vault.open_move_source(src)?;
    fs::rename(vault.resolve(src)?, dir.path().join("external-backup.md"))?;
    fs::write(vault.resolve(src)?, b"newest\n")?;
    assert!(vault.move_document(&doc, &picked, dest).is_err());
    assert_eq!(doc.text.as_bytes(), b"original\r\n");
    assert_eq!(fs::read(vault.resolve(src)?)?, b"newest\n");
    assert!(!vault.resolve(dest)?.exists());
    let fresh = vault.load(src)?;
    vault.move_document(&fresh, &vault.open_move_source(src)?, dest)?;
    assert!(!vault.resolve(src)?.exists());
    assert_eq!(fs::read(vault.resolve(dest)?)?, b"newest\n");
    assert_eq!(
        fs::read(dir.path().join("external-backup.md"))?,
        b"original\r\n"
    );
    Ok(())
}

#[test]
fn checked_inline_creation_repeated_move_and_save() -> anyhow::Result<()> {
    use nxmd::folder;
    let dir = tempfile::tempdir()?;
    let vault = Vault::open(dir.path())?;
    let key = vault.explorer_identity()?;
    let folder = Path::new("53. Studio Notes");
    folder::create(&vault, &key, folder, true)?;
    assert!(folder::create(&vault, &key, folder, true).is_err());
    let note = folder.join("A.md");
    folder::create(&vault, &key, &note, false)?;
    let mut doc = vault.load(&note)?;
    for dest in [folder.join("A longer note title 東京.md"), "Moved.md".into()] {
        let handle = vault.checked_move_source(&doc)?;
        vault.move_document(&doc, &handle, &dest)?;
        assert!(!dir.path().join(&doc.path).exists());
        doc.follow_move(&dir.path().join(&dest))?;
        doc.path = dest;
        drop(handle);
        assert_eq!(doc.location(), Some(vault.checked_location(&doc, true)?.as_str()));
        doc.text.push_str("é 東京\r\n");
        vault.save(&mut doc)?;
        if doc.location().is_none() {
            vault.bind_location(&mut doc);
        }
        assert!(folder::create(&vault, &key, &doc.path, false).is_err());
        assert_eq!(fs::read(dir.path().join(&doc.path))?, doc.text.as_bytes());
        assert_eq!(vault.explorer_identity()?, key);
    }
    Ok(())
}

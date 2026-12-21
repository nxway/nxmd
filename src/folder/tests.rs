use super::*;

struct Fixture {
    _temp: tempfile::TempDir,
    v: Vault,
    recovery: PathBuf,
}
impl Fixture {
    fn new() -> Result<Self> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("vault");
        let recovery = t.path().join("recovery");
        fs::create_dir(&recovery)?;
        fs::create_dir_all(root.join("00Draft/Field"))?;
        fs::create_dir(root.join("Target"))?;
        fs::write(root.join("00Draft/Field/ridge.png"), [0, 0xff, 7])?;
        fs::write(
            root.join("00Draft/Field/Legend.md"),
            "![Ridge](ridge.png)\r\n![[ridge.png]]\r\n",
        )?;
        fs::write(root.join("00Draft/Task.md"), "[Go](Field/Legend.md)")?;
        fs::write(root.join("Inbox.md"), "[Other](Weather.md)")?;
        fs::write(root.join("Weather.md"), "Clear")?;
        Ok(Self {
            v: Vault::open(root)?,
            _temp: t,
            recovery,
        })
    }

    fn select(&self, name: &str) -> Result<Folder> {
        Folder::select(&self.v, &self.v.explorer_identity()?, Path::new(name))
    }
    fn change(&self, name: Option<&str>) -> Result<PathBuf> {
        self.select("00Draft")?
            .relocate(name.map(Path::new), &self.recovery)
    }
}

#[test]
fn nested_rename_move_and_trash_preserve_identity_bytes_and_unrelated_links() -> Result<()> {
    let f = Fixture::new()?;
    let root = &f.v.root;
    let original = identity(&open_dir(&root.join("00Draft"), false)?)?;
    let renamed = f.change(Some("01書稿"))?;
    assert_eq!(renamed, Path::new("01書稿"));
    assert!(!root.join("00Draft").exists());
    let moved = f
        .select("01書稿")?
        .relocate(Some(Path::new("Target/Fieldwork")), &f.recovery)?;
    assert_eq!(identity(&open_dir(&root.join(moved), false)?)?, original);
    let trashed = f.select("Target")?.relocate(None, &f.recovery)?;
    assert!(trashed.starts_with(".nxmd-trash"));
    assert!(!root.join("Target").exists());
    assert_eq!(
        fs::read(root.join(&trashed).join("Fieldwork/Field/ridge.png"))?,
        [0, 255, 7]
    );
    assert_eq!(
        fs::read(root.join(&trashed).join("Fieldwork/Field/Legend.md"))?,
        b"![Ridge](ridge.png)\r\n![[ridge.png]]\r\n"
    );
    assert_eq!(fs::read(root.join("Inbox.md"))?, b"[Other](Weather.md)");
    Ok(())
}

#[test]
fn rejects_aliases_missing_hidden_protected_and_existing_destinations() -> Result<()> {
    let f = Fixture::new()?;
    for bad in [
        "",
        ".",
        "..",
        ".obsidian",
        ".nxmd-trash",
        "/root",
        "Target/../Escape",
        "CON",
        "NUL.md",
        "AB.",
        "A:B",
        "A\\B",
        "00draft/Field",
        "00Draft/Field/Sub",
        "Target",
        "Weather.md",
        "missing/parent",
        "Target//Move",
    ] {
        #[cfg(windows)]
        if bad == "A\\B" {
            continue;
        }
        assert!(f.change(Some(bad)).is_err(), "{bad}");
    }
    assert!(f.select("").is_err());
    assert_eq!(fs::read(f.v.root.join("Weather.md"))?, b"Clear");
    for name in [".obsidian", ".nxmd-save-active", ".cache"] {
        let dir = f.v.root.join("00Draft/Field").join(name);
        fs::create_dir(&dir)?;
        assert!(f.change(None).is_err());
        assert!(!f.v.root.join(".nxmd-trash").exists());
        fs::remove_dir(dir)?;
    }
    assert!(f.v.root.join("00Draft").exists());
    Ok(())
}

#[test]
fn refuses_external_markdown_and_image_rebinding() -> Result<()> {
    let f = Fixture::new()?;
    for text in [
        "[task](00Draft/Task.md#top)",
        "[[00Draft/Task|home]]",
        "![a](%30%30Draft/Field/ridge.png)",
        "![[00Draft/Field/ridge.png]]",
        "[Go](<00Draft/Task.md>)",
    ] {
        fs::write(f.v.root.join("Inbox.md"), text)?;
        assert!(f.change(Some("new")).is_err(), "{text}");
        assert!(f.change(None).is_err(), "{text}");
    }
    fs::write(f.v.root.join("Inbox.md"), "unrelated")?;
    fs::write(f.v.root.join("00Draft/Task.md"), "[outside](../Weather.md)")?;
    assert!(f.change(Some("Target/Doc")).is_err());
    fs::write(
        f.v.root.join("00Draft/Task.md"),
        "![fallback](../ridge.png)",
    )?;
    fs::write(f.v.root.join("ridge.png"), [1])?;
    fs::write(f.v.root.join("Target/ridge.png"), [2])?;
    assert!(f.change(Some("Target/Doc")).is_err());
    assert!(f.v.root.join("00Draft").exists());
    Ok(())
}

#[test]
fn pending_incomplete_or_leased_recovery_is_protected_even_after_dismissal() -> Result<()> {
    let f = Fixture::new()?;
    let slot = f.recovery.join("doc-stale");
    fs::create_dir(&slot)?;
    let lease = File::create_new(slot.join("lease"))?;
    lease.lock()?;
    assert!(f.change(None).is_err());
    drop(lease);
    for name in ["draft.json", "partial"] {
        fs::write(slot.join(name), b"retain")?;
        assert!(f.change(None).is_err());
        assert_eq!(fs::read(slot.join(name))?, b"retain");
        fs::remove_file(slot.join(name))?;
    }
    f.change(Some("Done"))?;
    assert!(slot.join("lease").is_file());
    Ok(())
}

#[test]
fn replacing_or_editing_while_choosing_or_verifying_is_detected() -> Result<()> {
    let f = Fixture::new()?;
    let root = &f.v.root;
    let original = f.select("00Draft")?;
    fs::rename(root.join("00Draft"), root.join("original"))?;
    fs::create_dir(root.join("00Draft"))?;
    assert!(original.relocate(None, &f.recovery).is_err());
    let dst = Some(Path::new("Fresh"));
    let source = root.join("original/Task.md");
    let conflict = f.select("original")?.transact(
        dst,
        &f.recovery,
        || {
            fs::write(&source, "external")?;
            Ok(())
        },
        || Ok(()),
    );
    assert!(conflict.is_err());
    assert_eq!(fs::read(&source)?, b"external");
    let collision = f.select("original")?.transact(
        dst,
        &f.recovery,
        || {
            fs::create_dir(root.join("Fresh"))?;
            Ok(())
        },
        || Ok(()),
    );
    assert!(collision.is_err());
    assert!(source.exists());
    fs::remove_dir(root.join("Fresh"))?;
    let result = f.select("original")?.transact(
        dst,
        &f.recovery,
        || Ok(()),
        || bail!("injected verification failure"),
    );
    assert!(result.unwrap_err().is::<UnverifiedFolder>());
    assert_eq!(fs::read(root.join("Fresh/Task.md"))?, b"external");
    assert!(!source.exists());
    Ok(())
}

#[cfg(any(unix, windows))]
#[test]
fn linked_descendants_ancestors_and_trash_never_escape() -> Result<()> {
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    let f = Fixture::new()?;
    let outside = f._temp.path().join("outside");
    fs::create_dir(&outside)?;
    // cmd's mklink interprets a slash inside a path as the next switch.
    for link in [
        f.v.root.join("00Draft").join("Field").join("alias"),
        f.v.root.join("alias"),
        f.v.root.join(".nxmd-trash"),
    ] {
        #[cfg(unix)]
        symlink(&outside, &link)?;
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/D", "/C", "mklink", "/J"])
                .arg(&link)
                .arg(&outside)
                .status()?
                .success()
        );
        assert_eq!(dunce::canonicalize(&link)?, dunce::canonicalize(&outside)?);
        assert!(f.change(None).is_err());
        assert!(f.change(Some("alias/escaped")).is_err());
        assert!(f.v.root.join("00Draft").is_dir());
        assert_eq!(fs::read_dir(&outside)?.count(), 0);
        #[cfg(unix)]
        fs::remove_file(link)?;
        #[cfg(windows)]
        fs::remove_dir(link)?;
    }
    fs::hard_link(f.v.root.join("00Draft/Task.md"), outside.join("hardlink"))?;
    assert!(f.change(None).is_err());
    Ok(())
}

#[test]
fn exact_wiki_names_and_indirect_dot_links_do_not_rebind() -> Result<()> {
    let f = Fixture::new()?;
    fs::write(f.v.root.join("task.md"), "other")?;
    fs::write(f.v.root.join("Target/TASK.md"), "different")?;
    fs::write(f.v.root.join("Inbox.md"), "[[Task|open]]")?;
    assert!(f.change(None).is_err());
    fs::write(f.v.root.join("Inbox.md"), "unrelated")?;
    for dir in [".References", "Target/.References"] {
        fs::create_dir(f.v.root.join(dir))?;
        fs::write(f.v.root.join(dir).join("Saved.md"), dir)?;
    }
    fs::write(
        f.v.root.join("00Draft/Task.md"),
        "[file](../%2eReferences/Saved.md)",
    )?;
    assert!(f.change(Some("Target/Moved")).is_err());
    assert!(f.v.root.join("00Draft/Task.md").is_file());
    Ok(())
}

#[test]
fn unchanged_text_does_not_authorize_a_replaced_open_document() -> Result<()> {
    let f = Fixture::new()?;
    let path = Path::new("Weather.md");
    let doc = f.v.load(path)?;
    let mut op = f.select("00Draft")?;
    op.protect_open(path, Some(&doc))?;
    fs::rename(f.v.root.join(path), f.v.root.join("former.md"))?;
    fs::write(f.v.root.join(path), doc.baseline())?;
    assert!(
        op.relocate(Some(Path::new("Renamed")), &f.recovery)
            .is_err()
    );
    assert!(f.v.root.join("00Draft").exists());
    Ok(())
}

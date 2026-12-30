//! Windows storage-path controls. Run only on the driver's fresh local volume.
use anyhow::Result;
use nxmd::{
    folder::{self, Folder},
    portable::{Portable, SingleFile, publication::Publisher},
    vault::Vault,
};
use std::{fs, path::Path};

fn sandbox() -> tempfile::TempDir {
    assert_eq!(
        std::env::var("RUNNER_ENVIRONMENT").unwrap(),
        "github-hosted"
    );
    tempfile::tempdir_in(std::env::var_os("NXMD_PROBE").unwrap()).unwrap()
}

#[test]
fn legacy_upgrade_republish_and_identical_substitution() -> Result<()> {
    let dir = sandbox();
    let owner = Portable::acquire(dir.path().join("data"))?;
    owner.prepare()?;
    let session = owner.session_path();
    let backup = session.with_file_name("session.v1.backup.json");
    let legacy = b" { \"active\" : 0 }\r\n";
    fs::write(&session, legacy)?;
    let (mut current, mut publisher) = Publisher::load(&owner)?;
    struct Recorder;
    impl log::Log for Recorder {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }
        fn log(&self, rec: &log::Record) {
            println!("{}", rec.args());
        }
        fn flush(&self) {}
    }
    log::set_logger(&Recorder).unwrap();
    log::set_max_level(log::LevelFilter::Warn);
    publisher.upgrade(&owner, &current, None)?;
    println!(
        "original retained {}, backup {}",
        fs::read(&session)?.as_slice() == legacy,
        backup.exists()
    );
    assert!(publisher.saved(), "{:?}", publisher.warning());
    for i in 0..15 {
        current.sidebar_width = 280. + i as f32;
        publisher.change(&owner, &current);
        assert!(publisher.saved(), "{:?}", publisher.warning());
        let (read, _) = Publisher::load(&owner)?;
        assert_eq!(read.sidebar_width, current.sidebar_width);
        assert_eq!(fs::read(&backup)?, legacy);
    }
    let old = session.with_file_name("displaced-prior-session-with-long-name.json");
    let bytes = fs::read(&session)?;
    fs::rename(&session, &old)?;
    fs::copy(&old, &session)?;
    current.sidebar_visible = false;
    publisher.change(&owner, &current);
    assert!(!publisher.saved());
    publisher.retry(&owner, &current);
    assert!(!publisher.saved());
    for f in [old, session] {
        assert_eq!(fs::read(f)?, bytes);
    }
    assert_eq!(fs::read(&backup)?, legacy);
    Ok(())
}

#[test]
fn open_child_veto_then_closed_move() -> Result<()> {
    let root = sandbox();
    let owner = Portable::acquire(root.path().join("data"))?;
    owner.prepare()?;
    let dir = root.path().join("My Local Vault");
    fs::create_dir(&dir)?;
    let vault = owner.open_vault(&dir)?;
    let key = vault.explorer_identity()?;
    for p in ["a", "b"] {
        folder::create(&vault, &key, Path::new(p), true)?;
    }
    let old = Path::new("a/demo.md");
    let relocated = Path::new("b/Extra long folder title 東京");
    let source = "東京 🦊\r\n";
    fs::write(dir.join(old), source)?;
    let doc = vault.load(old)?;
    let mut selected = Folder::select(&vault, &key, Path::new("a"))?;
    selected.protect_open(old, Some(&doc))?;
    let err = selected
        .relocate(Some(relocated), &owner.recovery_root())
        .unwrap_err();
    assert!(err.to_string().contains("before changing its folder"));
    assert_eq!(fs::read(dir.join(old))?, source.as_bytes());
    assert!(!dir.join(relocated).exists());
    drop(doc);
    let allowed = Folder::select(&vault, &key, Path::new("a"))?;
    allowed.relocate(Some(relocated), &owner.recovery_root())?;
    let mut doc = vault.load(&relocated.join("demo.md"))?;
    assert_eq!(doc.text, source);
    assert_eq!(
        doc.location(),
        Some(vault.checked_location(&doc, true)?.as_str())
    );
    vault.verify(&doc)?;
    doc.text.push_str("saved");
    vault.save(&mut doc)?;
    assert_eq!(fs::read(dir.join(&doc.path))?, doc.text.as_bytes());
    assert!(!dir.join(old).exists());
    Ok(())
}

#[test]
fn original_source_replacement_and_no_clobber() -> Result<()> {
    let dir = sandbox();
    let v = Vault::open(dir.path())?;
    let key = v.explorer_identity()?;
    let source = Path::new("Source.md");
    let data = b"untouched";
    fs::write(dir.path().join(source), data)?;
    let mut doc = v.load(source)?;
    let picked = v.checked_move_source(&doc)?;
    let dest = Path::new("Destination.md");
    fs::write(dir.path().join(dest), b"occupied")?;
    assert!(folder::create(&v, &key, dest, false).is_err());
    assert!(v.move_document(&doc, &picked, dest).is_err());
    assert_eq!(fs::read(dir.path().join(dest))?, b"occupied");
    let displaced = dir.path().join("A new long name for the original note.md");
    fs::rename(dir.path().join(source), &displaced)?;
    fs::write(dir.path().join(source), data)?;
    assert!(
        v.move_document(&doc, &picked, Path::new("next.md"))
            .is_err()
    );
    assert!(!dir.path().join("next.md").exists());
    assert_eq!(fs::read(dir.path().join(source))?, data);
    assert_eq!(fs::read(displaced)?, data);
    fs::write(dir.path().join(source), b"external")?;
    doc.text.push_str("edit");
    assert!(v.save(&mut doc).is_err());
    assert_eq!(fs::read(dir.path().join(source))?, b"external");
    Ok(())
}

#[test]
fn standalone_repeated_publication_and_reopen() -> Result<()> {
    let root = sandbox();
    let owner = Portable::acquire(root.path().join("data"))?;
    owner.prepare()?;
    let path = dunce::canonicalize(root.path())?.join("Standalone long title 🦊.md");
    SingleFile::save_copy(&owner, &path, "é")?;
    let mut selected = SingleFile::select(&owner, &path)?;
    let mut doc = selected.load(&owner)?;
    for _ in 0..20 {
        doc.text.push_str("\r\n東京");
        selected.save(&owner, &mut doc)?;
        selected.verify(&owner, &doc)?;
        assert_eq!(fs::read(&path)?, doc.text.as_bytes());
        assert_eq!(
            SingleFile::select(&owner, &path)?.load(&owner)?.text,
            doc.text
        );
        assert!(!SingleFile::save_copy(&owner, &path, "collision").is_ok());
        assert!(!fs::read_dir(root.path())?.any(|p| {
            p.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".nxmd-save-")
        }));
    }
    Ok(())
}

#[test]
fn matched_target_open_metadata() -> Result<()> {
    use std::{io::Write, os::windows::fs::OpenOptionsExt};
    let d = sandbox();
    let dest = d.path().join("session.json");
    for flags in [Some(128), Some(0), None] {
        fs::write(&dest, b"existing")?;
        let mut stage = tempfile::NamedTempFile::new_in(&d)?;
        stage.write_all(b"new")?;
        stage.as_file().sync_all()?;
        let pin = stage.as_file().try_clone()?;
        let target = flags
            .map(|n| {
                fs::File::options()
                    .access_mode(n)
                    .share_mode(7)
                    .custom_flags(0x02200000)
                    .open(&dest)
            })
            .transpose()?;
        let res = stage.persist(&dest);
        println!(
            "target flags {:?}, result {:?}",
            flags,
            res.as_ref().map(|_| "ok").map_err(|e| &e.error)
        );
        if res.is_err() {
            assert!(flags.is_some());
            assert_eq!(fs::read(&dest)?, b"existing");
        } else {
            assert_eq!(fs::read(&dest)?, b"new");
        }
        drop(target);
        drop(pin);
    }
    Ok(())
}

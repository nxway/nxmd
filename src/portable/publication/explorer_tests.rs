use super::*;
use std::process::Command;

fn legacy() -> (tempfile::TempDir, Portable, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let owner = Portable::acquire(dir.path().join("data")).unwrap();
    owner.prepare().unwrap();
    let raw = format!(
        " {{\r\n \"vault\":{}, \"tabs\":[\"Ω.md\",\"child/b.md\"],\"active\":1 }}\r\n",
        serde_json::to_string(dir.path()).unwrap()
    )
    .into_bytes();
    fs::write(owner.session_path(), &raw).unwrap();
    (dir, owner, raw)
}

#[test]
fn legacy_upgrade_exact_preimage_preserves_core_and_no_clobber() {
    let (_dir, owner, raw) = legacy();
    let path = owner.session_path();
    let backup = path.with_file_name("session.v1.backup.json");
    let (session, mut p) = Publisher::load(&owner).unwrap();
    assert!(p.legacy() && !backup.exists());
    fs::write(&backup, b"foreign").unwrap();
    p.upgrade(&owner, &session, None).unwrap();
    assert!(!p.saved());
    assert_eq!(fs::read(&path).unwrap(), raw);
    assert_eq!(fs::read(&backup).unwrap(), b"foreign");
    fs::remove_file(&backup).unwrap();
    p.retry(&owner, &session);
    assert!(p.saved());
    assert_eq!(fs::read(&backup).unwrap(), raw);
    let id = snapshot(&backup).unwrap().unwrap().id;
    let (restored, mut next) = Publisher::load(&owner).unwrap();
    assert!(!next.legacy());
    assert_eq!(
        serde_json::to_value(&session).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
    assert!(next.upgrade(&owner, &restored, None).is_err());
    next.change(&owner, &restored);
    assert_eq!(snapshot(&backup).unwrap().unwrap().id, id);
    assert_eq!(fs::read(&backup).unwrap(), raw);
}

#[test]
fn strict_format_preserves_bad_inputs_and_unusual_valid_lists() {
    let (dir, owner, _) = legacy();
    let path = owner.session_path();
    let mut s = Session::default();
    s.tabs = (0..5001).map(|i| format!("sub/{i}.md").into()).collect();
    s.vault = Some(dir.path().to_owned());
    s.recent = (0..43).map(|i| dir.path().join(i.to_string())).collect();
    s.active = 4999;
    let original = serde_json::to_vec(&s).unwrap();
    fs::write(&path, &original).unwrap();
    let (session, mut p) = Publisher::load(&owner).unwrap();
    p.upgrade(&owner, &session, None).unwrap();
    assert!(p.saved());
    let restored = Session::load(&path).unwrap();
    assert_eq!(
        (restored.tabs, restored.recent, restored.active),
        (s.tabs, s.recent, 4999)
    );
    let minimal =
        String::from_utf8(config::encode(&Session::default(), Some(&[]), &None).unwrap()).unwrap();
    let valid = serde_json::from_str::<serde_json::Value>(&minimal).unwrap();
    for key in [
        "vault",
        "tabs",
        "active",
        "sidebar_width",
        "sidebar_visible",
        "recent",
        "version",
        "current",
        "explorer",
    ] {
        let mut bad = valid.clone();
        let obj = if matches!(key, "current" | "explorer") {
            &mut bad["vault"]
        } else {
            &mut bad
        };
        obj.as_object_mut().unwrap().remove(key).unwrap();
        assert!(
            config::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{key}"
        );
    }
    let record =
        serde_json::json!({"root":dir.path(),"identity":"f".repeat(64),"expanded":["a/b"]});
    let mut one = valid.clone();
    one["vault"]["explorer"] = serde_json::json!([record]);
    let example = one.to_string();
    assert!(config::decode(example.as_bytes()).is_ok());
    let mut bads = vec![
        r#"{"active":0,"ac\u0074ive":0}"#.to_owned(),
        r#"{"vault":null,"x":1}"#.to_owned(),
        "[]".into(),
        "null".into(),
        r#"{"sidebar_width":1e70}"#.into(),
        r#"{"tabs":["../outside.md"]}"#.into(),
        r#"{"tabs":["a.md"],"active":2}"#.into(),
        example.replace("\"version\":2", "\"version\":3"),
        example.replace("\"version\":2", "\"version\":2,\"version\":2"),
        example.replace(
            "\"current\":null",
            "\"current\":null,\"curr\\u0065nt\":null",
        ),
        example.replace("\"expanded\":", "\"expanded\":[],\"expanded\":"),
        example.replace("\"expanded\":", "\"unknown\":[],\"expanded\":"),
        example.replace("\"a/b\"", "\"a/b\",\"a/b\""),
        example.replace(&record.to_string(), &format!("{record},{record}")),
        example.replace(
            &record.to_string(),
            &serde_json::json!([dir.path(), "f".repeat(64), ["a/b"]]).to_string(),
        ),
        example.replace(&one["vault"].to_string(), "[null,[]]"),
        " ".repeat(config::MAX_SESSION + 1),
    ];
    for path in [
        "a//b",
        "a/../b",
        "./b",
        "/absolute",
        ".obsidian",
        "a/CON",
        "x:y",
        "a/./b",
        "a/",
        "..",
        "",
    ] {
        bads.push(example.replace("a/b", path));
    }
    for (i, bad) in bads.into_iter().enumerate() {
        fs::write(&path, &bad).unwrap();
        assert!(Publisher::load(&owner).is_err(), "rejected case {i}");
        assert_eq!(fs::read(&path).unwrap(), bad.as_bytes());
    }
}

#[test]
fn migration_checks_original_and_backup_across_both_barriers() {
    for point in [Step::BackupSynced, Step::BackupPublished, Step::Synced] {
        for replace_backup in [false, true] {
            let (_dir, owner, raw) = legacy();
            let (s, mut p) = Publisher::load(&owner).unwrap();
            let path = owner.session_path();
            let backup = path.with_file_name("session.v1.backup.json");
            p.upgrading = Some(LEGACY_BACKUP);
            p.folders = Some(vec![]);
            p.offer(&s);
            p.run(&owner, Instant::now(), |at, _| {
                if at == point {
                    fs::write(if replace_backup { &backup } else { &path }, b"foreign")?;
                }
                Ok(())
            });
            assert!(!p.saved());
            assert_eq!(
                fs::read(&path).unwrap(),
                if replace_backup {
                    raw.as_slice()
                } else {
                    b"foreign"
                }
            );
            if replace_backup {
                assert_eq!(fs::read(&backup).unwrap(), b"foreign");
            }
        }
    }
}

#[test]
fn protected_newest_intent_survives_migration_and_supersession() {
    for point in [
        Step::BackupSynced,
        Step::BackupPublished,
        Step::Synced,
        Step::Published,
    ] {
        let (dir, owner, raw) = legacy();
        let (mut s, mut p) = Publisher::load(&owner).unwrap();
        p.upgrading = Some(LEGACY_BACKUP);
        p.folders = Some(vec![]);
        p.offer(&s);
        let id = "c".repeat(64);
        p.run(&owner, Instant::now(), |at, p| {
            if at == point {
                s.sidebar_visible = false;
                p.remember(&s, dir.path(), &id, vec!["A".into(), "A/B".into()])
                    .unwrap();
                p.change(&owner, &s);
            }
            Ok(())
        });
        assert!(!p.saved() && p.tick(&owner, Instant::now()));
        assert!(p.saved());
        let (s, p) = Publisher::load(&owner).unwrap();
        assert!(!s.sidebar_visible);
        assert_eq!(p.expansion(dir.path(), &id).unwrap().len(), 2);
        assert_eq!(
            fs::read(
                owner
                    .session_path()
                    .with_file_name("session.v1.backup.json")
            )
            .unwrap(),
            raw
        );
    }
}

#[test]
fn terminate_at_migration_barriers_and_resume_safely() {
    const CHILD: &str = "NXMD_TEST_MIGRATION_CHILD";
    if let Some(root) = std::env::var_os(CHILD) {
        let dir = Path::new(&root);
        let owner = Portable::acquire(dir.join("data")).unwrap();
        let (s, mut p) = Publisher::load(&owner).unwrap();
        p.upgrading = Some(LEGACY_BACKUP);
        p.folders = Some(vec![]);
        p.offer(&s);
        p.run(&owner, Instant::now(), |step, _| {
            if format!("{step:?}") == std::env::var("NXMD_TEST_MIGRATION_STEP").unwrap() {
                fs::write(dir.join("barrier"), b"")?;
                std::thread::sleep(Duration::from_secs(30));
            }
            Ok(())
        });
        panic!("child not killed");
    }
    for point in [
        Step::BackupSynced,
        Step::BackupPublished,
        Step::Synced,
        Step::Published,
    ] {
        let (dir, owner, raw) = legacy();
        drop(owner);
        let mut child=Command::new(std::env::current_exe().unwrap())
            .args(["--exact","portable::publication::explorer_tests::terminate_at_migration_barriers_and_resume_safely"])
            .env(CHILD,dir.path()).env("NXMD_TEST_MIGRATION_STEP",format!("{point:?}")).spawn().unwrap();
        let limit = Instant::now() + Duration::from_secs(12);
        while !dir.path().join("barrier").exists() {
            assert!(child.try_wait().unwrap().is_none());
            if Instant::now() > limit {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("timed out {point:?}")
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let root = dir.path().join("data");
        assert!(Portable::acquire(root.clone()).is_err());
        child.kill().unwrap();
        child.wait().unwrap();
        let owner = Portable::acquire(root).unwrap();
        let (s, mut p) = Publisher::load(&owner).unwrap();
        let backup = owner
            .session_path()
            .with_file_name("session.v1.backup.json");
        assert_eq!(backup.exists(), point != Step::BackupSynced);
        assert_eq!(p.legacy(), point != Step::Published);
        if p.legacy() {
            assert_eq!(fs::read(owner.session_path()).unwrap(), raw);
            p.upgrade(&owner, &s, None).unwrap();
        }
        assert!(p.saved());
        assert_eq!(fs::read(backup).unwrap(), raw);
        assert!(!Publisher::load(&owner).unwrap().1.legacy());
    }
}

#[test]
fn metadata_ceiling_cannot_shorten_or_evict_saved_state() {
    let (dir, owner, _) = legacy();
    let (s, mut p) = Publisher::load(&owner).unwrap();
    p.upgrade(&owner, &s, None).unwrap();
    let key = "d".repeat(64);
    let paths = |count| {
        (0..count)
            .map(|i| format!("Folder{i}").into())
            .collect::<Vec<_>>()
    };
    p.remember(&s, dir.path(), &key, paths(8192)).unwrap();
    p.change(&owner, &s);
    assert!(p.saved());
    let saved = fs::read(owner.session_path()).unwrap();
    assert!(p.remember(&s, dir.path(), &key, paths(8193)).is_err());
    let long = (0..4000)
        .map(|i| format!("{}-{i}", "a".repeat(150)).into())
        .collect();
    assert!(p.remember(&s, dir.path(), &key, long).is_err());
    assert_eq!(p.expansion(dir.path(), &key).unwrap().len(), 8192);
    assert!(
        p.remember(&s, &dir.path().join("another"), &key, paths(1))
            .is_err()
    );
    p.change(&owner, &s);
    assert_eq!(fs::read(owner.session_path()).unwrap(), saved);
    p.remember(&s, dir.path(), &key, Vec::new()).unwrap();
    for i in 1..32 {
        p.remember(&s, &dir.path().join(i.to_string()), &key, Vec::new())
            .unwrap();
    }
    assert!(
        p.remember(&s, &dir.path().join("other"), &key, Vec::new())
            .is_err()
    );
    assert_eq!(p.expansion(dir.path(), &key), Some(&[][..]));
}

#[test]
fn backup_hardlink_cannot_authorize_migration_even_with_matching_bytes() {
    let (dir, owner, raw) = legacy();
    let path = owner.session_path();
    let foreign = dir.path().join("unrelated");
    fs::write(&foreign, &raw).unwrap();
    fs::hard_link(&foreign, path.with_file_name("session.v1.backup.json")).unwrap();
    let (s, mut p) = Publisher::load(&owner).unwrap();
    p.upgrade(&owner, &s, None).unwrap();
    assert!(!p.saved());
    assert_eq!(fs::read(&path).unwrap(), raw);
    assert_eq!(fs::read(&foreign).unwrap(), raw);
}

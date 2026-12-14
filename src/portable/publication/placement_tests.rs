use super::*;
use serde_json::{Value, json};

fn geometry(x: i32) -> Placement {
    Placement {
        display: "primary".into(),
        x,
        y: 42,
        width: 710,
        height: 540,
        maximized: x % 2 == 0,
    }
}
fn setup() -> (tempfile::TempDir, Portable, Session) {
    let dir = tempfile::tempdir().unwrap();
    let owner = Portable::acquire(dir.path().join("data")).unwrap();
    owner.prepare().unwrap();
    let session = Session {
        vault: Some(dir.path().to_owned()),
        recent: vec![dir.path().to_owned()],
        tabs: vec!["one.md".into(), "Ω.md".into()],
        active: 1,
        sidebar_visible: false,
        sidebar_width: 277.,
    };
    (dir, owner, session)
}
#[test]
fn explicit_v2_upgrade_never_replaces_v1_and_preserves_every_folder() {
    let (dir, owner, s) = setup();
    let path = owner.session_path();
    let records = vec![
        Folders {
            root: dir.path().into(),
            identity: "a".repeat(64),
            expanded: vec!["A/B".into()],
        },
        Folders {
            root: dir.path().join("Other"),
            identity: "b".repeat(64),
            expanded: vec![],
        },
    ];
    let mut before = config::encode(&s, Some(&records), &None).unwrap();
    before.extend(b"\r\n  ");
    fs::write(&path, &before).unwrap();
    let v1 = path.with_file_name(LEGACY_BACKUP);
    let backup = path.with_file_name(EXPLORER_BACKUP);
    fs::write(&v1, b"retained").unwrap();
    let (session, mut p) = Publisher::load(&owner).unwrap();
    assert!(!p.legacy() && !p.remembers_window());
    p.moved(&session, geometry(2), Instant::now());
    assert!(p.saved());
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::write(&backup, b"collision").unwrap();
    p.upgrade(&owner, &session, None).unwrap();
    assert!(!p.saved());
    assert_eq!(fs::read(&backup).unwrap(), b"collision");
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::remove_file(&backup).unwrap();
    p.retry(&owner, &s);
    assert!(p.saved());
    p.moved(&s, geometry(-27), Instant::now());
    p.change(&owner, &s);
    let (restored, again) = Publisher::load(&owner).unwrap();
    assert_eq!(again.placement(), Some(&geometry(-27)));
    assert_eq!(
        serde_json::to_value(restored).unwrap(),
        serde_json::to_value(s).unwrap()
    );
    assert_eq!(
        serde_json::to_value(again.folders).unwrap(),
        serde_json::to_value(records).unwrap()
    );
    assert_eq!(fs::read(backup).unwrap(), before);
    assert_eq!(fs::read(v1).unwrap(), b"retained");
}

#[test]
fn window_reader_requires_exact_version_shape_and_unchanged_rejection() {
    let (_dir, owner, s) = setup();
    let original = config::encode(&s, Some(&[]), &Some(Some(geometry(52)))).unwrap();
    let good: Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(good["version"], 3);
    let mut bad = vec![];
    for object in [
        json!({"width":1}),
        json!(["primary", 52, 42, 710, 540, true]),
        json!(false),
    ] {
        let mut case = good.clone();
        case["window"] = object;
        bad.push(case.to_string());
    }
    for field in ["display", "width", "height", "x", "y", "maximized"] {
        let mut case = good.clone();
        case["window"].as_object_mut().unwrap().remove(field);
        bad.push(case.to_string());
    }
    for (field, val) in [
        ("display", json!("")),
        ("display", json!("x".repeat(65))),
        ("width", json!(0)),
        ("height", json!(-1)),
        ("x", json!(2147483648u64)),
        ("maximized", json!(1)),
        ("other", json!({})),
    ] {
        let mut case = good.clone();
        case["window"][field] = val;
        bad.push(case.to_string());
    }
    let raw = good.to_string();
    bad.push(raw.replace("\"x\":52", r#""x":52,"\u0078":52"#));
    bad.push(raw.replace("\"window\":", r#""window":null,"window":"#));
    bad.push(raw.replace("\"version\":3", "\"version\":2"));
    bad.push(raw.replace("\"version\":3", "\"version\":4"));
    for b in bad {
        fs::write(owner.session_path(), &b).unwrap();
        assert!(Publisher::load(&owner).is_err(), "{b}");
        assert_eq!(fs::read(owner.session_path()).unwrap(), b.as_bytes());
    }
    let none = config::encode(&s, Some(&[]), &Some(None)).unwrap();
    assert_eq!(config::decode(&none).unwrap().2, Some(None));
}
#[test]
fn bounded_coalescing_folds_into_latest_vault_and_close() {
    let (dir, owner, mut s) = setup();
    let (_, mut p) = Publisher::load(&owner).unwrap();
    p.change(&owner, &s);
    let start = Instant::now();
    for x in 0..=20 {
        let at = start + Duration::from_millis(x * 100);
        p.moved(&s, geometry(x as i32), at);
        assert_eq!(p.tick(&owner, at), x == 20);
    }
    assert_eq!(
        Publisher::load(&owner).unwrap().1.placement(),
        Some(&geometry(20))
    );
    let t = start + MAX_BURST;
    p.moved(&s, geometry(21), t);
    assert!(!p.tick(&owner, t + SETTLE - Duration::from_millis(1)));
    assert!(p.tick(&owner, t + SETTLE));
    p.moved(&s, geometry(22), t + SETTLE);
    s.active = 0;
    s.tabs.clear();
    let new = dir.path().join("B");
    s.vault = Some(new.clone());
    s.recent.insert(0, new.clone());
    s.sidebar_visible = true;
    p.remember(&s, &new, &"c".repeat(64), vec!["Ω".into()])
        .unwrap();
    p.change(&owner, &s);
    assert!(p.saved());
    assert!(!p.tick(&owner, t + MAX_BURST));
    let (after, r) = Publisher::load(&owner).unwrap();
    assert_eq!(r.placement(), Some(&geometry(22)));
    assert_eq!(
        r.expansion(&new, &"c".repeat(64)).unwrap(),
        [std::path::PathBuf::from("Ω")]
    );
    assert_eq!(
        serde_json::to_value(after).unwrap(),
        serde_json::to_value(s).unwrap()
    );
}
#[test]
fn motion_cannot_reset_denial_or_replace_an_external_change() {
    let (_dir, owner, s) = setup();
    let (_, mut p) = Publisher::load(&owner).unwrap();
    p.change(&owner, &s);
    let mut at = Instant::now();
    for i in 0..=DELAYS_MS.len() {
        p.moved(&s, geometry(i as i32), at);
        p.run(&owner, at, |step, _| match step {
            Step::Synced => Err(io::ErrorKind::PermissionDenied.into()),
            _ => Ok(()),
        });
        if let State::Waiting(due) = p.state {
            at = due
        }
    }
    for x in 6..35 {
        p.moved(&s, geometry(x), at);
        assert!(matches!(p.state, State::Blocked));
        assert!(!p.tick(&owner, at + EPISODE));
    }
    p.retry(&owner, &s);
    assert_eq!(
        Publisher::load(&owner).unwrap().1.placement(),
        Some(&geometry(34))
    );
    p.moved(&s, geometry(35), at);
    fs::write(owner.session_path(), b"foreign").unwrap();
    assert!(p.tick(&owner, at + SETTLE));
    assert!(matches!(p.state, State::Conflict));
    p.moved(&s, geometry(36), at);
    p.retry(&owner, &s);
    assert_eq!(fs::read(owner.session_path()).unwrap(), b"foreign");
    assert!(!p.saved());
    p.discard();
    assert!(!p.tick(&owner, at + MAX_BURST));
}

use super::*;
use config::Caret;
use serde_json::{Value, json};
use std::fs;

fn location(name: &str, offset: usize) -> Caret {
    Caret {
        vault: "a".repeat(64),
        path: name.into(),
        file: "b".repeat(64),
        sha256: "c".repeat(64),
        offset,
        view: None,
    }
}

fn profile() -> (tempfile::TempDir, Portable) {
    let dir = tempfile::tempdir().unwrap();
    let owner = Portable::acquire(dir.path().join("profile")).unwrap();
    owner.prepare().unwrap();
    (dir, owner)
}

#[test]
fn explicit_v2_and_v3_upgrade_preserves_every_field_and_independent_backups() {
    for version in [2, 3] {
        let (dir, owner) = profile();
        let path = owner.session_path();
        let mut original = json!({"version":version,"vault":{"current":dir.path(),"explorer":[
            {"root":dir.path(),"identity":"a".repeat(64),"expanded":["one","one/two"]},
            {"root":dir.path().join("b"),"identity":"b".repeat(64),"expanded":[]}
        ]},"recent":[dir.path()],"tabs":["A.md","東京.md"],"active":1,"sidebar_width":304,"sidebar_visible":false});
        if version == 3 {
            original["window"] =
                json!({"display":"OLD","x":-35,"y":50,"width":710,"height":510,"maximized":true});
        }
        let raw = format!(" \r\n{original}\r\n");
        fs::write(&path, &raw).unwrap();
        let backup = path.with_file_name(format!("session.v{version}.backup.json"));
        let v1 = path.with_file_name("session.v1.backup.json");
        fs::write(&v1, b"keep").unwrap();
        fs::write(&backup, b"foreign").unwrap();
        let (session, mut p) = Publisher::load(&owner).unwrap();
        assert!(!p.legacy() && !p.remembers_carets());
        assert_eq!(fs::read(&path).unwrap(), raw.as_bytes());
        p.upgrade(&owner, &session, None).unwrap();
        assert!(!p.saved());
        assert_eq!(fs::read(&path).unwrap(), raw.as_bytes());
        assert_eq!(fs::read(&backup).unwrap(), b"foreign");
        fs::remove_file(&backup).unwrap();
        p.retry(&owner, &session);
        assert!(p.saved());
        let c = location("東京.md", 3);
        assert!(p.remember_caret(c.clone(), None));
        p.change(&owner, &session);
        let (_, read) = Publisher::load(&owner).unwrap();
        assert_eq!(read.caret(&c.vault, &c.path), Some(&c));
        let out: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for field in [
            "vault",
            "tabs",
            "active",
            "recent",
            "sidebar_visible",
            "window",
        ] {
            assert_eq!(out[field], original[field]);
        }
        assert_eq!(out["sidebar_width"], 304.);
        assert_eq!(out["version"], 5);
        assert_eq!(fs::read(&backup).unwrap(), raw.as_bytes());
        assert_eq!(fs::read(&v1).unwrap(), b"keep");
    }
}

#[test]
fn malformed_locations_are_never_rewritten() {
    let (_dir, owner) = profile();
    let path = owner.session_path();
    let (session, mut p) = Publisher::load(&owner).unwrap();
    p.remember_caret(location("n.md", 1), None);
    p.change(&owner, &session);
    let valid: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut invalid = vec![];
    for (field, bad) in [
        ("vault", json!("")),
        ("file", json!(false)),
        ("sha256", json!("A".repeat(64))),
        ("path", json!("../out.md")),
        ("path", json!("C:/bad.md")),
        ("path", json!("x.png")),
        ("path", json!(".obsidian/x.md")),
        ("offset", json!(-1)),
        ("offset", json!(1.2)),
        ("future", json!(0)),
    ] {
        let mut s = valid.clone();
        s["carets"][0][field] = bad;
        invalid.push(s.to_string());
    }
    for (key, bad) in [
        ("version", json!(3)),
        ("version", json!(6)),
        ("carets", Value::Null),
        ("carets", json!([valid["carets"][0], valid["carets"][0]])),
        ("window", json!(["d", 10, 10, 10, 10, false])),
        (
            "carets",
            json!([["a".repeat(64), "A.md", "b".repeat(64), "c".repeat(64), 1]]),
        ),
    ] {
        let mut s = valid.clone();
        s[key] = bad;
        invalid.push(s.to_string());
    }
    for key in ["window", "carets"] {
        let mut s = valid.clone();
        s.as_object_mut().unwrap().remove(key);
        invalid.push(s.to_string());
    }
    invalid.push(
        valid
            .to_string()
            .replace("\"offset\":1", r#""offset":1,"\u006fffset":1"#),
    );
    for raw in invalid {
        fs::write(&path, &raw).unwrap();
        assert!(Publisher::load(&owner).is_err(), "{raw}");
        assert_eq!(fs::read(&path).unwrap(), raw.as_bytes());
    }
}

#[test]
fn bounded_caret_eviction_keeps_latest_and_retry_episode() {
    let (_dir, owner) = profile();
    let (session, mut p) = Publisher::load(&owner).unwrap();
    p.metadata.carets = Some(
        (0..config::MAX_CARETS)
            .map(|i| location(&format!("{i}.md"), i))
            .collect(),
    );
    p.remember_caret(location("latest.md", 13), None);
    let key = "a".repeat(64);
    assert!(p.caret(&key, Path::new("0.md")).is_none());
    assert_eq!(
        p.metadata.carets.as_ref().unwrap().len(),
        config::MAX_CARETS
    );
    p.offer(&session);
    let now = Instant::now();
    for n in 0..6 {
        p.run(&owner, now, |step, _| {
            if step == Step::Synced {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(())
        });
        p.remember_caret(location("latest.md", n), None);
        p.change(&owner, &session);
    }
    assert!(matches!(p.state, State::Blocked));
    assert!(!p.tick(&owner, now + Duration::from_secs(60)));
    p.retry(&owner, &session);
    assert!(p.saved());
    let (_, read) = Publisher::load(&owner).unwrap();
    assert_eq!(read.caret(&key, Path::new("latest.md")).unwrap().offset, 5);
}

#[test]
fn v4_stays_strict_until_explicit_v5_upgrade() {
    let (dir, owner) = profile();
    let path = owner.session_path();
    let entry = location("sub/First.md", 42);
    let mut profile = json!({"version":4,"vault":{"current":dir.path(),"explorer":[
        {"root":dir.path(),"identity":"a".repeat(64),"expanded":["sub"]}]},
        "window":{"display":"Parked","x":-4,"y":0,"width":710,"height":510,"maximized":true},
        "recent":[dir.path()],"tabs":["sub/First.md"],"active":0,"sidebar_width":256.0,"sidebar_visible":true,
        "carets":[entry]});
    let view = json!({"anchor":12,"clip":5000,"geometry":42});
    profile["carets"][0]["view"] = view.clone();
    let reject = |data: &str| {
        fs::write(&path, data).unwrap();
        assert!(Publisher::load(&owner).is_err(), "{data}");
        assert_eq!(fs::read(&path).unwrap(), data.as_bytes());
    };
    reject(&profile.to_string());
    profile["version"] = json!(5);
    for bad in [
        Value::Null,
        json!([12, 5000, 42]),
        json!({}),
        json!({"anchor":43,"clip":0,"geometry":1}),
        json!({"anchor":0,"clip":10000,"geometry":42}),
        json!({"anchor":1,"clip":-30001,"geometry":42}),
        json!({"anchor":0,"clip":0,"geometry":0,"extra":false}),
    ] {
        let mut bad_profile = profile.clone();
        bad_profile["carets"][0]["view"] = bad;
        reject(&bad_profile.to_string());
    }
    reject(
        &profile
            .to_string()
            .replace("\"clip\":5000", r#""clip":5000,"\u0063lip":0"#),
    );
    profile["version"] = json!(4);
    profile["carets"][0].as_object_mut().unwrap().remove("view");
    let bytes = format!("\n{profile}\r\n");
    fs::write(&path, &bytes).unwrap();
    let (mut session, mut p) = Publisher::load(&owner).unwrap();
    assert!(p.remembers_carets() && !p.remembers_views());
    session.sidebar_visible = false;
    p.change(&owner, &session);
    assert!(p.saved());
    let before = fs::read(&path).unwrap();
    profile["sidebar_visible"] = json!(false);
    assert_eq!(serde_json::from_slice::<Value>(&before).unwrap(), profile);
    let backup = path.with_file_name("session.v4.backup.json");
    assert!(!backup.exists());
    fs::write(&backup, b"unrelated").unwrap();
    p.upgrade(&owner, &session, None).unwrap();
    assert!(!p.saved());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read(&backup).unwrap(), b"unrelated");
    fs::remove_file(&backup).unwrap();
    p.retry(&owner, &session);
    assert!(p.saved() && p.remembers_views());
    assert_eq!(fs::read(&backup).unwrap(), before);
    profile["version"] = json!(5);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap(),
        profile
    );
    let mut next = entry.clone();
    next.view = Some(config::View {
        anchor: 12,
        clip: 5000,
        geometry: 42,
    });
    assert!(p.remember_caret(next.clone(), None));
    p.change(&owner, &session);
    let (_, loaded) = Publisher::load(&owner).unwrap();
    assert_eq!(loaded.caret(&entry.vault, &entry.path), Some(&next));
    assert_eq!(fs::read(&backup).unwrap(), before);
}

#[test]
fn view_cost_evicts_oldest_without_trimming_core() {
    let (_dir, owner) = profile();
    let (mut session, mut p) = Publisher::load(&owner).unwrap();
    session.tabs = vec!["still-open.md".into()];
    let records = (0..1000)
        .map(|i| {
            let mut c = location(&format!("{}-{i}.md", "z".repeat(225)), 10);
            c.view = Some(config::View {
                anchor: 2,
                clip: 1234,
                geometry: 1234567890123456789,
            });
            c
        })
        .collect::<Vec<_>>();
    p.metadata.carets = Some(records.clone());
    let last = location("last.md", 0);
    assert!(p.remember_caret(last.clone(), None));
    p.change(&owner, &session);
    let (actual, p) = Publisher::load(&owner).unwrap();
    assert_eq!(actual.tabs, session.tabs);
    let kept = p.metadata.carets.unwrap();
    assert!(kept.len() < 1000 && kept.len() > 850);
    assert_eq!(kept.last(), Some(&last));
    assert_eq!(&kept[..kept.len() - 1], &records[1001 - kept.len()..]);
    assert!(serde_json::to_vec(&kept).unwrap().len() <= config::CARET_BYTES);
}

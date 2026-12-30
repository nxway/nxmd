use super::*;
use std::process::Command;

fn wanted(n: usize) -> Session {
    let v = std::path::PathBuf::from(format!("vault-{n}"));
    Session {
        vault: Some(std::env::temp_dir().join(&v)),
        recent: vec![std::env::temp_dir().join(&v), std::env::temp_dir().join("other")],
        tabs: vec![v.join("a.md"), v.join("二.md")],
        active: n % 2,
        sidebar_width: 210. + n as f32,
        sidebar_visible: n % 2 == 0,
    }
}
fn bytes(n: usize) -> Vec<u8> {
    serde_json::to_vec_pretty(&wanted(n)).unwrap()
}

fn install(root: &Path) -> (Portable, Publisher) {
    let owner = Portable::acquire(root.join("data")).unwrap();
    owner.prepare().unwrap();
    let (_, p) = Publisher::load(&owner).unwrap();
    (owner, p)
}
fn baseline() -> (tempfile::TempDir, Portable, Publisher) {
    let dir = tempfile::tempdir().unwrap();
    // Retain the original byte-for-byte six-field publisher oracle.
    let (owner, _) = install(dir.path());
    fs::write(owner.session_path(), b"{}").unwrap();
    let (_, mut p) = Publisher::load(&owner).unwrap();
    p.change(&owner, &wanted(0));
    assert!(p.saved());
    assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(0));
    (dir, owner, p)
}
fn denied(owner: &Portable, p: &mut Publisher, now: Instant) -> Instant {
    p.run(owner, now, |step, _| {
        if step == Step::Synced {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    });
    let State::Waiting(due) = p.state else {
        panic!("{:?}", p.state)
    };
    due
}

#[test]
fn at_every_depth_newest_snapshot_survives_both_publication_boundaries() {
    for point in [Step::Synced, Step::Published] {
        for depth in 0..=DELAYS_MS.len() {
            let (_dir, owner, mut p) = baseline();
            p.offer(&wanted(1));
            let mut now = Instant::now();
            for _ in 0..depth {
                now = denied(&owner, &mut p, now);
            }
            p.run(&owner, now, |step, me| {
                if step == point {
                    me.change(&owner, &wanted(2));
                    me.change(&owner, &wanted(3));
                    assert_eq!(me.state, State::Writing);
                    assert!(!me.tick(&owner, now));
                }
                Ok(())
            });
            assert!(!p.saved());
            assert_eq!(p.desired, Some(bytes(3)));
            let published = usize::from(point == Step::Published);
            assert_eq!(p.acknowledged, 1 + published as u64);
            assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(published));
            if point == Step::Published || depth == 0 {
                assert_eq!(p.state, State::Ready);
                assert!(p.tick(&owner, now));
            } else if depth == DELAYS_MS.len() {
                assert_eq!(p.state, State::Blocked);
                assert!(!p.tick(&owner, now + EPISODE));
                p.retry(&owner, &wanted(3));
            } else {
                assert!(!p.tick(&owner, now));
                assert!(p.tick(&owner, now + Duration::from_millis(DELAYS_MS[depth])));
            }
            assert!(p.saved());
            assert!(p.desired.is_none());
            assert!(!p.tick(&owner, now + EPISODE));
            assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(3));
        }
    }
}

#[test]
fn offers_and_close_cannot_extend_deadline_or_refill_budget() {
    for elapsed in [false, true] {
        let (_dir, owner, mut p) = baseline();
        p.offer(&wanted(1));
        let start = Instant::now();
        let mut now = start;
        for i in 0..DELAYS_MS.len() {
            now = denied(&owner, &mut p, now);
            let generation = p.generation();
            p.change(&owner, &wanted(i + 1));
            assert_eq!(generation, p.generation());
            p.change(&owner, &wanted(i + 2));
            assert_eq!(p.state, State::Waiting(now));
            assert_eq!(p.slots, i + 1);
            assert!(!p.tick(&owner, start));
            if elapsed {
                assert!(p.tick(&owner, start + EPISODE));
                break;
            }
        }
        if !elapsed {
            p.run(&owner, now, |_, _| {
                Err(io::ErrorKind::PermissionDenied.into())
            });
        }
        for n in 10..210 {
            p.change(&owner, &wanted(n));
            assert_eq!(p.state, State::Blocked);
            assert!(!p.tick(&owner, start + EPISODE));
        }
        assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(0));
        p.retry(&owner, &wanted(209));
        assert!(p.saved());
        assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(209));
        p.offer(&wanted(1));
        let wake = denied(&owner, &mut p, Instant::now());
        p.discard();
        p.retry(&owner, &wanted(2));
        p.change(&owner, &wanted(3));
        assert!(!p.tick(&owner, wake));
        assert!(p.desired.is_none());
        assert_eq!(fs::read(owner.session_path()).unwrap(), bytes(209));
    }
}

#[test]
fn no_rebase_on_external_bytes_absence_hardlink_or_replacement() {
    for mode in 0..5 {
        let (dir, owner, mut p) = baseline();
        let path = owner.session_path();
        p.offer(&wanted(1));
        let mut denied_parent_rename = false;
        p.run(&owner, Instant::now(), |step, _| {
            if step == Step::Synced {
                match mode {
                    0 => fs::write(&path, bytes(2))?,
                    1 => fs::remove_file(&path)?,
                    2 => {
                        fs::rename(&path, dir.path().join("old"))?;
                        fs::write(&path, bytes(0))?;
                    }
                    3 => fs::hard_link(&path, dir.path().join("alias"))?,
                    _ => {
                        let parent = path.parent().unwrap();
                        if let Err(err) = fs::rename(parent, dir.path().join("old")) {
                            // NTFS can refuse a directory rename while its
                            // child stage is open. Do not count that as a swap.
                            assert!(cfg!(windows) && err.raw_os_error() == Some(5));
                            denied_parent_rename = true;
                            return Err(err);
                        }
                        fs::create_dir(parent)?;
                        fs::write(&path, bytes(0))?;
                    }
                }
            }
            Ok(())
        });
        if denied_parent_rename {
            assert!(matches!(p.state, State::Waiting(_)));
            assert!(p.check(&owner).is_ok());
            let parent = path.parent().unwrap();
            let old = dir.path().join("old");
            fs::rename(parent, &old).unwrap();
            fs::create_dir(parent).unwrap();
            // Even the original file with unchanged ID in the new
            // parent must not grant ownership.
            fs::rename(old.join("session.json"), &path).unwrap();
            assert_eq!(
                identity(&open(&path, false, false).unwrap()).unwrap(),
                p.baseline.as_ref().unwrap().id
            );
        }
        assert!(
            p.check(&owner).is_err(),
            "missing external change, mode {mode}"
        );
        p.retry(&owner, &wanted(3));
        assert!(!p.saved());
        assert_eq!(p.desired, Some(bytes(3)));
        assert_eq!(
            fs::read(&path).ok(),
            match mode {
                0 => Some(bytes(2)),
                1 => None,
                _ => Some(bytes(0)),
            }
        );
    }
}
#[test]
fn absent_baseline_never_overwrites_appeared_or_unsupported_file() {
    let dir = tempfile::tempdir().unwrap();
    let (owner, mut p) = install(dir.path());
    for bytes in [b"bad".as_slice(), br#"{"new":1}"#] {
        fs::write(owner.session_path(), bytes).unwrap();
        p.change(&owner, &wanted(1));
        p.retry(&owner, &wanted(1));
        assert!(!p.saved());
        assert!(Publisher::load(&owner).is_err());
        assert_eq!(fs::read(owner.session_path()).unwrap(), bytes);
    }
}

#[test]
fn faults_do_not_remove_foreign_stage_or_ack_ambiguous_success() {
    for point in [Step::Created, Step::Written, Step::Synced, Step::Published] {
        let (_dir, owner, mut p) = baseline();
        p.offer(&wanted(1));
        p.run(&owner, Instant::now(), |step, _| {
            if step == point {
                Err(io::Error::other("fault"))
            } else {
                Ok(())
            }
        });
        assert!(matches!(p.state, State::Conflict | State::Blocked));
        assert_eq!(
            fs::read(owner.session_path()).unwrap(),
            bytes(usize::from(point == Step::Published))
        );
        assert_eq!(p.acknowledged, 1);
        p.retry(&owner, &wanted(1));
        assert_eq!(p.saved(), point != Step::Published);
    }
    let (dir, owner, mut p) = baseline();
    let mut foreign = None;
    p.offer(&wanted(1));
    p.run(&owner, Instant::now(), |step, _| {
        if step == Step::Synced {
            let path = fs::read_dir(owner.session_path().parent().unwrap())?
                .flatten()
                .map(|e| e.path())
                .find(|f| f.is_file() && *f != owner.session_path())
                .unwrap();
            fs::rename(&path, dir.path().join("detached"))?;
            fs::write(&path, "foreign")?;
            foreign = Some(path);
        }
        Ok(())
    });
    assert_eq!(p.state, State::Conflict);
    assert_eq!(fs::read(foreign.unwrap()).unwrap(), b"foreign");
}

#[test]
fn kill_at_file_barriers_and_reacquire() {
    const ROOT: &str = "NXMD_TEST_B08_CHILD_ROOT";
    if let Some(root) = std::env::var_os(ROOT) {
        let root = Path::new(&root);
        let (owner, mut p) = install(root);
        p.offer(&wanted(1));
        p.run(&owner, Instant::now(), |step, _| {
            if format!("{step:?}") == std::env::var("NXMD_TEST_B08_POINT").unwrap() {
                fs::write(root.join("barrier"), b"")?;
                std::thread::sleep(Duration::from_secs(30));
            }
            Ok(())
        });
        panic!("child not killed");
    }
    for point in [Step::Created, Step::Written, Step::Synced, Step::Published] {
        let (dir, owner, p) = baseline();
        drop((p, owner));
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "portable::publication::tests::kill_at_file_barriers_and_reacquire",
            ])
            .env(ROOT, dir.path())
            .env("NXMD_TEST_B08_POINT", format!("{point:?}"))
            .spawn()
            .unwrap();
        let limit = Instant::now() + Duration::from_secs(12);
        while !dir.path().join("barrier").exists() {
            assert!(
                child.try_wait().unwrap().is_none(),
                "child failed at {point:?}"
            );
            if Instant::now() > limit {
                let _ = child.kill();
                panic!("barrier timeout");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(Portable::acquire(dir.path().join("data")).is_err());
        child.kill().unwrap();
        child.wait().unwrap();
        let (owner, p) = install(dir.path());
        assert!(p.saved());
        assert_eq!(
            fs::read(owner.session_path()).unwrap(),
            bytes(usize::from(point == Step::Published))
        );
    }
}

#[cfg(unix)]
#[test]
fn redirected_root_profile_and_stage_are_never_followed_for_cleanup() {
    use std::os::unix::fs::symlink;
    for mode in 0..3 {
        let (dir, owner, mut p) = baseline();
        let other = dir.path().join("other");
        let path = owner.session_path();
        p.offer(&wanted(1));
        let mut original = None;
        p.run(&owner, Instant::now(), |point, _| {
            if point == Step::Synced {
                let staged = fs::read_dir(path.parent().unwrap())
                    .unwrap()
                    .flatten()
                    .map(|e| e.path())
                    .find(|f| f.is_file() && *f != path)
                    .unwrap();
                let target = match mode {
                    0 => &owner.root,
                    1 => path.parent().unwrap(),
                    _ => &staged,
                };
                fs::rename(target, &other).unwrap();
                symlink(&other, target).unwrap();
                original = Some(staged);
            }
            Ok(())
        });
        assert_eq!(p.state, State::Conflict);
        assert!(p.check(&owner).is_err() || mode == 2);
        assert_eq!(fs::read(original.unwrap()).unwrap(), bytes(1));
        assert_eq!(fs::read(path).unwrap(), bytes(0));
    }
}

#[cfg(windows)]
#[test]
fn refused_replacement_allows_retry_only_against_the_original_session() {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};

    let (_dir, owner, mut publisher) = baseline();
    let path = owner.session_path();
    let hold = || {
        File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .open(&path)
            .unwrap()
    };
    let lock = hold();
    publisher.change(&owner, &wanted(1));
    assert!(matches!(publisher.state, State::Waiting(_)));
    assert_eq!(fs::read(&path).unwrap(), bytes(0));
    drop(lock);
    publisher.retry(&owner, &wanted(1));
    assert!(publisher.saved());
    assert_eq!(fs::read(&path).unwrap(), bytes(1));

    let lock = hold();
    publisher.change(&owner, &wanted(2));
    assert!(matches!(publisher.state, State::Waiting(_)));
    drop(lock);
    let displaced = path.with_file_name("original-session.json");
    fs::rename(&path, &displaced).unwrap();
    fs::copy(&displaced, &path).unwrap();
    publisher.retry(&owner, &wanted(2));
    assert!(!publisher.saved());
    assert_eq!(fs::read(&path).unwrap(), bytes(1));
    assert_eq!(fs::read(displaced).unwrap(), bytes(1));
}

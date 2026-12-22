use super::*;
use std::fs;
use std::sync::atomic::AtomicUsize;

const LIMIT: Duration = Duration::from_secs(12);

// Per-job barriers, so parallel tests and real notification callbacks cannot
// accidentally release the wrong generation. Deadlines are deadlock guards.
pub(super) struct Gate {
    stage: &'static str,
    occurrence: usize,
    visits: AtomicUsize,
    entered: mpsc::Sender<()>,
    resume: Mutex<mpsc::Receiver<()>>,
}
impl Gate {
    pub(super) fn visit(&self, stage: &str) {
        if stage == self.stage && self.visits.fetch_add(1, Ordering::Relaxed) + 1 == self.occurrence
        {
            self.entered.send(()).unwrap();
            self.resume.lock().unwrap().recv_timeout(LIMIT).unwrap();
        }
    }
}

fn gated(
    vault: &Vault,
    id: u64,
    stage: &'static str,
    occurrence: usize,
) -> (Job, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (mut output, rx) = Endpoint::new(id);
    let (entered, at) = mpsc::channel();
    let (go, resume) = mpsc::channel();
    Arc::get_mut(&mut output).unwrap().barrier = Some(Gate {
        stage,
        occurrence,
        visits: AtomicUsize::new(0),
        entered,
        resume: Mutex::new(resume),
    });
    (
        Job {
            vault: vault.clone(),
            output,
            rx,
        },
        at,
        go,
    )
}

fn fixture(file: &str) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(file), b"exact\r\n").unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    (dir, vault)
}

fn until(mut ready: impl FnMut() -> bool) {
    let until = Instant::now() + LIMIT;
    while !ready() {
        assert!(Instant::now() < until, "catalog ownership deadline");
        thread::sleep(Duration::from_millis(5));
    }
}

fn assert_destination(c: &Catalog, file: &str) {
    until(|| c.snapshot().ready);
    let s = c.snapshot();
    assert_eq!(s.directories.len(), 1);
    let root = &s.directories[Path::new("")];
    assert_eq!(root.len(), 1);
    assert_eq!(root[0].path, Path::new(file));
    assert!(s.images.is_empty() && s.unreadable.is_empty() && s.error.is_none());
}

#[test]
fn replacement_can_publish_while_old_scan_is_frozen() {
    let (_a, a) = fixture("stale.png");
    let (_b, b) = fixture("current.md");
    for (stage, n) in [
        ("enumerate", 2),
        ("sort", 1),
        ("images", 1),
        ("commit", 1),
        ("commit", 2),
    ] {
        let (job, at, go) = gated(&a, 1, stage, n);
        let mut c = Catalog::start(job);
        at.recv_timeout(LIMIT).unwrap();
        let revoked = c.current.clone();
        let partial = c.snapshot();
        if stage == "images" || (stage == "commit" && n == 2) {
            assert_eq!(partial.revision, 1);
            assert!(!partial.ready);
        }
        // Fill the old queue, including refresh. Stop must work even when
        // its wakeup message cannot be enqueued.
        c.refresh();
        for _ in 0..512 {
            let _ = revoked.tx.try_send(Message::Event(Ok(
                notify::Event::default().add_path(a.root.join("stale.png"))
            )));
        }
        assert!(matches!(
            revoked.tx.try_send(Message::Refresh),
            Err(mpsc::TrySendError::Full(_))
        ));
        c.replace(b.clone());
        assert!(revoked.cancelled());
        revoked.commit(&Snapshot {
            revision: 66,
            ready: true,
            ..Snapshot::default()
        });
        assert!(Arc::ptr_eq(&partial, &revoked.snapshot.lock().unwrap()));
        assert_destination(&c, "current.md");
        let winner = c.snapshot();
        go.send(()).unwrap();
        until(|| Arc::strong_count(&revoked) == 1);
        assert!(Arc::ptr_eq(&winner, &c.snapshot()));
        assert_eq!(Arc::strong_count(&partial), 1);
        assert_eq!(fs::read(a.root.join("stale.png")).unwrap(), b"exact\r\n");
    }
}

#[test]
fn two_busy_slots_only_retain_latest_and_shutdown_joins() {
    let (_a, a) = fixture("a.md");
    let (_b, b) = fixture("b.md");
    let (first, at_a, go_a) = gated(&a, 1, "resolve", 1);
    let (second, at_b, go_b) = gated(&b, 2, "images", 1);
    let mut c = Catalog::start(first);
    at_a.recv_timeout(LIMIT).unwrap();
    c.install(second);
    at_b.recv_timeout(LIMIT).unwrap();
    for i in 0..101 {
        let stale = Arc::downgrade(&c.current);
        c.replace(if i % 2 == 0 { a.clone() } else { b.clone() });
        c.refresh();
        if i > 0 {
            assert!(stale.upgrade().is_none());
        }
        assert_eq!(c.workers.len(), 2);
        let q = c.dispatcher.queue.lock().unwrap();
        assert!(Arc::ptr_eq(&q.latest.as_ref().unwrap().output, &c.current));
        assert_eq!(c.snapshot().revision, 0);
    }
    go_a.send(()).unwrap();
    assert_destination(&c, "a.md");
    let shared = c.dispatcher.clone();
    let current = Arc::downgrade(&c.current);
    let shutdown = thread::spawn(move || drop(c));
    until(|| shared.queue.lock().unwrap().shutdown);
    assert!(!shutdown.is_finished());
    go_b.send(()).unwrap();
    shutdown.join().unwrap();
    assert!(current.upgrade().is_none());
    assert_eq!(Arc::strong_count(&shared), 1);
}

#[test]
fn folder_retirement_waits_for_both_busy_slots_and_discards_the_pending_job() {
    let (_a, a) = fixture("a.md");
    let (_b, b) = fixture("b.md");
    let (first, at_a, go_a) = gated(&a, 1, "enumerate", 2);
    let (second, at_b, go_b) = gated(&b, 2, "images", 1);
    let mut c = Catalog::start(first);
    at_a.recv_timeout(LIMIT).unwrap();
    c.install(second);
    at_b.recv_timeout(LIMIT).unwrap();
    c.replace(a.clone());
    let pending = c.current.clone();
    let retired = c.retire_for_folder_change();
    assert!(pending.cancelled());
    assert!(c.dispatcher.queue.lock().unwrap().latest.is_none());
    go_b.send(()).unwrap();
    until(|| c.dispatcher.queue.lock().unwrap().running == 1);
    // The old A is still enumerating. A timeout cannot authorize a move.
    assert_eq!(
        retired.recv_timeout(Duration::from_millis(10)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    assert_eq!(fs::read(a.root.join("a.md")).unwrap(), b"exact\r\n");
    go_a.send(()).unwrap();
    retired.recv_timeout(LIMIT).unwrap();
    assert_eq!(c.dispatcher.queue.lock().unwrap().running, 0);
    fs::rename(a.root.join("a.md"), a.root.join("after.md")).unwrap();
    c.replace(a);
    assert_destination(&c, "after.md");
    let restored = c.snapshot();
    pending.commit(&Snapshot::default());
    assert!(Arc::ptr_eq(&restored, &c.snapshot()));
}

#[test]
fn folder_retirement_releases_nested_watches_and_resumes_a_single_worker() {
    let (_dir, vault) = fixture("root.md");
    fs::create_dir_all(vault.root.join("a/nested")).unwrap();
    fs::write(vault.root.join("a/nested/child.md"), b"keep").unwrap();
    let mut c = Catalog::new(vault.clone());
    until(|| c.snapshot().ready);
    assert!(c.snapshot().directories.contains_key(Path::new("a/nested")));
    c.retire_for_folder_change().recv_timeout(LIMIT).unwrap();
    fs::rename(vault.root.join("a"), vault.root.join("b")).unwrap();
    c.replace(vault.clone());
    assert_eq!(c.workers.len(), 1);
    until(|| c.snapshot().ready);
    let nested = Path::new("b/nested");
    assert_eq!(c.snapshot().directories[nested].len(), 1);
    assert_eq!(
        fs::read(vault.root.join("b/nested/child.md")).unwrap(),
        b"keep"
    );
    fs::write(vault.root.join("b/nested/added.md"), b"external").unwrap();
    until(|| c.snapshot().directories[nested].len() == 2);
}

#[test]
fn background_refresh_can_be_revoked_with_watcher_work_pending() {
    let (_a, a) = fixture("a.md");
    let (_b, b) = fixture("b.md");
    let (job, at, go) = gated(&a, 1, "sort", 2);
    let mut c = Catalog::start(job);
    assert_destination(&c, "a.md");
    fs::write(a.root.join("new.md"), "new").unwrap();
    c.refresh();
    at.recv_timeout(LIMIT).unwrap();
    let old = Arc::downgrade(&c.current);
    for _ in 0..32 {
        c.refresh();
    }
    c.replace(b);
    assert_destination(&c, "b.md");
    go.send(()).unwrap();
    until(|| old.upgrade().is_none());
    c.replace(a);
    until(|| c.snapshot().ready);
    assert_eq!(c.snapshot().directories[Path::new("")].len(), 2);
}

#[test]
fn inaccessible_root_does_not_inherit_the_previous_tree() {
    let (_a, a) = fixture("visible.md");
    let (_b, mut b) = fixture("file.md");
    let mut c = Catalog::new(a.clone());
    assert_destination(&c, "visible.md");
    // A non-directory component is inaccessible even as an elevated user.
    b.root.push("file.md");
    b.root.push("child");
    c.replace(b);
    until(|| c.snapshot().ready);
    let failed = c.snapshot();
    assert!(failed.directories.is_empty() && failed.error.is_some());
    assert!(failed.unreadable.contains(Path::new("")));
    c.replace(a);
    assert_destination(&c, "visible.md");
}

#[test]
fn counted_notification_records_and_overflow() {
    // Two entries, the first DWORD padded. Lengths count bytes, not units.
    let pair = [
        16, 0, 0, 0, 4, 0, 0, 0, 2, 0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 4, 0, 0, 0, 61,
        216, 1, 222,
    ];
    let (a, rest) = record(&pair).unwrap();
    assert_eq!(a, &[65, 0]);
    assert_eq!(record(rest), Some((&pair[28..], &[][..])));
    assert!(record(&[]).is_none());
    assert!(record(&pair[..16]).is_none());
    assert!(record(&rest[..15]).is_none());
    for (field, invalid) in [(0, 8), (0, 70), (8, 0), (8, 1), (8, 80)] {
        let mut bad = pair;
        bad[field] = invalid;
        assert!(record(&bad).is_none());
    }
}

#[test]
fn lost_notifications_force_full_reconciliation_and_image_invalidation() {
    let (_dir, vault) = fixture("root.md");
    let child = Path::new("a/b");
    fs::create_dir_all(vault.root.join(child)).unwrap();
    let c = Catalog::new(vault.clone());
    until(|| c.snapshot().ready);
    let initial = c.snapshot();
    c.current
        .tx
        .send(Message::Event(Ok(
            notify::Event::default().set_flag(notify::event::Flag::Rescan)
        )))
        .unwrap();
    until(|| c.snapshot().image_revision > initial.image_revision);
    assert_eq!(c.snapshot().directories, initial.directories);
    assert!(c.snapshot().listing_revision > initial.listing_revision);
    let nested = vault.root.join(child);
    fs::write(nested.join("picture.jpg"), b"metadata only").unwrap();
    until(|| c.snapshot().images.contains_key("picture.jpg"));
    fs::rename(nested, vault.root.join(".hidden")).unwrap();
    until(|| !c.snapshot().directories.contains_key(child));
    assert!(c.snapshot().images.is_empty());
    assert!(c.snapshot().error.is_none());
}

#[cfg(windows)]
#[test]
fn changes_during_initial_scan_are_observed_without_refresh() {
    let (_dir, vault) = fixture("start.md");
    fs::create_dir_all(vault.root.join("nested")).unwrap();
    let (job, paused, go) = gated(&vault, 1, "images", 1);
    let c = Catalog::start(job);
    paused.recv_timeout(LIMIT).unwrap();
    fs::write(vault.root.join("nested/added.md"), b"late").unwrap();
    fs::write(vault.root.join("late.md"), b"late").unwrap();
    go.send(()).unwrap();
    until(|| {
        let s = c.snapshot();
        s.ready
            && s.directories[Path::new("")].len() == 3
            && s.directories[Path::new("nested")].len() == 1
    });
    assert!(c.snapshot().error.is_none());
}

#[test]
fn unknown_parent_requires_reconciliation_without_traversal() {
    let (_dir, vault) = fixture("root.md");
    let c = Catalog::new(vault.clone());
    until(|| c.snapshot().ready);
    let initial = c.snapshot();
    c.current
        .tx
        .send(Message::Event(Ok(
            notify::Event::default().add_path(vault.root.join("UNKNOW~1/child.md"))
        )))
        .unwrap();
    until(|| c.snapshot().image_revision > initial.image_revision);
    assert_eq!(c.snapshot().directories, initial.directories);
    assert!(c.snapshot().listing_revision > initial.listing_revision);
    assert!(c.snapshot().unreadable.is_empty());
    assert!(c.snapshot().error.is_none());
}

#[cfg(windows)]
#[test]
fn short_image_events_invalidate_without_indexing_aliases() {
    let (_dir, vault) = fixture("long picture.webp");
    let c = Catalog::new(vault.clone());
    until(|| c.snapshot().ready);
    for alias in ["LONGPI~1.WEB", "LONGPI~1.JPE"] {
        let initial = c.snapshot();
        c.current
            .tx
            .send(Message::Event(Ok(
                notify::Event::default().add_path(vault.root.join(alias))
            )))
            .unwrap();
        until(|| c.snapshot().image_revision > initial.image_revision);
        assert_eq!(c.snapshot().directories, initial.directories);
        assert!(c.snapshot().listing_revision > initial.listing_revision);
        assert_eq!(c.snapshot().images, initial.images);
    }
}

#[test]
fn unchanged_directory_notification_keeps_search_ticket_but_refreshes_images() {
    let (_dir, vault) = fixture("root.md");
    let left = vault.root.join("left");
    fs::create_dir(&left).unwrap();
    fs::write(left.join("A.md"), "Straße").unwrap();
    let c = Catalog::new(vault);
    until(|| c.snapshot().ready);
    let initial = c.snapshot();
    let notify = || {
        c.current
            .tx
            .send(Message::Event(Ok(
                notify::Event::default().add_path(left.clone())
            )))
            .unwrap();
    };
    notify();
    until(|| c.snapshot().image_revision > initial.image_revision);
    let next = c.snapshot();
    assert_eq!(next.directories, initial.directories);
    assert!(next.revision > initial.revision);
    assert_eq!(next.listing_revision, initial.listing_revision);
    fs::write(left.join("B.md"), "New").unwrap();
    notify();
    until(|| c.snapshot().directories[Path::new("left")].len() == 2);
    assert!(c.snapshot().listing_revision > initial.listing_revision);
}

//! Vault-local watchers, debounced incremental directory snapshots and image index.
//! Filesystem work is isolated from GPUI; snapshots contain names, never image pixels.
use crate::{
    attachments::ImageIndex,
    images,
    vault::{Entry, Vault},
};
#[cfg(windows)]
mod windows;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Default)]
pub struct Snapshot {
    pub directories: BTreeMap<PathBuf, Arc<Vec<Entry>>>,
    pub images: Arc<ImageIndex>,
    pub revision: u64,
    /// Search freshness. A redundant notice for a known directory may
    /// invalidate image bytes without changing the catalog being searched.
    pub listing_revision: u64,
    pub image_revision: u64,
    pub ready: bool,
    pub unreadable: BTreeSet<PathBuf>,
    pub error: Option<String>,
}
enum Message {
    Event(notify::Result<notify::Event>),
    Refresh,
    Wake,
    Stop,
}
// A fresh endpoint per vault lifetime. The watcher callback receives only a
// sender and an overflow bit, never publication authority or a catalog.
struct Endpoint {
    id: u64,
    snapshot: Mutex<Arc<Snapshot>>,
    tx: SyncSender<Message>,
    stop: AtomicBool,
    #[cfg(test)]
    barrier: Option<tests::Gate>,
}
impl Endpoint {
    fn new(id: u64) -> (Arc<Self>, mpsc::Receiver<Message>) {
        let (tx, rx) = mpsc::sync_channel(512);
        (
            Arc::new(Self {
                id,
                snapshot: Mutex::default(),
                tx,
                stop: AtomicBool::new(false),
                #[cfg(test)]
                barrier: None,
            }),
            rx,
        )
    }
    fn cancelled(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    fn checkpoint(&self, _stage: &'static str) -> bool {
        #[cfg(test)]
        if let Some(gate) = &self.barrier {
            gate.visit(_stage);
        }
        self.cancelled()
    }
    fn cancel(&self) {
        // Serialize revocation only with the pointer swap. No scan, clone,
        // reclamation, watcher call or filesystem operation under this lock.
        {
            let _guard = self.snapshot.lock().unwrap();
            self.stop.store(true, Ordering::Release);
        }
        let _ = self.tx.try_send(Message::Stop);
    }
    fn commit(&self, state: &Snapshot) {
        if self.cancelled() {
            return;
        }
        let mut next = Arc::new(state.clone());
        #[cfg(test)]
        self.checkpoint("commit");
        let mut slot = self.snapshot.lock().unwrap();
        if !self.cancelled() {
            std::mem::swap(&mut *slot, &mut next);
        }
    }
}

struct Job {
    vault: Vault,
    output: Arc<Endpoint>,
    rx: mpsc::Receiver<Message>,
}
#[derive(Default)]
struct Queue {
    latest: Option<Job>,
    running: usize,
    retirement: Option<mpsc::Sender<()>>,
    shutdown: bool,
}
impl Queue {
    fn signal_if_idle(&mut self) {
        if self.running == 0
            && let Some(done) = self.retirement.take()
        {
            let _ = done.send(());
        }
    }
}
#[derive(Default)]
struct Dispatcher {
    queue: Mutex<Queue>,
    wake: Condvar,
}
impl Dispatcher {
    fn serve(&self) {
        loop {
            let job = {
                let mut queue = self.queue.lock().unwrap();
                while queue.latest.is_none() && !queue.shutdown {
                    queue = self.wake.wait(queue).unwrap();
                }
                let Some(job) = queue.latest.take() else {
                    return;
                };
                if job.output.cancelled() {
                    continue;
                }
                // Claim and count under one lock so retirement also covers a
                // job that has left the queue but has yet to open its watcher.
                queue.running += 1;
                job
            };
            let id = job.output.id;
            let released = run(job);
            // Windows drains the request before returning. Other notify
            // backends may send an asynchronous stop request from Drop.
            // Do not admit another watcher on this slot until the backend
            // relinquishes the callback (including outstanding read requests).
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                released.recv_timeout(Duration::from_secs(2))
            {
                if self.queue.lock().unwrap().shutdown {
                    // notify can leak a request if the OS fails CancelIo.
                    // Never reuse this slot. Only final shutdown can leave.
                    log::error!("Catalog watcher release unconfirmed at shutdown");
                    return;
                }
            }
            log::info!("catalog {id} retired");
            let mut queue = self.queue.lock().unwrap();
            queue.running -= 1;
            queue.signal_if_idle();
        }
    }
}

pub struct Catalog {
    current: Arc<Endpoint>,
    dispatcher: Arc<Dispatcher>,
    workers: Vec<thread::JoinHandle<()>>,
}
impl Catalog {
    pub fn new(vault: Vault) -> Self {
        let (output, rx) = Endpoint::new(1);
        Self::start(Job { vault, output, rx })
    }
    fn start(job: Job) -> Self {
        let dispatcher = Arc::new(Dispatcher::default());
        let current = job.output.clone();
        dispatcher.queue.lock().unwrap().latest = Some(job);
        let mut catalog = Self {
            current,
            dispatcher,
            workers: Vec::new(),
        };
        catalog.add_worker();
        catalog
    }
    fn add_worker(&mut self) {
        let dispatcher = self.dispatcher.clone();
        self.workers.push(thread::spawn(move || dispatcher.serve()));
    }
    /// At most two running jobs (so a slow OS call need not hold up the
    /// destination) and one replaceable request, without a watcher or scan.
    pub fn replace(&mut self, vault: Vault) {
        let (output, rx) = Endpoint::new(self.current.id + 1);
        self.install(Job { vault, output, rx });
    }
    /// Stop serving this vault without joining workers on the UI thread.
    pub fn revoke(&mut self) {
        if !self.current.cancelled() {
            log::info!("catalog {} cancel", self.current.id);
            self.current.cancel();
        }
    }
    /// Revoke publication and request release of *both* slots. An earlier
    /// generation can still have open handles under the same vault. Only an
    /// actual receipt means their scans and notify callbacks have retired.
    /// Wait off the UI thread, keep the workspace fenced, then call replace
    /// after the folder operation (including on timeout or refusal).
    pub fn retire_for_folder_change(&mut self) -> mpsc::Receiver<()> {
        self.revoke();
        let (done, receipt) = mpsc::channel();
        let mut queue = self.dispatcher.queue.lock().unwrap();
        queue.latest = None;
        queue.retirement = Some(done);
        queue.signal_if_idle();
        receipt
    }
    fn install(&mut self, job: Job) {
        let resuming = self.current.cancelled();
        self.revoke();
        self.current = job.output.clone();
        let busy = {
            let mut queue = self.dispatcher.queue.lock().unwrap();
            queue.retirement = None;
            queue.latest = Some(job);
            queue.running != 0
        };
        self.dispatcher.wake.notify_one();
        if self.workers.len() == 1 && (!resuming || busy) {
            self.add_worker();
        }
    }
    pub fn snapshot(&self) -> Arc<Snapshot> {
        if self.current.cancelled() {
            return Arc::default();
        }
        self.current.snapshot.lock().unwrap().clone()
    }
    pub fn refresh(&self) {
        let _ = self.current.tx.try_send(Message::Refresh);
    }
}
impl Drop for Catalog {
    fn drop(&mut self) {
        log::info!("catalog {} cancel", self.current.id);
        self.current.cancel();
        {
            let mut queue = self.dispatcher.queue.lock().unwrap();
            queue.shutdown = true;
            queue.retirement = None;
            queue.latest = None;
        }
        self.dispatcher.wake.notify_all();
        for worker in self.workers.drain(..) {
            if worker.join().is_err() {
                log::error!("Catalog worker panicked");
            }
        }
        log::info!("catalog shutdown joined");
    }
}

// FILE_NOTIFY_INFORMATION has a 12-byte header with a counted UTF-16
// name. An empty, truncated or malformed notification means lost coverage.
#[cfg(any(windows, test))]
fn record(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let next = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
    let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
    if length == 0 || !length.is_multiple_of(2) {
        return None;
    }
    let name = bytes[12..].get(..length)?;
    let tail = if next == 0 {
        &[]
    } else if next >= 12 + length && next < bytes.len() {
        &bytes[next..]
    } else {
        return None;
    };
    Some((name, tail))
}

fn run(Job { vault, output, rx }: Job) -> mpsc::Receiver<()> {
    let (ownership, released) = mpsc::channel();
    let events = output.tx.clone();
    let overflow = Arc::new(AtomicBool::new(false));
    let lost = overflow.clone();
    let failed = Arc::new(AtomicBool::new(false));
    let failed_in_callback = failed.clone();
    let mut state = Snapshot::default();
    let callback = move |event: notify::Result<notify::Event>| {
        let _owned = &ownership;
        // A full queue must neither stall retirement nor lose the fact
        // that periodic recovery scans are now necessary.
        if let Err(mpsc::TrySendError::Full(event)) = events.try_send(Message::Event(event)) {
            if matches!(event, Message::Event(Err(_))) {
                failed_in_callback.store(true, Ordering::Relaxed);
            }
            if !lost.swap(true, Ordering::Release) {
                // The worker may have drained the last message before
                // seeing the overflow bit. Wake it if it is now idle.
                let _ = events.try_send(Message::Wake);
            }
        }
    };
    #[cfg(windows)]
    let root_watch = windows::watch(&vault.root, callback)
        .map_err(|e| {
            state.error = Some(format!("File watcher: {e}; using periodic recovery scans"))
        })
        .ok();
    #[cfg(windows)]
    let mut watcher = None;
    #[cfg(not(windows))]
    let mut watcher = notify::recommended_watcher(callback)
        .map_err(|e| {
            state.error = Some(format!("File watcher: {e}; using periodic recovery scans"))
        })
        .ok();
    log::info!("catalog {} initial", output.id);
    scan(
        &vault,
        Path::new(""),
        &mut state,
        &mut watcher,
        &output,
        true,
    );
    publish(&mut state, &output, true, true);
    if !output.cancelled() {
        log::info!("catalog {} ready", output.id);
    }
    let mut pending = BTreeSet::new();
    #[cfg(windows)]
    if root_watch.is_none() {
        let _ = output.tx.try_send(Message::Refresh);
    }
    const DEBOUNCE: Duration = Duration::from_millis(150);
    const RECOVERY: Duration = Duration::from_secs(5);
    let mut full = false;
    let mut image_change = false;
    let mut directories_only = true;
    let mut last_event = Instant::now();
    let mut fallback = Instant::now();
    while !output.cancelled() {
        // No timer on a healthy idle catalog. Stop, refresh, loss and
        // directory changes all wake the same bounded receiver.
        let message = if full || !pending.is_empty() {
            rx.recv_timeout(DEBOUNCE.saturating_sub(last_event.elapsed()))
        } else if state.error.is_some() {
            rx.recv_timeout(RECOVERY.saturating_sub(fallback.elapsed()))
        } else {
            rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected)
        };
        match message {
            Ok(Message::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Message::Refresh) => {
                full = true;
                last_event = Instant::now();
            }
            Ok(Message::Event(Ok(event))) if event.need_rescan() => {
                full = true;
                image_change = true;
            }
            Ok(Message::Event(Ok(event)))
                if !matches!(event.kind, notify::EventKind::Access(_)) =>
            {
                for path in event.paths {
                    if output.cancelled() {
                        break;
                    }
                    let Ok(path) = path.strip_prefix(&vault.root) else {
                        continue;
                    };
                    if path.components().any(|c| {
                        !matches!(c, std::path::Component::Normal(_))
                            || c.as_os_str().to_string_lossy().starts_with('.')
                    }) {
                        continue;
                    }
                    last_event = Instant::now();
                    let parent = path.parent().unwrap_or(Path::new(""));
                    // The Windows subtree notification can use short names
                    // or an alternate spelling. Reconcile *known* directories
                    // on uncertainty. Never traverse an event-supplied path.
                    if !state.directories.contains_key(parent) {
                        full = true;
                        image_change = true;
                        continue;
                    }
                    pending.insert(parent.to_path_buf());
                    let directory = state.directories.contains_key(path);
                    directories_only &= directory;
                    image_change |= images::supported(path) || directory;
                    // NTFS can report a short leaf even when the parent
                    // matches. Invalidate JPEG and WebP on 8.3 spellings
                    // without admitting short extensions to the image index.
                    if cfg!(windows)
                        && path.extension().is_some_and(|ext| {
                            ext.eq_ignore_ascii_case("jpe") || ext.eq_ignore_ascii_case("web")
                        })
                    {
                        image_change = true;
                    }
                    if directory {
                        pending.insert(path.to_path_buf());
                    }
                }
            }
            Ok(Message::Event(Err(e))) => {
                state.error = Some(format!("File watcher: {e}; refresh recovery enabled"));
                full = true;
                image_change = true;
            }
            Ok(Message::Event(Ok(_)) | Message::Wake) | Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if overflow.swap(false, Ordering::Acquire)
            || (state.error.is_some() && fallback.elapsed() >= RECOVERY)
        {
            full = true;
            image_change = true;
            if failed.swap(false, Ordering::Relaxed) {
                state.error =
                    Some("File watcher failed under load; using periodic recovery scans".into());
            }
        }
        if (full || !pending.is_empty()) && last_event.elapsed() >= DEBOUNCE {
            log::info!("catalog {} refresh", output.id);
            let revalidate = full || !directories_only;
            directories_only = true;
            if full {
                full = false;
                pending.insert(PathBuf::new());
                pending.extend(
                    state
                        .directories
                        .keys()
                        .take_while(|_| !output.cancelled())
                        .cloned(),
                );
                fallback = Instant::now();
            }
            let before = state.directories.clone();
            let unreadable = state.unreadable.clone();
            for dir in std::mem::take(&mut pending) {
                if output.cancelled() {
                    break;
                }
                // An earlier parent scan in this batch may have removed it.
                if dir.as_os_str().is_empty() || state.directories.contains_key(&dir) {
                    scan(&vault, &dir, &mut state, &mut watcher, &output, false);
                }
            }
            if output.cancelled() {
                break;
            }
            let changed = state.directories != before;
            let listing_changed =
                changed || unreadable != state.unreadable || state.error.is_some();
            if listing_changed || image_change {
                // Initial enumeration can generate directory notices on NTFS.
                // Honor media invalidation, but don't lose a search gesture on
                // an identical tree. Full/uncertain scans retain the old fence.
                publish(
                    &mut state,
                    &output,
                    image_change || changed,
                    listing_changed || revalidate,
                );
            }
            log::info!("catalog {} refreshed", output.id);
            image_change = false;
        }
    }
    log::info!("catalog {} stopping", output.id);
    // Retire the last publication off the UI thread even if the worker
    // observes cancellation before the caller drops its endpoint.
    let empty = Arc::default();
    let old = std::mem::replace(&mut *output.snapshot.lock().unwrap(), empty);
    drop(old);
    released
}
fn scan(
    v: &Vault,
    dir: &Path,
    state: &mut Snapshot,
    watcher: &mut Option<RecommendedWatcher>,
    output: &Endpoint,
    root_partial: bool,
) {
    if output.cancelled() {
        return;
    }
    let listing = v.entries_until(dir, |stage| {
        if output.checkpoint(stage) {
            log::info!("catalog {} interrupted {stage}", output.id);
            return true;
        }
        false
    });
    if output.cancelled() {
        return;
    }
    let entries = match listing {
        Ok(Some(entries)) => entries,
        Ok(None) => return,
        Err(e) => {
            if dir.as_os_str().is_empty() {
                state.error = Some("Vault is unavailable; press F5 to retry".into());
            }
            remove(v, dir, state, watcher, output);
            if e.downcast_ref::<std::io::Error>()
                .is_none_or(|e| e.kind() != std::io::ErrorKind::NotFound)
            {
                state.unreadable.insert(dir.to_owned());
            }
            return;
        }
    };
    state.unreadable.remove(dir);
    let new = !state.directories.contains_key(dir);
    if new
        && let Some(w) = watcher
        && let Err(e) = w.watch(&v.root.join(dir), RecursiveMode::NonRecursive)
    {
        state.error = Some(format!("Cannot watch {}: {e}", dir.display()));
    }
    let children: BTreeSet<_> = entries
        .iter()
        .take_while(|_| !output.cancelled())
        .filter(|e| e.directory)
        .map(|e| e.path.clone())
        .collect();
    if output.cancelled() {
        return;
    }
    state
        .unreadable
        .retain(|p| p.parent() != Some(dir) || children.contains(p));
    if !new {
        let stale: Vec<_> = state
            .directories
            .keys()
            .filter(|p| p.parent() == Some(dir) && !children.contains(*p))
            .cloned()
            .collect();
        for path in stale {
            if output.cancelled() {
                return;
            }
            remove(v, &path, state, watcher, output);
        }
    }
    state
        .directories
        .insert(dir.to_path_buf(), Arc::new(entries));
    if root_partial {
        // Root rows become available before the background basename index finishes.
        state.revision += 1;
        state.listing_revision = state.revision;
        output.commit(state);
    }
    for child in children {
        if output.cancelled() {
            return;
        }
        if !state.directories.contains_key(&child) {
            scan(v, &child, state, watcher, output, false);
        }
    }
}
fn remove(
    v: &Vault,
    dir: &Path,
    state: &mut Snapshot,
    watcher: &mut Option<RecommendedWatcher>,
    output: &Endpoint,
) {
    state.unreadable.retain(|p| !p.starts_with(dir));
    let removed: Vec<_> = state
        .directories
        .keys()
        .filter(|p| p.starts_with(dir))
        .cloned()
        .collect();
    for path in removed {
        if output.cancelled() {
            return;
        }
        state.directories.remove(&path);
        if let Some(w) = watcher {
            let _ = w.unwatch(&v.root.join(path));
        }
    }
}
fn publish(state: &mut Snapshot, output: &Endpoint, images_changed: bool, revalidate: bool) {
    if output.cancelled() {
        return;
    }
    if images_changed {
        let mut index = ImageIndex::new();
        for entries in state.directories.values() {
            if output.cancelled() {
                return;
            }
            for e in entries.iter() {
                if output.checkpoint("images") {
                    return;
                }
                if e.directory || !images::supported(&e.path) {
                    continue;
                }
                index
                    .entry(e.path.file_name().unwrap().to_string_lossy().to_lowercase())
                    .or_default()
                    .push(e.path.clone());
            }
        }
        state.images = Arc::new(index);
        state.image_revision += 1;
    }
    state.ready = true;
    state.revision += 1;
    if revalidate {
        state.listing_revision = state.revision;
    }
    output.commit(state);
}

#[cfg(test)]
mod tests;

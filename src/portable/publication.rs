//! One session owner on the workspace event loop. Offers never start a second
//! writer. The existing workspace tick polls the current deadline, so there is
//! no queue of timers, tasks, or callbacks holding old vaults alive.
use super::{Portable, plain};
use crate::{
    config::{self, Folders, Session},
    note_move::identity,
};
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};

pub(crate) use crate::note_move::Id;

// Keep original bytes as well as identity. No read-data handles across
// replacement on Windows. Local exFAT needs a metadata-only witness to
// distinguish a recycled directory entry from the original session.
struct Snapshot {
    id: Id,
    bytes: Vec<u8>,
    #[cfg(unix)]
    _pin: File, // an unlinked inode must not be recycled during the comparison
    #[cfg(windows)]
    exfat: Option<File>,
}

impl Snapshot {
    fn check_live(&self) -> Result<()> {
        #[cfg(windows)]
        if self.id.is_exfat() {
            let live = self.exfat.as_ref().context("Cannot verify the original session")?;
            ensure!(identity(live)? == self.id, "Session file was moved or replaced");
        }
        Ok(())
    }
}

pub(crate) fn open(path: &Path, directory: bool, read_data: bool) -> Result<File> {
    plain(path, directory)?;
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::*;
        if !read_data {
            options.access_mode(FILE_READ_ATTRIBUTES);
        }
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
    }
    #[cfg(unix)]
    let _ = read_data;
    let f = options.open(path)?;
    let meta = f.metadata()?;
    ensure!(
        if directory {
            meta.is_dir()
        } else {
            meta.is_file()
        },
        "Path type changed"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(directory || meta.nlink() == 1, "Hard-linked file");
    }
    #[cfg(windows)]
    {
        use std::os::windows::{fs::MetadataExt, io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::*;
        ensure!(
            meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
            "Redirected path"
        );
        if !directory {
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
                return Err(io::Error::last_os_error().into());
            }
            ensure!(info.nNumberOfLinks == 1, "Hard-linked file");
        }
    }
    Ok(f)
}

fn snapshot(path: &Path) -> Result<Option<Snapshot>> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    let file = open(path, false, true)?;
    let id = identity(&file)?;
    let bytes = config::read_limited(&file)?;
    ensure!(
        identity(&file)? == id && identity(&open(path, false, false)?)? == id,
        "Session changed during read"
    );
    Ok(Some(Snapshot {
        id,
        bytes,
        #[cfg(unix)]
        _pin: file,
        #[cfg(windows)]
        exfat: id.witness(path)?,
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Saved,
    Discarded,
    Ready,
    Writing,
    Waiting(Instant),
    Blocked,
    Conflict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    BackupSynced,
    BackupPublished,
    Created,
    Written,
    Synced,
    Published,
}

const DELAYS_MS: [u64; 5] = [250, 500, 1000, 2000, 4000];
const EPISODE: Duration = Duration::from_secs(10);

/// A complete, admission-tested projection of the closed documents and
/// Explorer tree. Install only after verified filesystem completion.
pub struct FolderUpdate {
    folders: Option<Vec<Folders>>,
    metadata: config::Metadata,
    generation: u64,
}

pub struct Publisher {
    root: File,
    profile: File,
    baseline: Option<Snapshot>,
    folders: Option<Vec<Folders>>,
    metadata: config::Metadata,
    backup: &'static str,
    upgrading: bool,
    desired: Option<Vec<u8>>,
    generation: u64,
    acknowledged: u64,
    state: State,
    episode_end: Option<Instant>,
    slots: usize,
}

impl Publisher {
    pub fn load(owner: &Portable) -> Result<(Session, Self)> {
        let path = owner.session_path();
        let mut this = Self {
            root: open(&owner.root, true, false)?,
            profile: open(path.parent().unwrap(), true, false)?,
            baseline: None,
            folders: None,
            metadata: Default::default(),
            backup: "session.v1.backup.json",
            upgrading: false,
            desired: None,
            generation: 0,
            acknowledged: 0,
            state: State::Saved,
            episode_end: None,
            slots: 0,
        };
        this.check_owner(owner)?;
        this.baseline = snapshot(&path)?;
        this.check_owner(owner)?;
        let (session, folders, metadata) = match &this.baseline {
            None => (
                Session::default(),
                Some(Vec::new()),
                config::Metadata::default().upgraded(),
            ),
            Some(old) => config::decode(&old.bytes)?,
        };
        this.backup = if metadata.carets.is_some() {
            "session.v4.backup.json"
        } else if metadata.window.is_some() {
            "session.v3.backup.json"
        } else if folders.is_some() {
            "session.v2.backup.json"
        } else {
            "session.v1.backup.json"
        };
        this.metadata = metadata;
        this.folders = folders;
        Ok((session, this))
    }

    pub fn legacy(&self) -> bool {
        self.folders.is_none()
    }

    pub fn remembers_views(&self) -> bool {
        self.metadata.views
    }

    pub fn remembers_carets(&self) -> bool {
        self.metadata.carets.is_some()
    }

    pub fn caret(&self, vault: &str, path: &Path) -> Option<&config::Caret> {
        self.metadata
            .carets
            .as_ref()?
            .iter()
            .find(|c| c.vault == vault && c.path == path)
    }

    /// A verified move with no transferable committed offset invalidates
    /// both the old name and any unrelated previous occupant of the new one.
    pub fn forget_moved_carets(&mut self, vault: &str, old: &Path, new: &Path) {
        if let Some(values) = &mut self.metadata.carets {
            values.retain(|c| c.vault != vault || (c.path != old && c.path != new));
        }
    }

    /// Called only at a coalesced or synchronous workspace publication boundary.
    /// Evict oldest optional locations only. Never trim core or Explorer state.
    pub fn remember_caret(&mut self, value: config::Caret, moved_from: Option<&Path>) -> bool {
        let Some(values) = self.metadata.carets.as_mut() else {
            return false;
        };
        if moved_from.is_none() && values.iter().any(|c| c == &value) {
            return false;
        }
        let Ok(cost) = serde_json::to_vec(&value) else {
            return false;
        };
        if cost.len() + 2 > config::CARET_BYTES {
            return false;
        }
        values.retain(|c| {
            c.vault != value.vault || (c.path != value.path && Some(c.path.as_path()) != moved_from)
        });
        values.push(value);
        let mut size = serde_json::to_vec(values)
            .expect("validated session paths")
            .len();
        let mut n = 0;
        while values.len() - n > config::MAX_CARETS || size > config::CARET_BYTES {
            size -= serde_json::to_vec(&values[n]).unwrap().len() + 1;
            n += 1;
        }
        values.drain(..n);
        true
    }

    /// The caller obtained explicit consent. The backup must still be verified
    /// at each attempt, including a retry after the first replace was denied.
    pub fn upgrade(
        &mut self,
        owner: &Portable,
        session: &Session,
        initial: Option<(&Path, &str, Vec<std::path::PathBuf>)>,
    ) -> Result<()> {
        ensure!(
            !self.remembers_views() && self.saved(),
            "Upgrade requires a saved v1–v4 workspace"
        );
        let records = self.folders.clone().unwrap_or_else(|| {
            initial
                .into_iter()
                .map(|(root, key, expanded)| Folders {
                    root: root.to_owned(),
                    identity: key.to_owned(),
                    expanded,
                })
                .collect::<Vec<_>>()
        });
        let next = self.metadata.upgraded();
        config::serialize(session, Some(&records), &next)?;
        self.check(owner)?;
        self.metadata = next;
        self.upgrading = true;
        self.folders = Some(records);
        self.change(owner, session);
        Ok(())
    }

    pub fn expansion(&self, root: &Path, identity: &str) -> Option<&[std::path::PathBuf]> {
        self.folders
            .as_ref()?
            .iter()
            .find(|f| f.root == root && f.identity == identity)
            .map(|f| f.expanded.as_slice())
    }

    /// Commit only a complete, encodable record. A bound cannot evict other
    /// vaults or sacrifice the core workspace to make room.
    pub fn remember(
        &mut self,
        session: &Session,
        root: &Path,
        identity: &str,
        paths: Vec<std::path::PathBuf>,
    ) -> Result<()> {
        let mut next = self.folders.clone().context("Upgrade the session first")?;
        next.retain(|f| f.root != root);
        next.push(Folders {
            root: root.to_path_buf(),
            identity: identity.to_owned(),
            expanded: paths,
        });
        config::serialize(session, Some(&next), &self.metadata)?;
        self.folders = Some(next);
        Ok(())
    }

    pub fn prepare_folder_update(
        &self,
        owner: &Portable,
        session: &Session,
        identity: &str,
        old: &Path,
        new: Option<&Path>,
        expanded: Vec<std::path::PathBuf>,
    ) -> Result<FolderUpdate> {
        use crate::folder::below;
        ensure!(self.saved(), "Save the workspace before changing a folder");
        self.check(owner)?;
        let root = session.vault.as_deref().context("No active vault")?;
        let source = root.join(old);
        let target = new.map(|p| root.join(p));
        for other in session
            .recent
            .iter()
            .chain(self.folders.iter().flatten().map(|f| &f.root))
        {
            ensure!(
                !below(other, &source) && !target.as_ref().is_some_and(|t| below(other, t)),
                "This folder contains a remembered vault. Keep that vault in place"
            );
        }
        let mut metadata = self.metadata.clone();
        if let Some(carets) = &mut metadata.carets {
            carets.retain_mut(|caret| {
                if caret.vault != identity {
                    return true;
                }
                if new.is_some_and(|p| below(&caret.path, p)) {
                    return false;
                }
                if let Ok(tail) = caret.path.strip_prefix(old) {
                    let Some(dest) = new else { return false };
                    caret.path = dest.join(tail);
                    return true;
                }
                !below(&caret.path, old)
            });
        }
        let mut folders = self.folders.clone();
        if let Some(records) = &mut folders {
            records.retain(|f| f.root != root);
            records.push(Folders {
                root: root.into(),
                identity: identity.into(),
                expanded,
            });
        }
        config::serialize(session, folders.as_deref(), &metadata)?;
        Ok(FolderUpdate {
            folders,
            metadata,
            generation: self.generation,
        })
    }

    pub fn apply_folder_update(&mut self, update: FolderUpdate) -> Result<()> {
        ensure!(
            update.generation == self.generation,
            "Workspace changed during folder operation"
        );
        self.folders = update.folders;
        self.metadata = update.metadata;
        Ok(())
    }

    fn check_owner(&self, owner: &Portable) -> Result<()> {
        ensure!(
            identity(&open(&owner.root, true, false)?)? == identity(&self.root)?,
            "Portable root changed"
        );
        ensure!(
            identity(&open(&owner.root.join("instance.lock"), false, false)?)?
                == identity(&owner._owner)?,
            "Instance lease changed"
        );
        ensure!(
            identity(&open(&owner.root.join("profile"), true, false)?)? == identity(&self.profile)?,
            "Profile changed"
        );
        Ok(())
    }

    /// A single file does not establish a vault recovery boundary. Check
    /// the held profile and instance lease before using its recovery slots.
    pub fn check_recovery_owner(&self, owner: &Portable) -> Result<()> {
        self.check_owner(owner)?;
        plain(&owner.recovery_root(), true)?;
        Ok(())
    }

    fn check(&self, owner: &Portable) -> Result<()> {
        self.check_owner(owner)?;
        let current = snapshot(&owner.session_path())?;
        if let Some(original) = &self.baseline {
            original.check_live()?;
        }
        let key = |s: &Snapshot| s.id;
        ensure!(
            current.as_ref().map(key) == self.baseline.as_ref().map(key)
                && current.as_ref().map(|s| &s.bytes) == self.baseline.as_ref().map(|s| &s.bytes),
            "External session change"
        );
        Ok(())
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn saved(&self) -> bool {
        self.state == State::Saved && self.acknowledged == self.generation
    }
    pub fn warning(&self) -> Option<&'static str> {
        match self.state {
            State::Saved | State::Discarded => None,
            State::Waiting(_) => Some("Workspace unsaved · access denied, retrying"),
            State::Conflict => Some("Workspace unsaved · check file or folder"),
            State::Blocked => Some("Workspace unsaved · write failed, stopped"),
            _ => Some("Saving workspace…"),
        }
    }

    pub fn discard(&mut self) {
        // Only called after final close acceptance. Retire the deadline too.
        self.desired = None;
        self.state = State::Discarded;
    }

    fn offer(&mut self, session: &Session) {
        if self.state == State::Discarded {
            return;
        }
        let bytes = config::serialize(session, self.folders.as_deref(), &self.metadata);
        // Repeated close requests for the same pending intent are not edits.
        if let Ok(ref raw) = bytes
            && self.desired.as_ref() == Some(raw)
        {
            return;
        }
        self.generation += 1;
        match bytes {
            Ok(raw) => self.desired = Some(raw),
            Err(e) => {
                log::warn!("Workspace serialization failed: {e}");
                self.desired = None;
                self.state = State::Blocked;
                return;
            }
        }
        if self.state == State::Saved {
            self.state = State::Ready;
        }
    }

    pub fn change(&mut self, owner: &Portable, session: &Session) {
        self.offer(session);
        if self.state == State::Ready {
            self.run(owner, Instant::now(), |_, _| Ok(()));
        }
    }

    pub fn retry_due(&self, now: Instant) -> bool {
        matches!(self.state, State::Waiting(due) if now >= due)
    }

    pub fn tick(&mut self, owner: &Portable, now: Instant) -> bool {
        if self.state == State::Ready {
            self.run(owner, now, |_, _| Ok(()));
            return true;
        }
        if let State::Waiting(due) = self.state
            && now >= due
        {
            if self.episode_end.is_some_and(|end| now >= end) {
                self.state = State::Blocked;
            } else {
                self.run(owner, now, |_, _| Ok(()));
            }
            return true;
        }
        false
    }

    pub fn retry(&mut self, owner: &Portable, session: &Session) {
        if self.saved() || matches!(self.state, State::Writing | State::Discarded) {
            return;
        }
        self.slots = 0;
        self.episode_end = None;
        self.offer(session);
        if self.desired.is_some() {
            self.run(owner, Instant::now(), |_, _| Ok(()));
        }
    }

    fn schedule(&mut self, now: Instant) {
        let end = *self.episode_end.get_or_insert(now + EPISODE);
        self.state = if let Some(ms) = DELAYS_MS.get(self.slots)
            && now < end
        {
            self.slots += 1;
            State::Waiting((now + Duration::from_millis(*ms)).min(end))
        } else {
            State::Blocked
        };
    }

    fn run(
        &mut self,
        owner: &Portable,
        now: Instant,
        mut step: impl FnMut(Step, &mut Self) -> io::Result<()>,
    ) {
        let generation = self.generation;
        let raw = self.desired.take().expect("pending workspace");
        self.state = State::Writing;
        let result = self.write(owner, generation, &raw, &mut step);
        if self.generation == generation && result.as_ref().is_err() {
            self.desired = Some(raw);
        }
        match result {
            Ok(Some(published)) => {
                self.baseline = Some(published);
                self.upgrading = false;
                self.acknowledged = generation;
                self.slots = 0;
                self.episode_end = None;
                self.state = if self.generation == generation {
                    State::Saved
                } else {
                    State::Ready
                };
            }
            Ok(None) if self.episode_end.is_some() => self.schedule(now),
            Ok(None) => self.state = State::Ready,
            Err(e) => {
                log::warn!("Workspace generation {generation} unpublished: {e:#}");
                if let Some(io) = e.downcast_ref::<io::Error>() {
                    if matches!(
                        io.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock
                    ) || cfg!(windows) && matches!(io.raw_os_error(), Some(32 | 33))
                    {
                        self.schedule(now);
                    } else {
                        self.state = State::Blocked;
                    }
                } else {
                    self.state = State::Conflict;
                }
            }
        }
    }

    fn write(
        &mut self,
        owner: &Portable,
        generation: u64,
        raw: &[u8],
        step: &mut impl FnMut(Step, &mut Self) -> io::Result<()>,
    ) -> Result<Option<Snapshot>> {
        self.check(owner)?;
        let path = owner.session_path();
        let backup = path.with_file_name(self.backup);
        let evidence = if self.upgrading {
            let old = self.baseline.as_ref().context("Missing legacy session")?;
            let original = old.bytes.clone();
            let saved = match snapshot(&backup)? {
                Some(existing) => existing,
                None => {
                    match self.stage(owner, generation, &backup, &original, true, None, step)? {
                        Some(saved) => saved,
                        None => return Ok(None),
                    }
                }
            };
            ensure!(
                saved.bytes == original,
                "A different session backup already exists"
            );
            Some(saved)
        } else {
            None
        };
        self.stage(
            owner,
            generation,
            &path,
            raw,
            false,
            evidence.as_ref(),
            step,
        )
    }

    fn replace_session(
        &mut self,
        _owner: &Portable,
        path: &Path,
        tmp: tempfile::NamedTempFile,
    ) -> Result<File> {
        // Windows denies replacing an open target even with zero access
        // and full sharing. Keep the witness until the final checked handoff.
        #[cfg(windows)]
        let released = {
            let old = self.baseline.as_mut().context("Missing session baseline")?;
            old.check_live()?;
            old.exfat.take().is_some()
        };
        let result = tmp.persist(path);
        #[cfg(windows)]
        if released && result.is_err() {
            // Before scheduling a retry, prove the exact old file is still
            // there. Never adopt another writer's contents as our baseline.
            self.check_owner(_owner)?;
            let current = snapshot(path)?.context("Session missing after refusal")?;
            let old = self.baseline.as_mut().context("Missing session baseline")?;
            ensure!(
                current.id == old.id && current.bytes == old.bytes,
                "Session changed during replacement"
            );
            old.exfat = current.exfat;
        }
        Ok(result.map_err(|e| e.error)?)
    }

    #[allow(clippy::too_many_arguments)]
    fn stage(
        &mut self,
        owner: &Portable,
        generation: u64,
        path: &Path,
        raw: &[u8],
        backup: bool,
        evidence: Option<&Snapshot>,
        step: &mut impl FnMut(Step, &mut Self) -> io::Result<()>,
    ) -> Result<Option<Snapshot>> {
        self.check(owner)?;
        let mut tmp = tempfile::Builder::new()
            .disable_cleanup(true)
            .tempfile_in(path.parent().unwrap())?;
        let id = identity(tmp.as_file())?;
        let staging = tmp.path().to_owned();
        // Keep this object alive through cleanup, including failed persist.
        let pin = tmp.as_file().try_clone()?;
        let attempt = (|| -> Result<Option<Snapshot>> {
            if !backup {
                step(Step::Created, self)?;
            }
            tmp.write_all(raw)?;
            if !backup {
                step(Step::Written, self)?;
            }
            tmp.as_file().sync_all()?;
            step(
                if backup {
                    Step::BackupSynced
                } else {
                    Step::Synced
                },
                self,
            )?;
            self.check_owner(owner)?;
            let stage = snapshot(&staging)?.context("Missing session stage")?;
            ensure!(
                identity(&pin)? == id && stage.id == id && stage.bytes == raw,
                "Session stage changed"
            );
            if let Some(expected) = evidence {
                expected.check_live()?;
                let current = snapshot(&path.with_file_name(self.backup))?
                    .context("Missing session backup")?;
                ensure!(
                    expected.id == current.id && expected.bytes == current.bytes,
                    "Session backup changed"
                );
            }
            self.check(owner)?;
            if self.generation != generation {
                return Ok(None);
            }
            // No dispatch between this guard and replacement. The portable
            // lease cannot exclude a foreign writer racing that last step.
            let file = if backup || self.baseline.is_none() {
                tmp.persist_noclobber(path).map_err(|e| e.error)?
            } else {
                self.replace_session(owner, path, tmp)?
            };
            drop(file);
            step(
                if backup {
                    Step::BackupPublished
                } else {
                    Step::Published
                },
                self,
            )?;
            self.check_owner(owner)?;
            let saved = snapshot(path)?.context("Cannot confirm session replacement")?;
            ensure!(
                crate::note_move::installed(id, &pin, saved.id)? && saved.bytes == raw,
                "Session changed after publication"
            );
            Ok(Some(saved))
        })();
        if !matches!(attempt, Ok(Some(_))) {
            // The profile or a temp name may now belong to somebody else.
            // Never let an unconditional tempfile destructor follow it.
            let cleanup = (|| -> Result<()> {
                self.check_owner(owner)?;
                ensure!(
                    identity(&pin)? == id && identity(&open(&staging, false, false)?)? == id,
                    "Foreign stage"
                );
                fs::remove_file(&staging)?;
                Ok(())
            })();
            if cleanup.is_err() {
                anyhow::bail!("Cannot verify workspace publication or cleanup");
            }
        }
        attempt
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod explorer_tests;

#[cfg(test)]
mod caret_tests;

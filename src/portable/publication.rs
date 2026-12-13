//! One session owner on the workspace event loop. Offers never start a second
//! writer. The existing workspace tick polls the current deadline, so there is
//! no queue of timers, tasks, or callbacks holding old vaults alive.
use super::{Portable, plain};
use crate::{config::Session, note_move::identity};
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    time::{Duration, Instant},
};

#[cfg(unix)]
type Id = (u64, u64);
#[cfg(windows)]
type Id = (u64, [u8; 16]);

// Keep original bytes as well as identity. Never keep session.json open
// across replacement on Windows, even with delete sharing.
struct Snapshot {
    id: Id,
    bytes: Vec<u8>,
    #[cfg(unix)]
    _pin: File, // an unlinked inode must not be recycled during the comparison
}

fn open(path: &Path, directory: bool, read_data: bool) -> Result<File> {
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
        "Changed session path type"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(directory || meta.nlink() == 1, "Hard-linked session path");
    }
    #[cfg(windows)]
    {
        use std::os::windows::{fs::MetadataExt, io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::*;
        ensure!(
            meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
            "Redirected session path"
        );
        if !directory {
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
                return Err(io::Error::last_os_error().into());
            }
            ensure!(info.nNumberOfLinks == 1, "Hard-linked session path");
        }
    }
    Ok(f)
}

fn snapshot(path: &Path) -> Result<Option<Snapshot>> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    let mut file = open(path, false, true)?;
    let id = identity(&file)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    ensure!(
        identity(&open(path, false, false)?)? == id,
        "Session changed during read"
    );
    Ok(Some(Snapshot {
        id,
        bytes,
        #[cfg(unix)]
        _pin: file,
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
    Created,
    Written,
    Synced,
    Published,
}

const DELAYS_MS: [u64; 5] = [250, 500, 1000, 2000, 4000];
const EPISODE: Duration = Duration::from_secs(10);

pub struct Publisher {
    root: File,
    profile: File,
    baseline: Option<Snapshot>,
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
        let session = match &this.baseline {
            None => Session::default(),
            Some(old) => {
                // Keep legacy omissions, but do not silently drop fields from
                // a newer or foreign format during the first publication.
                let session: Session = serde_json::from_slice(&old.bytes)?;
                let input: serde_json::Map<String, serde_json::Value> =
                    serde_json::from_slice(&old.bytes)?;
                let known = serde_json::to_value(&session)?;
                ensure!(
                    input.keys().all(|k| known.get(k).is_some()),
                    "Unknown session fields"
                );
                session
            }
        };
        Ok((session, this))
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

    fn check(&self, owner: &Portable) -> Result<()> {
        self.check_owner(owner)?;
        let current = snapshot(&owner.session_path())?;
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
        let bytes = serde_json::to_vec_pretty(session);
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
        let mut tmp = tempfile::Builder::new()
            .disable_cleanup(true)
            .tempfile_in(path.parent().unwrap())?;
        let id = identity(tmp.as_file())?;
        let staging = tmp.path().to_owned();
        // Keep this object alive through cleanup, including failed persist.
        let _pin = tmp.as_file().try_clone()?;
        let attempt = (|| -> Result<Option<Snapshot>> {
            step(Step::Created, self)?;
            tmp.write_all(raw)?;
            step(Step::Written, self)?;
            tmp.as_file().sync_all()?;
            step(Step::Synced, self)?;
            self.check_owner(owner)?;
            let stage = snapshot(&staging)?.context("Missing session stage")?;
            ensure!(
                stage.id == id && stage.bytes == raw,
                "Session stage changed"
            );
            self.check(owner)?;
            if self.generation != generation {
                return Ok(None);
            }
            // No dispatch between this guard and replacement. The portable
            // lease cannot exclude a foreign writer racing that last step.
            let file = if self.baseline.is_none() {
                tmp.persist_noclobber(&path)
            } else {
                tmp.persist(&path)
            }
            .map_err(|e| e.error)?;
            drop(file);
            step(Step::Published, self)?;
            self.check_owner(owner)?;
            let saved = snapshot(&path)?.context("Cannot confirm session replacement")?;
            ensure!(
                saved.id == id && saved.bytes == raw,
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
                    identity(&open(&staging, false, false)?)? == id,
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

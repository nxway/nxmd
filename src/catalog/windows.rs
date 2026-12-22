//! One kernel subtree subscription for the lifetime of a catalog slot.
//!
//! notify 8.2.2 ignores zero-byte ReadDirectoryChangesW completions. With
//! a shared buffer these would silently lose changes throughout the vault.
//! Report them as rescans and retire the actual last request before reuse.
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    io,
    os::windows::{
        ffi::OsStringExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr,
    sync::{Arc, mpsc},
    thread,
};
use windows_sys::Win32::{
    Foundation::{ERROR_IO_PENDING, ERROR_NOTIFY_ENUM_DIR, WAIT_OBJECT_0},
    Storage::FileSystem::*,
    System::{
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        Threading::{
            CreateEventW, INFINITE, ResetEvent, SetEvent, WaitForMultipleObjects,
            WaitForSingleObject,
        },
    },
};

pub(super) struct Watch {
    stop: Arc<OwnedHandle>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        // This runs on the retiring catalog worker, never the UI thread.
        unsafe { SetEvent(self.stop.as_raw_handle()) };
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn directory(root: &Path) -> io::Result<File> {
    let dir = OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE)
        .custom_flags(
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED | FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .open(root)?;
    let meta = dir.metadata()?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Expected an ordinary vault directory"));
    }
    Ok(dir)
}

fn manual_event() -> io::Result<OwnedHandle> {
    let raw = unsafe { CreateEventW(ptr::null(), 1, 0, ptr::null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}

pub(super) fn watch(
    root: &Path,
    mut emit: impl FnMut(notify::Result<notify::Event>) + Send + 'static,
) -> io::Result<Watch> {
    let dir = directory(root)?;
    let stop = Arc::new(manual_event()?);
    let complete = manual_event()?;
    let signal = stop.clone();
    let root = root.to_owned();
    let (armed, ready) = mpsc::sync_channel(1);
    let worker = thread::Builder::new()
        .name("vault-watch".into())
        .spawn(move || {
            if let Err(e) = listen(&dir, &signal, &complete, &root, armed, &mut emit) {
                emit(Err(notify::Error::io(e)));
            }
        })?;
    let guard = Watch {
        stop,
        worker: Some(worker),
    };
    // Arm before the initial enumeration, closing the scan-to-watch gap.
    ready
        .recv()
        .map_err(|_| io::Error::other("Could not start vault watch"))?;
    Ok(guard)
}

fn listen(
    dir: &File,
    stop: &OwnedHandle,
    complete: &OwnedHandle,
    root: &Path,
    armed: mpsc::SyncSender<()>,
    emit: &mut impl FnMut(notify::Result<notify::Event>),
) -> io::Result<()> {
    let handles = [stop.as_raw_handle(), complete.as_raw_handle()];
    let directory = dir.as_raw_handle();
    let mut armed = Some(armed);
    // DWORD aligned, within the 64 KiB Windows network directory limit.
    let mut buffer = [0u32; 16384];
    let filter = FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_DIR_NAME
        | FILE_NOTIFY_CHANGE_ATTRIBUTES
        | FILE_NOTIFY_CHANGE_SIZE
        | FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_CREATION
        | FILE_NOTIFY_CHANGE_SECURITY;
    loop {
        // A metadata query on a duplicate handle can clear the file object's
        // signal between completion and our wait. Wait on this request's
        // event. Reset it only after draining the previous request.
        if unsafe { ResetEvent(handles[1]) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut operation = OVERLAPPED {
            hEvent: handles[1],
            ..Default::default()
        };
        let op = &raw mut operation;
        let size = size_of_val(&buffer);
        let mut used = 0;
        unsafe {
            if ReadDirectoryChangesW(
                directory,
                buffer.as_mut_ptr().cast(),
                size as u32,
                1,
                filter,
                ptr::null_mut(),
                op,
                None,
            ) == 0
            {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                    return Err(error);
                }
            }
            if let Some(ready) = armed.take() {
                let _ = ready.send(());
            }
            let wait = WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE);
            if wait != WAIT_OBJECT_0 + 1 {
                let error = io::Error::last_os_error();
                // Cancellation can race successful completion. In either
                // case drain before releasing OVERLAPPED, buffer or handle.
                CancelIoEx(directory, op);
                GetOverlappedResult(directory, op, &mut used, 1);
                return if wait == WAIT_OBJECT_0 {
                    Ok(())
                } else {
                    Err(error)
                };
            }
            if GetOverlappedResult(directory, op, &mut used, 1) == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_NOTIFY_ENUM_DIR as i32) {
                    return Err(error);
                }
                used = 0;
            }
        }
        let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size) };
        let rescan = || notify::Event::default().set_flag(notify::event::Flag::Rescan);
        let mut tail = bytes.get(..used as usize).unwrap_or_default();
        loop {
            let Some((name, rest)) = super::record(tail) else {
                emit(Ok(rescan()));
                // A broken provider can complete immediately and repeatedly
                // without data. Wait one debounce period before rearming.
                if unsafe { WaitForSingleObject(handles[0], 150) } == WAIT_OBJECT_0 {
                    return Ok(());
                }
                break;
            };
            let name: Vec<_> = name
                .chunks_exact(2)
                .map(|w| u16::from_le_bytes([w[0], w[1]]))
                .collect();
            let relative = PathBuf::from(OsString::from_wide(&name));
            emit(Ok(notify::Event::default().add_path(root.join(relative))));
            if rest.is_empty() {
                break;
            }
            tail = rest;
        }
    }
}

#[test]
fn metadata_inspection_between_completion_and_wait_keeps_notifications() {
    use std::{
        fs,
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let dir = directory(root).unwrap();
    let duplicate = dir.try_clone().unwrap();
    let stop = manual_event().unwrap();
    let complete = manual_event().unwrap();
    let (armed, release) = mpsc::sync_channel(0);
    let (tx, rx) = mpsc::channel();
    let limit = Duration::from_secs(8);
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            listen(&dir, &stop, &complete, root, armed, &mut |event| {
                let _ = tx.send(event);
            })
        });
        // The zero-capacity send holds the worker after issue and before
        // its first wait. Drive a real completion, even on a slow scheduler.
        let deadline = Instant::now() + limit;
        let first = root.join("first.md");
        let later = root.join("later.md");
        let test = || -> io::Result<()> {
            loop {
                fs::write(&first, b"one")?;
                if unsafe { WaitForSingleObject(complete.as_raw_handle(), 25) } == WAIT_OBJECT_0 {
                    break;
                }
                if Instant::now() >= deadline {
                    return Err(io::Error::other("no notification completion"));
                }
            }
            duplicate.metadata()?;
            if unsafe { WaitForSingleObject(complete.as_raw_handle(), 0) } != WAIT_OBJECT_0 {
                return Err(io::Error::other("inspection cleared completion"));
            }
            release.recv_timeout(limit).map_err(io::Error::other)?;
            for target in [&first, &later] {
                if target == &later {
                    fs::write(&later, b"two")?;
                }
                loop {
                    let event = rx
                        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                        .map_err(io::Error::other)?
                        .map_err(io::Error::other)?;
                    if event.paths.contains(target) {
                        break;
                    }
                }
            }
            Ok(())
        };
        let observed = test();
        drop(release);
        unsafe { SetEvent(stop.as_raw_handle()) };
        worker.join().unwrap().unwrap();
        observed.unwrap();
    });
}

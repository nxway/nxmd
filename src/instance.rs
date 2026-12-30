//! Single-file Windows activation. The installation lock is still authoritative.
//! One local message pipe, no additional thread, file, registry entry or command
//! channel. Only the launching process waits, and it never resends a path.
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    io::{self, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_FILE_NOT_FOUND, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
        ERROR_PIPE_LISTENING, HANDLE, INVALID_HANDLE_VALUE, STILL_ACTIVE,
    },
    Security::{
        EqualSid, GetTokenInformation, SID_AND_ATTRIBUTES, TOKEN_INFORMATION_CLASS, TOKEN_QUERY,
        TokenIntegrityLevel, TokenSessionId, TokenUser,
    },
    Storage::FileSystem::{
        FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
            GetNamedPipeServerProcessId, PIPE_NOWAIT, PIPE_READMODE_MESSAGE,
            PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_MESSAGE, SetNamedPipeHandleState,
        },
        Threading::{
            GetCurrentProcess, GetExitCodeProcess, OpenProcess, OpenProcessToken,
            PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        },
    },
    UI::WindowsAndMessaging::AllowSetForegroundWindow,
};

const LIMIT: usize = 32767 * 2; // One counted Windows path in UTF-16LE.
const MODE: u32 = PIPE_READMODE_MESSAGE | PIPE_NOWAIT;
const TIMEOUT: Duration = Duration::from_secs(8);

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

// Preserve ERROR_NO_DATA (a connected, empty pipe in PIPE_NOWAIT mode)
// separately from a broken or disconnected endpoint. Neither case waits.
fn receive(pipe: &File, data: &mut [u8]) -> io::Result<usize> {
    let mut read = 0;
    check(unsafe {
        ReadFile(
            pipe.as_raw_handle(),
            data.as_mut_ptr(),
            data.len() as u32,
            &mut read,
            null_mut(),
        )
    })?;
    Ok(read as usize)
}

fn image(process: HANDLE) -> Result<Vec<u16>> {
    let mut name = vec![0; 32768];
    let mut size = name.len() as u32;
    check(unsafe { QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut size) })?;
    name.truncate(size as usize);
    Ok(name)
}

fn endpoint() -> Result<String> {
    let name = image(unsafe { GetCurrentProcess() })?;
    let key = Sha256::digest(
        name.into_iter()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    Ok(format!(r"\\.\pipe\nxmd.open-v1.{key:x}"))
}

fn token(process: HANDLE) -> Result<OwnedHandle> {
    let mut t = null_mut();
    check(unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut t) })?;
    Ok(unsafe { OwnedHandle::from_raw_handle(t) })
}

fn token_info(
    t: &OwnedHandle,
    kind: TOKEN_INFORMATION_CLASS,
    data: &mut [usize; 32],
) -> Result<()> {
    let mut used = 0;
    check(unsafe {
        GetTokenInformation(
            t.as_raw_handle(),
            kind,
            data.as_mut_ptr().cast(),
            std::mem::size_of_val(data) as u32,
            &mut used,
        )
    })?;
    Ok(())
}

// The endpoint name is for routing, never authentication. Verify both ends of
// the connection. In particular, never disclose the requested path to a squatter.
fn verify_peer(pid: u32) -> Result<()> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    let peer = unsafe { OwnedHandle::from_raw_handle(handle) };
    let us = unsafe { GetCurrentProcess() };
    ensure!(
        image(us)? == image(peer.as_raw_handle())?,
        "Different NXMD installation"
    );
    let ours = token(us)?;
    let theirs = token(peer.as_raw_handle())?;
    let (mut a, mut b) = ([0usize; 32], [0usize; 32]);
    token_info(&ours, TokenSessionId, &mut a)?;
    token_info(&theirs, TokenSessionId, &mut b)?;
    ensure!(a == b, "Different Windows session");
    for kind in [TokenUser, TokenIntegrityLevel] {
        token_info(&ours, kind, &mut a)?;
        token_info(&theirs, kind, &mut b)?;
        // TOKEN_USER and TOKEN_MANDATORY_LABEL each start with a
        // SID_AND_ATTRIBUTES whose SID points into the same aligned buffer.
        let same = unsafe {
            EqualSid(
                (*a.as_ptr().cast::<SID_AND_ATTRIBUTES>()).Sid,
                (*b.as_ptr().cast::<SID_AND_ATTRIBUTES>()).Sid,
            )
        };
        ensure!(same != 0, "Different Windows user or integrity level");
    }
    let mut code = 0;
    check(unsafe { GetExitCodeProcess(peer.as_raw_handle(), &mut code) })?;
    ensure!(code == STILL_ACTIVE as u32, "Peer exited");
    Ok(())
}

fn file_request(path: &Path) -> bool {
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        && path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("md"))
        && !path.components().any(|c| matches!(c, Component::ParentDir))
        && !path
            .as_os_str()
            .encode_wide()
            .skip(2)
            .any(|u| u == 0 || u == b':' as u16)
}

fn decode(data: &[u8]) -> Option<PathBuf> {
    let (words, tail) = data.as_chunks::<2>();
    if data.len() > LIMIT || !tail.is_empty() {
        return None;
    }
    let wide: Vec<_> = words.iter().copied().map(u16::from_le_bytes).collect();
    let path = PathBuf::from(OsString::from_wide(&wide));
    file_request(&path).then_some(path)
}

pub fn forward(path: &Path) -> Result<()> {
    ensure!(
        file_request(path),
        "Expected an absolute local Markdown path"
    );
    let bytes: Vec<_> = path
        .as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect();
    ensure!(bytes.len() <= LIMIT, "Path too long");
    let name = endpoint()?;
    let deadline = Instant::now() + TIMEOUT;
    let mut pipe = loop {
        match OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .security_qos_flags(SECURITY_IDENTIFICATION)
            .open(&name)
        {
            Ok(f) => break f,
            Err(e)
                if matches!(
                    e.raw_os_error().map(|n| n as u32),
                    Some(ERROR_PIPE_BUSY | ERROR_FILE_NOT_FOUND)
                ) && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(e).context("Cannot contact this installation's running NXMD"),
        }
    };
    let h = pipe.as_raw_handle();
    let mut pid = 0;
    check(unsafe { GetNamedPipeServerProcessId(h, &mut pid) })?;
    verify_peer(pid)?;
    check(unsafe { SetNamedPipeHandleState(h, &MODE, null(), null()) })?;
    unsafe { AllowSetForegroundWindow(pid) };
    // Message mode sends the entire request in a single non-blocking write.
    ensure!(
        pipe.write(&bytes)? == bytes.len(),
        "Could not send file to NXMD"
    );
    let mut reply = [0];
    loop {
        match receive(&pipe, &mut reply) {
            Ok(1) if reply[0] == 1 => return Ok(()),
            Ok(1) => bail!("NXMD refused the file. Check the running window."),
            Err(e)
                if e.raw_os_error() == Some(ERROR_NO_DATA as i32) && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => bail!("No confirmation from NXMD. Check the running window before retrying."),
        }
    }
}

enum State {
    Listening,
    Receiving(Instant),
    Draining(Instant),
}

pub struct Receiver {
    pipe: File,
    state: State,
}

pub struct Request<'a> {
    pub path: PathBuf,
    owner: &'a mut Receiver,
}

impl Request<'_> {
    pub fn finish(self, accepted: bool) {
        if !matches!(self.owner.pipe.write(&[accepted as u8]), Ok(1)) {
            self.owner.disconnect();
        }
    }
}

impl Receiver {
    pub fn bind() -> Result<Self> {
        let name: Vec<_> = endpoint()?.encode_utf16().chain([0]).collect();
        let h = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                MODE | PIPE_TYPE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                16,
                LIMIT as u32,
                0,
                null(),
            )
        };
        if h == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error().into());
        }
        Ok(Self {
            pipe: unsafe { File::from_raw_handle(h) },
            state: State::Listening,
        })
    }

    fn disconnect(&mut self) {
        unsafe { DisconnectNamedPipe(self.pipe.as_raw_handle()) };
        self.state = State::Listening;
    }

    pub fn poll(&mut self) -> Option<Request<'_>> {
        let h = self.pipe.as_raw_handle();
        match self.state {
            State::Listening => {
                // In non-blocking mode success means listening. A client
                // already connected to the single instance gives PIPE_CONNECTED.
                if unsafe { ConnectNamedPipe(h, null_mut()) } != 0 {
                    return None;
                }
                match io::Error::last_os_error().raw_os_error().map(|n| n as u32) {
                    Some(ERROR_PIPE_LISTENING) => return None,
                    Some(ERROR_PIPE_CONNECTED) => self.state = State::Receiving(Instant::now()),
                    _ => {
                        self.disconnect();
                        return None;
                    }
                }
            }
            State::Receiving(at) if at.elapsed() < TIMEOUT => {}
            State::Draining(at) if at.elapsed() < TIMEOUT => {
                // Disconnecting early would discard the reply. The client
                // closes after reading it. Never flush/wait on the UI thread.
                if let Err(e) = receive(&self.pipe, &mut [0])
                    && e.raw_os_error() == Some(ERROR_NO_DATA as i32)
                {
                    return None;
                }
                self.disconnect();
                return None;
            }
            _ => {
                self.disconnect();
                return None;
            }
        }
        let mut bytes = vec![0; LIMIT];
        let mut pid = 0;
        let path = match receive(&self.pipe, &mut bytes) {
            Ok(n)
                if unsafe { GetNamedPipeClientProcessId(h, &mut pid) } != 0
                    && verify_peer(pid).is_ok() =>
            {
                decode(&bytes[..n])
            }
            Err(e) if e.raw_os_error() == Some(ERROR_NO_DATA as i32) => return None,
            _ => None,
        };
        if let Some(path) = path {
            self.state = State::Draining(Instant::now());
            Some(Request { path, owner: self })
        } else {
            self.disconnect();
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn only_a_counted_local_markdown_path_can_be_forwarded() {
        for s in [
            "--upgrade-session",
            "readme.md",
            r"C:relative.md",
            r"C:\no.md.exe",
            r"\\server\share\note.md",
            r"\\?\C:\note.md",
            r"C:\one\..\two.md",
            r"C:\allowed.md:stream.md",
            "C:\\two\0files.md",
        ] {
            let bytes: Vec<_> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
            assert!(decode(&bytes).is_none(), "{s:?}");
        }
        let mut bytes: Vec<_> = r"C:\資料\日誌 🐳.MD"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode(&bytes).unwrap(), Path::new(r"C:\資料\日誌 🐳.MD"));
        bytes.pop();
        assert!(decode(&bytes).is_none());
        assert!(decode(&vec![0; LIMIT + 2]).is_none());
    }

    #[test]
    fn single_owner_concurrent_clients_and_unambiguous_replies() {
        let mut owner = Receiver::bind().unwrap();
        assert!(Receiver::bind().is_err());
        assert!(owner.poll().is_none());
        let clients = ["C:\\α.md", "C:\\β.md", "C:\\γ.md"].map(|s| {
            thread::spawn(move || {
                let r = forward(Path::new(s));
                if s.contains('β') {
                    assert!(r.unwrap_err().to_string().contains("refused"));
                } else {
                    r.unwrap();
                }
            })
        });
        let mut seen = std::collections::HashSet::new();
        let limit = Instant::now() + TIMEOUT;
        while clients.iter().any(|t| !t.is_finished()) && Instant::now() < limit {
            if let Some(q) = owner.poll() {
                assert!(seen.insert(q.path.clone()));
                let accept = !q.path.to_string_lossy().contains('β');
                q.finish(accept);
            }
            thread::sleep(Duration::from_millis(10));
        }
        for thread in clients {
            thread.join().unwrap();
        }
        assert_eq!(seen.len(), 3);
        drop(owner);
        Receiver::bind().unwrap();
    }
}

//! Windows file identities. exFAT exposes a directory entry number, which
//! can change on rename. Never equate it with a persistent NTFS file ID.
use anyhow::{Context, Result, ensure};
use std::{fs::File, io, os::windows::io::AsRawHandle, ptr::null_mut};
use windows_sys::Win32::{Foundation::ERROR_INVALID_PARAMETER, Storage::FileSystem::*};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Id {
    Native(u64, [u8; 16]),
    ExFat {
        serial: u32,
        entry: u64,
        created: u64,
    },
}

impl Id {
    pub(crate) fn bytes(self) -> Vec<u8> {
        match self {
            // Preserve all existing Explorer, caret and viewport fingerprints.
            Self::Native(volume, id) => [volume.to_le_bytes().as_slice(), &id].concat(),
            Self::ExFat {
                serial,
                entry,
                created,
            } => [
                b"nxmd:exfat:1".as_slice(),
                &serial.to_le_bytes(),
                &entry.to_le_bytes(),
                &created.to_le_bytes(),
            ]
            .concat(),
        }
    }

    /// Metadata-only, with read/write/delete sharing. Retain the object,
    /// not a stale directory entry that another object might acquire.
    pub(crate) fn witness(self, path: &std::path::Path) -> Result<Option<File>> {
        if !self.is_exfat() {
            return Ok(None);
        }
        let live = crate::portable::publication::open(path, false, false)?;
        ensure!(identity(&live)? == self, "File replaced");
        Ok(Some(live))
    }

    pub(crate) fn is_exfat(self) -> bool {
        matches!(self, Self::ExFat { .. })
    }
}

pub(crate) fn identity(file: &File) -> Result<Id> {
    let h = file.as_raw_handle();
    let mut id = FILE_ID_INFO::default();
    // SAFETY: all queries borrow this same live handle. Each output buffer
    // has the exact structure size or WCHAR capacity passed to Windows.
    if unsafe {
        GetFileInformationByHandleEx(
            h,
            FileIdInfo,
            (&raw mut id).cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    } != 0
    {
        return Ok(Id::Native(id.VolumeSerialNumber, id.FileId.Identifier));
    }
    let error = io::Error::last_os_error();
    // Only the observed unsupported information class on local exFAT.
    // In particular, access errors and unavailable devices must propagate.
    if error.raw_os_error() != Some(ERROR_INVALID_PARAMETER as i32) {
        return Err(error).context("Cannot verify file identity");
    }
    let mut fs = [0u16; 32];
    let mut serial = 0;
    let mut volume = [0u16; 260];
    if unsafe {
        GetVolumeInformationByHandleW(
            h, null_mut(), 0, &mut serial, null_mut(), null_mut(),
            fs.as_mut_ptr(), fs.len() as u32,
        )
    } == 0
        || !fs.iter().copied().take_while(|&n| n != 0).eq("exFAT".encode_utf16())
        // A volume GUID name is not available on a network share. A return
        // larger than the buffer is the required length. No path is consumed.
        || unsafe {
            GetFinalPathNameByHandleW(h, volume.as_mut_ptr(), volume.len() as u32, VOLUME_NAME_GUID)
        } == 0
    {
        return Err(error).context("Cannot verify identity on this filesystem");
    }
    let mut legacy = BY_HANDLE_FILE_INFORMATION::default();
    let mut standard = FILE_STANDARD_INFO::default();
    if unsafe { GetFileInformationByHandle(h, &mut legacy) } == 0
        || unsafe {
            GetFileInformationByHandleEx(
                h,
                FileStandardInfo,
                (&raw mut standard).cast(),
                size_of::<FILE_STANDARD_INFO>() as u32,
            )
        } == 0
    {
        return Err(io::Error::last_os_error()).context("Cannot verify exFAT identity");
    }
    let entry = (u64::from(legacy.nFileIndexHigh) << 32) | u64::from(legacy.nFileIndexLow);
    let stamp = legacy.ftCreationTime;
    let created = (u64::from(stamp.dwHighDateTime) << 32) | u64::from(stamp.dwLowDateTime);
    ensure!(
        serial == legacy.dwVolumeSerialNumber
            && entry != 0
            && created != 0
            && !standard.DeletePending
            && legacy.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT == 0,
        "Missing or unsafe exFAT identity"
    );
    Ok(Id::ExFat {
        serial,
        entry,
        created,
    })
}

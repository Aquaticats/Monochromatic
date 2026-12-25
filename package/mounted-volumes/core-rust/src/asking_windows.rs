//! What:
//!     The real answers of Windows,
//!     through the calls of its libraries.
//!     `unsafe` marks a call into C,
//!     where the compiler cannot check the pointers.
//! Why:
//!     No program is started,
//!     and names come as the 16-bit text Windows stores.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A native addon; Node has no such calls.
//! ```

/// The kinds of `a_mounted_volume.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type WindowsMountKind } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::WindowsMountKind;
/// The trait this file answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type VolumeInformation, type WindowsQuestions } from './windows_volumes.ts';
/// ```
use crate::windows_volumes::{
    VolumeInformation,
    WindowsQuestions,
};
/// What:
///     `OsString` is owned operating-system text.
/// Why:
///     The answers are Windows names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// What:
///     `io::Error` holds the error number a call left.
/// Why:
///     A failed call is reported with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     The traits that turn operating-system text into 16-bit units and back.
/// Why:
///     Windows takes and returns such units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A JS string is such units already.
/// ```
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};
/// What:
///     The call behind a mapped drive letter.
/// Why:
///     It names the share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use windows_sys::Win32::NetworkManagement::WNet::WNetGetConnectionW;
/// What:
///     The calls that list volumes,
///     their mount paths and what they say.
/// Why:
///     Each is one method of the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use windows_sys::Win32::Storage::FileSystem::{
    FindFirstVolumeW,
    FindNextVolumeW,
    FindVolumeClose,
    GetDriveTypeW,
    GetLogicalDrives,
    GetVolumeInformationW,
    GetVolumePathNamesForVolumeNameW,
    QueryDosDeviceW,
};

/// Room for a path in 16-bit units,
/// the longest Windows allows.
const LONGEST: usize = 32_768;

/// `DRIVE_REMOTE` of `fileapi.h`,
/// a network drive.
const DRIVE_REMOTE: u32 = 4;

/// `FILE_READ_ONLY_VOLUME` of `winnt.h`.
const READ_ONLY_VOLUME: u32 = 0x0008_0000;

/// Text with the ending zero a C call expects.
/// `encode_wide` gives the 16-bit units and `chain` appends one more.
fn with_zero(text: &OsString) -> Vec<u16> {
    return text.encode_wide().chain([0]).collect();
}

/// The text up to the first zero unit.
/// `&[u16]` borrows a run of 16-bit numbers.
fn up_to_zero(units: &[u16]) -> OsString {
    let end: usize = units
        .iter()
        .position(|&unit| return unit == 0)
        .unwrap_or(units.len());
    return OsString::from_wide(&units[..end]);
}

/// A buffer length as the 32-bit number the calls take.
fn length(buffer: &[u16]) -> u32 {
    // Every buffer here has `LONGEST` units or fewer, which fits.
    return buffer.len() as u32;
}

/// The answers of the computer the program runs on.
/// A struct without fields only carries methods.
pub(crate) struct ThisWindows;

/// One method for each question of the trait.
impl WindowsQuestions for ThisWindows {
    /// The letters in use.
    fn drive_letters(&self) -> u32 {
        // SAFETY: the call takes no pointer.
        return unsafe { GetLogicalDrives() };
    }

    /// Walks the list Windows keeps:
    /// a first call opens it,
    /// the next ones step,
    /// the last closes it.
    fn volume_names(&self) -> io::Result<Vec<OsString>> {
        let mut name: Vec<u16> = vec![0; LONGEST];
        // SAFETY: `name` holds as many units as said.
        let search = unsafe { FindFirstVolumeW(name.as_mut_ptr(), length(&name)) };
        // `-1` is `INVALID_HANDLE_VALUE`.
        if search as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        let mut names: Vec<OsString> = Vec::new();
        loop {
            names.push(up_to_zero(&name));
            // SAFETY: `search` is the open search and `name` holds as many units as said.
            if unsafe { FindNextVolumeW(search, name.as_mut_ptr(), length(&name)) } == 0 {
                break;
            }
        }
        // SAFETY: `search` was opened above and is closed once.
        unsafe { FindVolumeClose(search) };
        return Ok(names);
    }

    /// The paths come as one buffer of zero-ended texts,
    /// ended by an empty one.
    fn mount_paths(
        &self,
        volume: &OsString,
    ) -> io::Result<Vec<OsString>> {
        let name: Vec<u16> = with_zero(volume);
        let mut paths: Vec<u16> = vec![0; LONGEST];
        let mut written: u32 = 0;
        // SAFETY: `name` ends in zero, `paths` holds as many units as said, `written` is one number.
        let done = unsafe {
            GetVolumePathNamesForVolumeNameW(
                name.as_ptr(),
                paths.as_mut_ptr(),
                length(&paths),
                &raw mut written,
            )
        };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        return Ok(paths
            .split(|&unit| return unit == 0)
            .take_while(|path| return !path.is_empty())
            .map(OsString::from_wide)
            .collect());
    }

    /// A network drive by its type,
    /// a `subst` one by what its letter stands for.
    fn kind_of_letter(
        &self,
        root: &OsString,
    ) -> WindowsMountKind {
        let path: Vec<u16> = with_zero(root);
        // SAFETY: `path` ends in zero.
        if unsafe { GetDriveTypeW(path.as_ptr()) } == DRIVE_REMOTE {
            return WindowsMountKind::Network;
        }
        // `subst` letters stand for `\??\C:\folder`, volumes for `\Device\...`.
        match self.letter_target(root) {
            Ok(target) if target.to_string_lossy().starts_with("\\??\\") => {
                return WindowsMountKind::Substituted;
            }
            _ => return WindowsMountKind::Other,
        }
    }

    /// The share of a network letter,
    /// or the folder of a `subst` letter.
    fn letter_target(
        &self,
        root: &OsString,
    ) -> io::Result<OsString> {
        // Both calls want `X:` without the backslash.
        let mut letter: Vec<u16> = root.encode_wide().take(2).chain([0]).collect();
        let mut target: Vec<u16> = vec![0; LONGEST];
        let mut size: u32 = length(&target);
        // SAFETY: `letter` ends in zero and `target` holds `size` units.
        let network =
            unsafe { WNetGetConnectionW(letter.as_mut_ptr(), target.as_mut_ptr(), &raw mut size) };
        // Zero is `NO_ERROR`.
        if network == 0 {
            return Ok(up_to_zero(&target));
        }
        // SAFETY: as above, with the length of `target`.
        let count =
            unsafe { QueryDosDeviceW(letter.as_ptr(), target.as_mut_ptr(), length(&target)) };
        if count == 0 {
            return Err(io::Error::last_os_error());
        }
        return Ok(up_to_zero(&target));
    }

    /// Asks the volume itself.
    fn volume_information(
        &self,
        root: &OsString,
    ) -> io::Result<VolumeInformation> {
        let path: Vec<u16> = with_zero(root);
        let mut file_system: Vec<u16> = vec![0; LONGEST];
        let mut serial: u32 = 0;
        let mut flags: u32 = 0;
        // SAFETY: `path` ends in zero; the two numbers and the name buffer are ours;
        // null pointers say the label and the longest name are not wanted.
        let done = unsafe {
            GetVolumeInformationW(
                path.as_ptr(),
                std::ptr::null_mut(),
                0,
                &raw mut serial,
                std::ptr::null_mut(),
                &raw mut flags,
                file_system.as_mut_ptr(),
                length(&file_system),
            )
        };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        return Ok(VolumeInformation {
            file_system: up_to_zero(&file_system),
            serial,
            read_only: flags & READ_ONLY_VOLUME != 0,
        });
    }
}

/// Planted to show the Rust lint job reads Windows code;
/// reverted by the next commit.
pub(crate) fn planted_finding_for_windows(values: &[u8]) -> bool {
    return values.len() == 0;
}

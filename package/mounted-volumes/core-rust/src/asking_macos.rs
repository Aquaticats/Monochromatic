//! What:
//!     Calls `getfsstat`,
//!     the macOS call that lists mounts.
//!     `unsafe` marks a call into C,
//!     where the compiler cannot check the pointers.
//! Why:
//!     With `MNT_NOWAIT` the kernel answers from what it remembers
//!     and asks no file system,
//!     so a silent share cannot hold the list.
//!     It starts no program and gives names byte for byte,
//!     which the text `mount` prints does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A native addon; Node has no such call.
//! ```

/// The record and the conversion of `macos_mounts.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MacosRecord } from './macos_mounts.ts';
/// ```
use crate::macos_mounts::MacosRecord;
/// What:
///     `io::Error` holds the error number a system call left.
/// Why:
///     A failed call is reported with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;

/// Room for mounts that appear between the count and the read.
const SPARE_RECORDS: usize = 8;

/// The bytes of a fixed C text field up to its ending zero.
/// `c_char` is C's byte,
/// signed on some processors;
/// `as u8` keeps its bits.
fn text_of(field: &[libc::c_char]) -> Vec<u8> {
    return field
        .iter()
        .take_while(|&&character| return character != 0)
        .map(|&character| return character as u8)
        .collect();
}

/// The number of records that fit,
/// or the error.
/// A null buffer asks only for the count.
fn call(records: &mut [libc::statfs]) -> io::Result<usize> {
    // `size_of_val` is the byte length of the list; `c_int` is C's `int`, which the call takes.
    let bytes: libc::c_int =
        libc::c_int::try_from(size_of_val(records)).map_err(io::Error::other)?;
    let buffer: *mut libc::statfs = if records.is_empty() {
        std::ptr::null_mut()
    } else {
        records.as_mut_ptr()
    };
    // SAFETY: the buffer is null or holds exactly `bytes` bytes, and the kernel writes no more.
    let count: libc::c_int = unsafe { libc::getfsstat(buffer, bytes, libc::MNT_NOWAIT) };
    // A negative count means failure, which `try_from` refuses to make unsigned.
    return usize::try_from(count).map_err(|_| return io::Error::last_os_error());
}

/// What:
///     Every mount of this computer.
/// Why:
///     The list may grow between asking its length and reading it,
///     so a full buffer is asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function macosRecords(): MacosRecord[] // throws
/// ```
pub(crate) fn macos_records() -> io::Result<Vec<MacosRecord>> {
    let mut room: usize = call(&mut [])? + SPARE_RECORDS;
    loop {
        // SAFETY: `statfs` is a plain C struct of numbers and byte arrays, for which zeros are a value.
        let empty: libc::statfs = unsafe { std::mem::zeroed() };
        // `vec![value; n]` is `Array(n).fill(value)`.
        let mut records: Vec<libc::statfs> = vec![empty; room];
        let count: usize = call(&mut records)?;
        if count >= room {
            room *= 2;
            continue;
        }
        records.truncate(count);
        return Ok(records
            .iter()
            .map(|record| {
                return MacosRecord {
                    mounted_on: text_of(&record.f_mntonname),
                    mounted_from: text_of(&record.f_mntfromname),
                    file_system: text_of(&record.f_fstypename),
                    flags: record.f_flags,
                };
            })
            .collect());
    }
}

/// Planted to show the Rust lint job reads macOS code;
/// reverted by the next commit.
pub(crate) fn planted_finding_for_macos(values: &[u8]) -> bool {
    return values.len() == 0;
}

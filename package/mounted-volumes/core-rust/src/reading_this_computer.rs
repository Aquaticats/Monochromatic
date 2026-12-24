//! What:
//!     The one call most users want:
//!     the mounted volumes of the computer the program runs on.
//! Why:
//!     Each system is read in its own way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mountedVolumes(deadline: number): MountedVolume[]
//! ```

/// The record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::MountedVolume;
/// What:
///     `io` holds the file errors.
/// Why:
///     Reading the list can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     `Duration` is a length of time.
/// Why:
///     The caller says how long a volume may stay silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds.
/// ```
use std::time::Duration;

/// What:
///     Every mounted volume.
///     On Linux and macOS the kernel answers from memory and no volume is touched.
///     On Windows each volume is asked,
///     all at once,
///     for at most `deadline`;
///     one that stays silent is listed with `silence` set.
/// Why:
///     No program is started on any system.
///     Nothing is remembered between calls.
///
/// # Errors
///
/// When the list itself cannot be read,
/// or the operating system is none of the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountedVolumes(deadline: number): MountedVolume[] // throws
/// ```
#[cfg(target_os = "linux")]
pub fn mounted_volumes(_deadline: Duration) -> io::Result<Vec<MountedVolume>> {
    // Only Windows asks volumes, so there is nothing for the deadline to bound here:
    // the leading `_` of its name says it is not used.
    // `?` returns the read error; `&` lends the bytes to the parser.
    let table: Vec<u8> = std::fs::read("/proc/self/mountinfo")?;
    return crate::linux_mount_table::volumes_in_the_mount_table(&table);
}

/// The same call on macOS,
/// where the deadline has nothing to bound either.
#[cfg(target_os = "macos")]
pub fn mounted_volumes(_deadline: Duration) -> io::Result<Vec<MountedVolume>> {
    return Ok(crate::asking_macos::macos_records()?
        .into_iter()
        .map(crate::macos_mounts::volume_of_the_record)
        .collect());
}

/// The same call on Windows.
#[cfg(windows)]
pub fn mounted_volumes(deadline: Duration) -> io::Result<Vec<MountedVolume>> {
    // `Arc::new` wraps the questions so threads can share them.
    return crate::windows_volumes::windows_volumes(
        std::sync::Arc::new(crate::asking_windows::ThisWindows),
        deadline,
    );
}

/// Every other system has no list this crate can read.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn mounted_volumes(_deadline: Duration) -> io::Result<Vec<MountedVolume>> {
    return Err(io::Error::from(io::ErrorKind::Unsupported));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "reading_this_computer_tests.rs"]
mod tests;

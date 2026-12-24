//! What:
//!     Turns the records of macOS's `getfsstat` into mounted volumes.
//! Why:
//!     The call itself exists only on macOS;
//!     this part runs,
//!     and is tested,
//!     on any system.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function volumeOfTheRecord(record: MacosRecord): MountedVolume
//! ```

/// The record this file builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MacosMount, type MountedVolume, type SystemDetails } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::{
    MacosMount,
    MountedVolume,
    SystemDetails,
};
/// Bytes into operating-system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { osText } from './text_of_the_operating_system.ts';
/// ```
use crate::text_of_the_operating_system::os_text;
/// What:
///     `OsString` is owned operating-system text.
/// Why:
///     Option names are stored like every other system's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::ffi::OsString;
/// What:
///     `PathBuf` is an owned path.
/// Why:
///     The mount point is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// The `MNT_RDONLY` bit of `sys/mount.h`.
pub const READ_ONLY_FLAG: u32 = 0x0000_0001;

/// The bits of `sys/mount.h` and the words `mount` prints for them.
/// `&[(u32, &str)]` is a fixed list of pairs;
/// `0x...` is a number in hexadecimal.
pub const FLAG_NAMES: &[(u32, &str)] = &[
    (READ_ONLY_FLAG, "read-only"),
    (0x0000_0002, "synchronous"),
    (0x0000_0004, "noexec"),
    (0x0000_0008, "nosuid"),
    (0x0000_0010, "nodev"),
    (0x0000_1000, "local"),
    (0x0010_0000, "nobrowse"),
    (0x0040_0000, "automounted"),
    (0x0080_0000, "journaled"),
];

/// What `getfsstat` says about one mount,
/// with the text cut at its ending zero byte.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MacosRecord {
    /// `f_mntonname`,
    /// where it is mounted.
    pub mounted_on: Vec<u8>,
    /// `f_mntfromname`,
    /// what is mounted.
    pub mounted_from: Vec<u8>,
    /// `f_fstypename`.
    pub file_system: Vec<u8>,
    /// `f_flags`.
    pub flags: u32,
}

/// What:
///     One record as a mounted volume.
///     The record is taken over,
///     not borrowed,
///     so its bytes move without copying.
/// Why:
///     Callers see the same record as on the other systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeOfTheRecord(record: MacosRecord): MountedVolume
/// ```
pub fn volume_of_the_record(record: MacosRecord) -> MountedVolume {
    let mut options: Vec<OsString> = Vec::new();
    // `&(bit, name)` takes each pair apart.
    for &(bit, name) in FLAG_NAMES {
        // `&` between two numbers keeps the bits both have.
        if record.flags & bit != 0 {
            options.push(OsString::from(name));
        }
    }
    // `Some(...)` marks a value as present.
    return MountedVolume {
        mount_point: PathBuf::from(os_text(record.mounted_on)),
        source: os_text(record.mounted_from),
        file_system: Some(os_text(record.file_system)),
        options,
        read_only: Some(record.flags & READ_ONLY_FLAG != 0),
        details: SystemDetails::Macos(MacosMount {
            flags: record.flags,
        }),
        silence: None,
    };
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "macos_mounts_tests.rs"]
mod tests;

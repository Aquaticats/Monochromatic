//! What:
//!     The record of one mounted volume.
//! Why:
//!     All three operating systems answer with the same record,
//!     and keep what only they know in `SystemDetails`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountedVolume = { mountPoint: string; source: string; ... };
//! ```

/// What:
///     `OsString` is owned text in the operating system's own form:
///     any bytes on Linux and macOS,
///     any 16-bit units on Windows.
///     Its siblings are `String`,
///     which is always valid Unicode,
///     and `OsStr`,
///     which only borrows.
/// Why:
///     A folder or share name need not be valid Unicode and must come out unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `Buffer`; a TS `string` would replace what is not Unicode.
/// ```
use std::ffi::OsString;
/// What:
///     `PathBuf` is an owned path;
///     its sibling `Path` only borrows one.
/// Why:
///     The record outlives the text it was read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// One volume at one mount point.
/// A volume mounted at two places is two records.
///
/// `Option<T>` is a `T` (`Some`) or nothing (`None`),
/// like `T | undefined`.
/// `Vec<T>` is a growable list,
/// like `T[]`.
/// The `derive` line writes copying,
/// printing for developers and comparing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MountedVolume {
    /// Where the volume is mounted:
    /// a folder,
    /// or a drive such as `C:\` on Windows.
    pub mount_point: PathBuf,
    /// What is mounted:
    /// a device such as `/dev/sda1`,
    /// a share such as `//server/music`,
    /// a `\\?\Volume{...}\` name on Windows,
    /// or a word such as `tmpfs`.
    pub source: OsString,
    /// The kind of file system,
    /// such as `ext4`,
    /// `apfs` or `NTFS`.
    /// Nothing when the volume did not say,
    /// which only Windows can meet.
    pub file_system: Option<OsString>,
    /// The options of this mount,
    /// as the system names them.
    pub options: Vec<OsString>,
    /// Whether writing here is refused,
    /// and nothing when the volume did not say.
    pub read_only: Option<bool>,
    /// What only this operating system says.
    pub details: SystemDetails,
    /// Why the volume left a question open,
    /// such as a missed deadline.
    pub silence: Option<String>,
}

/// What only one operating system says about a mount.
/// An `enum` with data is a tagged union:
/// a value is exactly one of the three.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SystemDetails {
    /// A line of `/proc/self/mountinfo`.
    Linux(
        /// The Linux fields.
        LinuxMount,
    ),
    /// A record of `getfsstat`.
    Macos(
        /// The macOS fields.
        MacosMount,
    ),
    /// A volume or drive letter of Windows.
    Windows(
        /// The Windows fields.
        WindowsMount,
    ),
}

/// The fields of a Linux mount that the other systems have no like of.
/// `u32` and `u64` are unsigned whole numbers of 32 and 64 bits,
/// the widths the kernel uses.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinuxMount {
    /// The number of this mount.
    pub mount_id: u64,
    /// The number of the mount this one stands in.
    pub parent_id: u64,
    /// The first half of the device number,
    /// as in `8:1`.
    pub device_major: u32,
    /// The second half of the device number.
    pub device_minor: u32,
    /// The folder inside the file system that stands at the mount point.
    /// `/` for a whole file system,
    /// something else for a bind mount or a subvolume.
    pub root: PathBuf,
    /// The options of the file system itself,
    /// shared by all its mounts.
    pub super_options: Vec<OsString>,
}

/// The fields of a macOS mount.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MacosMount {
    /// The `f_flags` bits,
    /// the `MNT_*` constants of `sys/mount.h`.
    pub flags: u32,
}

/// The fields of a Windows mount.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowsMount {
    /// What stands behind the path.
    pub kind: WindowsMountKind,
    /// The serial number the volume reports,
    /// and nothing when it did not say.
    pub volume_serial: Option<u32>,
}

/// What stands behind a Windows mount point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsMountKind {
    /// A volume of this computer,
    /// with a `\\?\Volume{...}\` name.
    LocalVolume,
    /// A mapped network drive.
    Network,
    /// A letter made by `subst` for a folder.
    Substituted,
    /// A drive letter that is none of the three.
    Other,
}

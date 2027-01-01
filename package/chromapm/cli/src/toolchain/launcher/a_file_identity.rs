//! What:
//! The metadata fields that identify one exact file without reading its bytes:
//! device and inode number,
//! byte length,
//! and the modification time.
//! Why:
//! A launcher record says which program the starter was made from and which file it became.
//! A hard link changes none of these fields,
//! while a copy is a new inode and a write into the file moves its modification time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FileIdentity = { device: number; inode: number; size: number; modifiedSeconds: number; modifiedNanoseconds: number };
//! function identityOf(path: string): FileIdentity | undefined
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;

/// What:
/// One file's identity as the record stores it:
/// device and inode number,
/// byte length,
/// and the whole-second and nanosecond parts of its modification time.
/// Why:
/// Device,
/// inode and size separate one file from another on its file system,
/// and the modification time catches a write into the same inode.
/// Its sibling,
/// the change time,
/// moves on every hard link,
/// which is why it is not used here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: number; inode: number; size: number; modifiedSeconds: number; modifiedNanoseconds: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileIdentity {
    /// The file system the file lives on.
    pub device: u64,
    /// The file's number on that file system.
    pub inode: u64,
    /// The file's length in bytes.
    pub size: u64,
    /// The seconds part of its modification time.
    pub modified_seconds: i64,
    /// The nanoseconds part of its modification time.
    pub modified_nanoseconds: i64,
}

/// What:
/// The identity of the file `path` names,
/// following a symbolic link,
/// or `None` when the platform has no inode numbers or the file cannot be read.
/// Why:
/// A missing identity makes the caller place the starter anew rather than trust a stale record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(path: string): FileIdentity | undefined
/// ```
#[cfg(unix)]
pub(super) fn identity_of(path: &Path) -> Option<FileIdentity> {
    /// Imports `MetadataExt` from `std::os::unix::fs`,
    /// which carries the inode,
    /// device and modification time.
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).ok()?;
    return Some(FileIdentity {
        device: metadata.dev(),
        inode: metadata.ino(),
        size: metadata.len(),
        modified_seconds: metadata.mtime(),
        modified_nanoseconds: metadata.mtime_nsec(),
    });
}

/// What:
/// `None` on platforms without inode numbers,
/// so every placement replaces the starter as before.
/// Why:
/// The caller needs both identities to skip a starter,
/// and a platform that has no inode has no identity to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(path: string): FileIdentity | undefined  // always undefined on Windows
/// ```
#[cfg(not(unix))]
pub(super) fn identity_of(_path: &Path) -> Option<FileIdentity> {
    return None;
}

//! What:
//! The fields of a file's metadata that identify one exact file without reading its bytes:
//! its device and inode number,
//! its size,
//! and the second and nanosecond of its last status change.
//! Why:
//! A launcher record beside a starter says which program the starter was made from and which file it became.
//! Comparing those fields against the source and the starter costs one stat each,
//! so a second install leaves every starter it already made alone,
//! and a modified source or a replaced starter is noticed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FileIdentity = { device: number; inode: number; size: number; changedSeconds: number; changedNanoseconds: number };
//! function identityOf(path: string): FileIdentity | undefined
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;

/// What:
/// One file's identity as the record stores it:
/// device and inode number,
/// byte length,
/// and the whole-second and nanosecond parts of its last status change.
/// Why:
/// Device and inode tell files on one file system apart even when their bytes match,
/// the size is what an in-place edit usually moves,
/// and the last status change catches an edit in place that kept the inode and size.
/// The siblings of this shape are a hash of the bytes (which costs reading the whole program)
/// and a path alone (which says nothing after a replacement).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: number; inode: number; size: number; changedSeconds: number; changedNanoseconds: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileIdentity {
    /// The file system the file lives on.
    pub device: u64,
    /// The file's number on that file system.
    pub inode: u64,
    /// The file's length in bytes.
    pub size: u64,
    /// The seconds part of its last status change.
    pub changed_seconds: i64,
    /// The nanoseconds part of its last status change.
    pub changed_nanoseconds: i64,
}

/// What:
/// The identity of the file `path` names,
/// following a symbolic link,
/// or `None` when the platform has no inode numbers or the file cannot be read.
/// Why:
/// A launcher records the file its source path resolves to and the starter it placed,
/// and a missing identity makes the caller place the starter anew rather than trust a stale record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(path: string): FileIdentity | undefined
/// ```
#[cfg(unix)]
pub(super) fn identity_of(path: &Path) -> Option<FileIdentity> {
    /// Imports `MetadataExt` from `std::os::unix::fs`,
    /// which carries the inode,
    /// device and change time.
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).ok()?;
    return Some(FileIdentity {
        device: metadata.dev(),
        inode: metadata.ino(),
        size: metadata.len(),
        changed_seconds: metadata.ctime(),
        changed_nanoseconds: metadata.ctime_nsec(),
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

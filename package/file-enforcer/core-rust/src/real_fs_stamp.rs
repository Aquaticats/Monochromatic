//! What:
//!  Metadata stamps and the stamped reads and listings a watch round caches.
//! Why:
//!  A cached copy is reused only while its metadata identity still holds;
//! keeping that logic beside the plain real-filesystem reads keeps each source file short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Stamp = { dev: number; ino: number; mode: number; size: number; mtimeSec: number; mtimeNsec: number; ctimeSec: number; ctimeNsec: number };
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind`,
/// `RealState`,
/// `absolute`,
/// `ancestors_are_real_directories`,
/// `kind_of`,
/// `too_large` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    RealState,
    absolute,
    ancestors_are_real_directories,
    kind_of,
    too_large,
};
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`,
/// a sorted map and a sorted set (TS:
/// `Map` and `Set`).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `Read` from `std::io`,
/// so a file already opened without following a link can be read from the same handle.
use std::io::Read;
/// Imports `OsStrExt` from `std::os::unix::ffi`,
/// which exposes a path entry's bytes for the UTF-8 error message.
use std::os::unix::ffi::OsStrExt;
/// Imports `MetadataExt` from `std::os::unix::fs`,
/// which exposes the device,
/// inode,
/// times and raw mode a cache stamp compares.
use std::os::unix::fs::MetadataExt;
/// Imports `OpenOptionsExt` from `std::os::unix::fs`,
/// which passes `O_NOFOLLOW` and `O_NONBLOCK` to the open call.
use std::os::unix::fs::OpenOptionsExt;
/// Imports `PermissionsExt` from `std::os::unix::fs`.
use std::os::unix::fs::PermissionsExt;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// What:
///  The metadata identity that tells a watch round its cached copy still holds.
///  `u64` is an unsigned 64-bit integer (siblings:
/// `u32`,
/// `usize`);
/// `i64` is a signed 64-bit integer (sibling:
/// `i32`).
/// Why:
///  A round may reuse bytes,
///  listings and rule plans from the round before;
/// comparing device,
///  inode,
///  mode,
///  size and modification and change times notices an edit,
/// a replacement or a mode change without reading the bytes again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stamp = { dev: number; ino: number; mode: number; size: number; mtimeSec: number; mtimeNsec: number; ctimeSec: number; ctimeNsec: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    /// Filesystem device number.
    pub dev: u64,
    /// Inode number on that device.
    pub ino: u64,
    /// Raw permission and file-type bits from `st_mode`.
    pub mode: u32,
    /// Size in bytes.
    pub size: u64,
    /// Modification time,
    /// whole seconds.
    pub mtime_sec: i64,
    /// Modification time,
    /// nanoseconds.
    pub mtime_nsec: i64,
    /// Change time,
    /// whole seconds.
    pub ctime_sec: i64,
    /// Change time,
    /// nanoseconds.
    pub ctime_nsec: i64,
}

/// What:
///  Build a `Stamp` from one metadata value.
/// Why:
///  Every cached path compares the same fields through this one conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampOf(metadata: Metadata): Stamp
/// ```
pub fn stamp_of(metadata: &fs::Metadata) -> Stamp {
    return Stamp {
        dev: metadata.dev(),
        ino: metadata.ino(),
        mode: metadata.mode(),
        size: metadata.size(),
        mtime_sec: metadata.mtime(),
        mtime_nsec: metadata.mtime_nsec(),
        ctime_sec: metadata.ctime(),
        ctime_nsec: metadata.ctime_nsec(),
    };
}

/// What:
///  The metadata stamp of one path,
/// or `None` when it is missing or cannot be inspected.
/// Why:
///  A source saved stamp says whether a path moved since the watch last looked or read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileStamp(path: string): Stamp | undefined
/// ```
pub fn file_stamp(path: &Path) -> Option<Stamp> {
    let metadata = std::fs::symlink_metadata(path).ok()?;
    return Some(stamp_of(&metadata));
}

/// What:
///  The sources whose stamp now differs from the baseline taken before the round read them.
/// Why:
///  A difference means the source changed without a settled event,
///  so the round must wait for its close or the bounded wait instead of writing its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedSinceBaseline(root, baselines, sources): Set<string>
/// ```
pub fn changed_since_baseline(
    root: &Path,
    baselines: &BTreeMap<String, Option<Stamp>>,
    sources: &[String],
) -> BTreeSet<String> {
    let mut changed: BTreeSet<String> = BTreeSet::new();
    for path in sources {
        let Some(expected) = baselines.get(path) else {
            continue;
        };
        if file_stamp(&root.join(path)) != *expected {
            changed.insert(path.clone());
        }
    }
    return changed;
}

/// What:
///  Read what `rel` holds under `root` as `read_real_at_most` does,
/// also returning the metadata stamp of the opened path and whether it stayed unchanged during the read.
/// Why:
///  A watch round caches this copy only when the stamp describes the bytes it read and did not move while
/// they were read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRealAtMostStamped(root: string, rel: string, maxBytes: number): [RealState, Stamp | undefined, boolean]
/// ```
pub fn read_real_at_most_stamped(
    root: &Path,
    rel: &str,
    max_bytes: u64,
) -> Result<(RealState, Option<Stamp>, bool), Diagnostic> {
    if !ancestors_are_real_directories(root, rel)? {
        return Ok((RealState::Absent, None, true));
    }
    let full = absolute(root, rel);
    // What:
    //  Open the path once with `O_NOFOLLOW`, so the kernel refuses a final-component link instead of following it,
    //  and with `O_NONBLOCK`, so a named pipe cannot block the open.
    // Why:
    //  The read below uses this one handle, so a link planted after any check cannot redirect the bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = fs.openSync(full, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
    // ```
    let file = match fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&full)
    {
        Ok(file) => file,
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            let stamp = match fs::symlink_metadata(&full) {
                Ok(metadata) => Some(stamp_of(&metadata)),
                Err(_) => None,
            };
            let stable = stamp.is_some();
            return Ok((RealState::Symlink, stamp, stable));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((RealState::Absent, None, true));
        }
        Err(error) => {
            // What:
            //  Ask the path's own metadata why the open failed, so a directory, a link or a special file still answers as itself.
            // Why:
            //  A socket or a permission-denied file is refused by open, yet callers expect its kind or a read failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const metadata = fs.lstatSync(full);
            // ```
            let metadata = match fs::symlink_metadata(&full) {
                Ok(metadata) => metadata,
                Err(inspect_error) if inspect_error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok((RealState::Absent, None, true));
                }
                Err(inspect_error) => {
                    let message = format!("cannot inspect {}: {inspect_error}", full.display());
                    return Err(Diagnostic::new("io-failure", &message).with_path(rel));
                }
            };
            let stamp = Some(stamp_of(&metadata));
            match kind_of(&metadata) {
                EntryKind::Symlink => return Ok((RealState::Symlink, stamp, true)),
                EntryKind::Directory => return Ok((RealState::Directory, stamp, true)),
                EntryKind::Other => return Ok((RealState::Other, stamp, true)),
                EntryKind::File => {}
            }
            let message = format!("cannot open {}: {error}", full.display());
            return Err(Diagnostic::new("io-failure", &message).with_path(rel));
        }
    };
    // What:
    //  The metadata of the same open handle the bytes will come from.
    // Why:
    //  Its kind, size and mode describe the file that is actually read, not a path looked up again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fs.fstatSync(handle);
    // ```
    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            let message = format!("cannot inspect {}: {error}", full.display());
            return Err(Diagnostic::new("io-failure", &message).with_path(rel));
        }
    };
    let before = stamp_of(&metadata);
    match kind_of(&metadata) {
        EntryKind::File => {
            if metadata.len() > max_bytes {
                return Err(too_large(rel, metadata.len(), max_bytes));
            }
            let mut content: Vec<u8> = Vec::new();
            let mut handle = file;
            match handle.read_to_end(&mut content) {
                Ok(_) => {}
                Err(error) => {
                    let message = format!("cannot read {}: {error}", full.display());
                    return Err(Diagnostic::new("io-failure", &message).with_path(rel));
                }
            }
            // The file may have grown between the size check and the read; the read is what bounds memory.
            if content.len() as u64 > max_bytes {
                return Err(too_large(rel, content.len() as u64, max_bytes));
            }
            // What: `stable` compares the handle's metadata before and after the read.
            // Why: A file changed while it was read must not be cached under one timestamp.
            let stable = match handle.metadata() {
                Ok(after) => stamp_of(&after) == before,
                Err(_) => false,
            };
            return Ok((
                RealState::File {
                    content,
                    mode: metadata.permissions().mode() & 0o7777,
                },
                Some(before),
                stable,
            ));
        }
        EntryKind::Directory => return Ok((RealState::Directory, Some(before), true)),
        EntryKind::Symlink => return Ok((RealState::Symlink, Some(before), true)),
        EntryKind::Other => return Ok((RealState::Other, Some(before), true)),
    }
}

/// What:
///  List a real directory as `list_real` does,
/// also returning the directory's metadata stamp and whether it stayed unchanged during the listing.
/// Why:
///  A watch round caches this listing only when the stamp describes the directory it read and the directory
/// did not change while it was listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listRealStamped(root: string, rel: string): [Entry[], Stamp | undefined, boolean]
/// ```
pub fn list_real_stamped(
    root: &Path,
    rel: &str,
) -> Result<(Vec<(String, EntryKind)>, Option<Stamp>, bool), Diagnostic> {
    let mut entries: Vec<(String, EntryKind)> = Vec::new();
    let probe = format!("{rel}/x");
    if !rel.is_empty() && !ancestors_are_real_directories(root, &probe)? {
        return Ok((entries, None, true));
    }
    let full = if rel.is_empty() {
        root.to_path_buf()
    } else {
        absolute(root, rel)
    };
    let before = match fs::symlink_metadata(&full) {
        Ok(metadata) => Some(stamp_of(&metadata)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => None,
    };
    let reader = match fs::read_dir(&full) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((entries, None, true));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => {
            return Ok((entries, before, true));
        }
        Err(error) => {
            let message = format!("cannot list {}: {error}", full.display());
            return Err(Diagnostic::new("io-failure", &message).with_path(rel));
        }
    };
    for item in reader {
        let entry = match item {
            Ok(entry) => entry,
            Err(error) => {
                let message = format!("cannot list {}: {error}", full.display());
                return Err(Diagnostic::new("io-failure", &message).with_path(rel));
            }
        };
        // A name that is not valid UTF-8 cannot be named in a plan, so the listing fails and names the directory
        // and the entry's bytes instead of substituting replacement characters that name no file on disk.
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(name) => {
                let mut hex = String::new();
                for byte in name.as_os_str().as_bytes() {
                    if !hex.is_empty() {
                        hex.push(' ');
                    }
                    hex.push_str(&format!("{byte:02x}"));
                }
                let shown = if rel.is_empty() { "." } else { rel };
                let message = format!(
                    "{shown} holds an entry whose name is not valid UTF-8 ({hex}); file-enforcer cannot name it in a plan"
                );
                return Err(Diagnostic::new("name-not-utf8", &message).with_path(rel));
            }
        };
        let kind = match fs::symlink_metadata(entry.path()) {
            Ok(metadata) => kind_of(&metadata),
            Err(_) => EntryKind::Other,
        };
        entries.push((name, kind));
    }
    entries.sort();
    let after = match fs::symlink_metadata(&full) {
        Ok(metadata) => Some(stamp_of(&metadata)),
        Err(_) => None,
    };
    let stable = before == after;
    return Ok((entries, before, stable));
}

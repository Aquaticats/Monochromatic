//! What:
//!  Reads of the real filesystem under a worktree root that never follow a symlink.
//! Why:
//!  Mirror and export paths must not be redirected outside the worktree,
//! so every component of a path is inspected
//!  with `symlink_metadata` (the `lstat` call) and a link anywhere on the way is refused,
//! not followed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readReal(root: string, rel: string): RealState; // uses lstat, never stat
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Digest`,
/// `Sha256` from `sha2`.
use sha2::{
    Digest,
    Sha256,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `Read` from `std::io`,
/// so a file already opened without following a link can be read from the same handle.
use std::io::Read;
/// Imports `OsStrExt` from `std::os::unix::ffi`,
/// which exposes a path component's bytes.
use std::os::unix::ffi::OsStrExt;
/// Imports `OpenOptionsExt` from `std::os::unix::fs`,
/// which passes `O_NOFOLLOW` and `O_NONBLOCK` to the open call.
use std::os::unix::fs::OpenOptionsExt;
/// Imports `PermissionsExt` from `std::os::unix::fs`.
use std::os::unix::fs::PermissionsExt;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What a path holds on disk right now.
///  `Vec<u8>` is a growable byte buffer (TS:
/// `Uint8Array`);
/// `u32` is an unsigned 32-bit integer (sibling:
/// `u64`).
/// Why:
///  Planning and drift detection compare content and mode;
/// a directory,
/// a link or anything else is a distinct answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RealState = { kind: 'absent' } | { kind: 'file'; content: Uint8Array; mode: number } | { kind: 'directory' } | { kind: 'symlink' } | { kind: 'other' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RealState {
    /// Nothing at the path,
    /// or an ancestor directory is missing.
    Absent,
    /// A regular file with its bytes and permission bits (`0o7777` mask).
    File {
        /// File content.
        content: Vec<u8>,
        /// Permission bits.
        mode: u32,
    },
    /// A directory.
    Directory,
    /// A symbolic link (never followed).
    Symlink,
    /// A socket,
    /// device or other special file.
    Other,
}

/// What:
///  The kind of one directory entry,
/// from `lstat`.
/// Why:
///  Listings drive globs and the mirror,
/// which treat links and special files as errors or drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryKind = 'file' | 'directory' | 'symlink' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum EntryKind {
    /// Regular file.
    File,
    /// Directory.
    Directory,
    /// Symbolic link.
    Symlink,
    /// Anything else.
    Other,
}

/// What:
///  Lowercase hexadecimal SHA-256 of some bytes.
/// Why:
///  Snapshots and the socket name compare digests instead of keeping whole files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sha256Hex(bytes: Uint8Array): string
/// ```
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::new();
    for byte in digest.iter() {
        text.push_str(&format!("{byte:02x}"));
    }
    return text;
}

/// What:
///  Convert a metadata value into an `EntryKind`.
/// Why:
///  One place decides what counts as a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(metadata: Stats): EntryKind
/// ```
pub fn kind_of(metadata: &fs::Metadata) -> EntryKind {
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        return EntryKind::Symlink;
    }
    if file_type.is_dir() {
        return EntryKind::Directory;
    }
    if file_type.is_file() {
        return EntryKind::File;
    }
    return EntryKind::Other;
}

/// What:
///  Join a root and a repo-relative path.
/// Why:
///  Callers validate the relative path first;
/// this only joins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absolute(root: string, rel: string): string { return path.join(root, rel); }
/// ```
pub fn absolute(
    root: &Path,
    rel: &str,
) -> PathBuf {
    return root.join(rel);
}

/// What:
///  Check that no ancestor directory of `rel` is a link or a non-directory.
///  Returns `Ok(false)` when an ancestor is missing,
/// so the path is simply absent.
/// Why:
///  A link anywhere on the way could redirect a read or a write outside the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ancestorsAreDirectories(root: string, rel: string): boolean // throws on a link
/// ```
pub fn ancestors_are_real_directories(
    root: &Path,
    rel: &str,
) -> Result<bool, Diagnostic> {
    let mut current = root.to_path_buf();
    let segments: Vec<&str> = rel.split('/').collect();
    let ancestor_count = segments.len().saturating_sub(1);
    for segment in segments.iter().take(ancestor_count) {
        current.push(segment);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => match kind_of(&metadata) {
                EntryKind::Directory => {}
                EntryKind::Symlink => {
                    let message = format!(
                        "{} is a symbolic link; paths are never followed through links",
                        current.display()
                    );
                    return Err(Diagnostic::new("symlink-rejected", &message).with_path(rel));
                }
                _ => {
                    let message = format!(
                        "{} is not a directory, so {rel} cannot exist",
                        current.display()
                    );
                    return Err(Diagnostic::new("path-blocked", &message).with_path(rel));
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => {
                let message = format!("cannot inspect {}: {error}", current.display());
                return Err(Diagnostic::new("io-failure", &message).with_path(rel));
            }
        }
    }
    return Ok(true);
}

/// What:
///  Read what `rel` holds under `root` without following links.
/// Why:
///  The one read primitive under the virtual view and the publish step's rechecks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readReal(root: string, rel: string): RealState
/// ```
pub fn read_real(
    root: &Path,
    rel: &str,
) -> Result<RealState, Diagnostic> {
    // `u64::MAX` is every size a filesystem reports, so this is the unbounded read.
    return read_real_at_most(root, rel, u64::MAX);
}

/// What:
///  Read what `rel` holds under `root` without following links,
/// refusing a file larger than `max_bytes` by name before its bytes are copied,
/// and once more after the read for a file that grew meanwhile.
///  `u64` is an unsigned 64-bit integer,
///  the width a file size wants
/// (siblings:
///  `usize`,
/// `u32`).
/// Why:
///  A rule that parses a file keeps several copies of it,
/// so a bounded read turns a file far larger than the shapes the rule was written for into one named
/// finding instead of a memory spike.
/// Gotcha:
///  The reading side is what must bound the read;
/// a caller that checks the size itself still copies whatever the file grew to in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRealAtMost(root: string, rel: string, maxBytes: number): RealState
/// ```
pub fn read_real_at_most(
    root: &Path,
    rel: &str,
    max_bytes: u64,
) -> Result<RealState, Diagnostic> {
    if !ancestors_are_real_directories(root, rel)? {
        return Ok(RealState::Absent);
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
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return Ok(RealState::Symlink),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(RealState::Absent),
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
                    return Ok(RealState::Absent);
                }
                Err(inspect_error) => {
                    let message = format!("cannot inspect {}: {inspect_error}", full.display());
                    return Err(Diagnostic::new("io-failure", &message).with_path(rel));
                }
            };
            match kind_of(&metadata) {
                EntryKind::Symlink => return Ok(RealState::Symlink),
                EntryKind::Directory => return Ok(RealState::Directory),
                EntryKind::Other => return Ok(RealState::Other),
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
            return Ok(RealState::File {
                content,
                mode: metadata.permissions().mode() & 0o7777,
            });
        }
        EntryKind::Directory => return Ok(RealState::Directory),
        EntryKind::Symlink => return Ok(RealState::Symlink),
        EntryKind::Other => return Ok(RealState::Other),
    }
}


/// What:
///  The finding that names a file too large for the reader's bound.
/// Why:
///  One message shape keeps the file,
/// its size and the limit in every report of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tooLarge(rel: string, size: number, maxBytes: number): Diagnostic
/// ```
pub fn too_large(
    rel: &str,
    size: u64,
    max_bytes: u64,
) -> Diagnostic {
    let message = format!(
        "{rel} is {size} bytes, over the {max_bytes}-byte limit this rule reads; it names the file instead"
    );
    return Diagnostic::new("file-too-large", &message)
        .with_path(rel)
        .with_hint("shrink the file, or manage it with a rule that does not read it whole");
}

/// What:
///  List a real directory's entries with their kinds,
/// sorted by name.
///  `Vec<(String, EntryKind)>` is a list of pairs (TS:
/// `[string, EntryKind][]`).
/// Why:
///  Sorting makes every walk deterministic across filesystems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listReal(root: string, rel: string): [string, EntryKind][]
/// ```
pub fn list_real(
    root: &Path,
    rel: &str,
) -> Result<Vec<(String, EntryKind)>, Diagnostic> {
    let mut entries: Vec<(String, EntryKind)> = Vec::new();
    let probe = format!("{rel}/x");
    if !rel.is_empty() && !ancestors_are_real_directories(root, &probe)? {
        return Ok(entries);
    }
    let full = if rel.is_empty() {
        root.to_path_buf()
    } else {
        absolute(root, rel)
    };
    let reader = match fs::read_dir(&full) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(entries),
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => return Ok(entries),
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
    return Ok(entries);
}

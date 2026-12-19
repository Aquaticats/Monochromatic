//! What:
//! Remembers the file identity of a healthy Cargo last-use database so a repeat cargo command skips the full SQLite check.
//! Why:
//! `PRAGMA quick_check` reads every page of the database,
//! and the check runs before every cargo command.
//! A record beside the database lets a command whose database file has the same device,
//! inode,
//! size and times skip the read,
//! while a write or replacement that changes one of those fields runs the check again.
//! The record is read only when it is a regular file,
//! within the length of the one identity line,
//! and never written through a symbolic link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/verified-record.ts
//! export function matches(recordPath: string, metadata: Metadata): boolean;
//! export function write(recordPath: string, metadata: Metadata): void;
//! ```

/// What:
/// `use crate::lean_text::read_unlinked_small_text;` imports the bounded reader that refuses a link and a non-regular file.
/// Why:
/// A symbolic link or a named pipe at the record path must neither be followed nor held by the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readUnlinkedSmallText } from './lean-text.ts';
/// ```
use crate::lean_text::read_unlinked_small_text;
/// What:
/// `use std::fs::{self, OpenOptions};` imports the file-system calls and the open builder.
/// Why:
/// The record is read as a short regular file and written only to a regular file that is not a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, rmSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    OpenOptions,
};
/// What:
/// `use std::io::Write;` imports the trait that writes the identity line.
/// Why:
/// The record is written through the open file after its kind is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writeFileSync after openSync
/// ```
use std::io::Write;
/// What:
/// `use std::os::unix::fs::{MetadataExt, OpenOptionsExt};` imports the Unix metadata fields and raw open flags.
/// Why:
/// The identity uses the file's device,
/// inode,
/// size and times,
/// and the record open refuses a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync and openSync flags
/// ```
use std::os::unix::fs::{
    MetadataExt,
    OpenOptionsExt,
};
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The record path is built in a Cargo home and passed to the file-system calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The name of the shadow's record of a healthy database check beside Cargo's database.
pub(super) const VERIFIED_RECORD_FILE_NAME: &str = ".cargo-shadow-global-cache-verified";

/// What:
/// `pub(super) fn record_path(cargo_home: &Path) -> PathBuf` names the record inside a Cargo home.
/// Why:
/// The record belongs to that home's database,
/// so a test with a disposable home gets a disposable record and no other home is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordPath = (cargoHome: string): string => join(cargoHome, '.cargo-shadow-global-cache-verified');
/// ```
pub(super) fn record_path(cargo_home: &Path) -> PathBuf {
    return cargo_home.join(VERIFIED_RECORD_FILE_NAME);
}

/// What:
/// `fn identity_of(metadata: &fs::Metadata) -> String` writes one file version's identity as one text line.
/// Why:
/// Comparing the record with the file's current metadata tells whether the database changed since the last healthy check
/// except for a same-size write within the filesystem's timestamp quantum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityOf = (m: Stats): string => [m.dev, m.ino, m.size, m.mtimeNs, m.ctimeNs].join(' ');
/// ```
fn identity_of(metadata: &fs::Metadata) -> String {
    // `format!` writes the fields in one line with spaces between them.
    return format!(
        "{} {} {} {}.{} {}.{}",
        metadata.dev(),
        metadata.ino(),
        metadata.size(),
        metadata.mtime(),
        metadata.mtime_nsec(),
        metadata.ctime(),
        metadata.ctime_nsec()
    );
}

/// What:
/// `fn expected_line(metadata: &fs::Metadata) -> String` is the identity line with its trailing newline.
/// Why:
/// Its length is the exact bound a matching record file may have,
/// so a larger or non-regular record is refused instead of read whole.
fn expected_line(metadata: &fs::Metadata) -> String {
    return format!("{}\n", identity_of(metadata));
}

/// What:
/// `pub(super) fn matches(path: &Path, metadata: &fs::Metadata) -> bool` says whether the record names this file version.
/// Why:
/// A missing,
/// unreadable,
/// non-regular,
/// linked or different record answers false,
/// so the full SQLite check runs whenever the answer is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matches(path: string, metadata: Metadata): boolean {
///   try { return readFileSync(path, { flag: 'r', noFollow: true }).toString() === expectedLine(metadata); } catch { return false; }
/// }
/// ```
pub(super) fn matches(
    path: &Path,
    metadata: &fs::Metadata,
) -> bool {
    // The expected identity line is the most bytes a matching record may hold.
    let expected: String = expected_line(metadata);
    // `read_unlinked_small_text` opens without following a link,
    // refuses a non-regular file without waiting and reads at most the expected length.
    let recorded: String = match read_unlinked_small_text(path, expected.len()) {
        Ok(text) => text,
        Err(_) => {
            return false;
        }
    };
    return recorded == expected;
}

/// What:
/// `pub(super) fn write(path: &Path, metadata: &fs::Metadata)` records the current healthy database identity.
/// Why:
/// The next command reads it to skip the full check while the database is unchanged,
/// and a write that fails only costs the next command the full check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write(path: string, metadata: Metadata): void {
///   try {
///     const fd = openSync(path, O_WRONLY | O_CREAT | O_TRUNC | O_NOFOLLOW | O_NONBLOCK, 0o666);
///     if (!fstatSync(fd).isFile()) return;
///     writeSync(fd, expectedLine(metadata));
///   } catch {}
/// }
/// ```
pub(super) fn write(
    path: &Path,
    metadata: &fs::Metadata,
) {
    // `OpenOptions` refuses a symbolic link with `O_NOFOLLOW`, and `O_NONBLOCK` keeps a named pipe from holding the open.
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(opened) => opened,
        Err(_) => {
            return;
        }
    };
    // `metadata` checks the open file itself, so only a regular file receives the identity line.
    if !file.metadata().map(is_regular_file).unwrap_or(false) {
        return;
    }
    // `write_all` stores the identity line; its failure is ignored so a read-only Cargo home never stops cargo.
    let _ = file.write_all(expected_line(metadata).as_bytes());
}

/// What:
/// `fn is_regular_file(metadata: fs::Metadata) -> bool` reports whether an opened file is regular.
/// Why:
/// A named pipe or device at the record path must not receive the identity line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRegularFile = (metadata: Stats): boolean => metadata.isFile();
/// ```
fn is_regular_file(metadata: fs::Metadata) -> bool {
    return metadata.is_file();
}

/// What:
/// `pub(super) fn remove(path: &Path)` deletes a stale record when the database is missing or removed.
/// Why:
/// A stale record must not later match a new database that reuses the same file identity fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(path: string): void {
///   try { rmSync(path, { force: true }); } catch {}
/// }
/// ```
pub(super) fn remove(path: &Path) {
    // `remove_file` deletes the record when it exists; absence and failure are ignored.
    let _ = fs::remove_file(path);
}

/// What:
/// `mod verified_record_tests;` declares the controls of the record's bounded read and link-safe write.
/// Why:
/// A link,
/// pipe or oversized record must not be followed,
/// held or read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // verified-record.unit.test.ts
/// ```
#[cfg(test)]
#[path = "verified_record_tests.rs"]
mod verified_record_tests;

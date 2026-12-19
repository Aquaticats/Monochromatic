//! What:
//! Remembers the file identity of a healthy Cargo last-use database so a repeat cargo command skips the full SQLite check.
//! Why:
//! `PRAGMA quick_check` reads every page of the database,
//! and the check runs before every cargo command.
//! A record beside the database lets a command whose database file has the same device,
//! inode,
//! size and times skip the read,
//! while a write or replacement that changes one of those fields runs the check again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/verified-record.ts
//! export function matches(recordPath: string, metadata: Metadata): boolean;
//! export function write(recordPath: string, metadata: Metadata): void;
//! ```

/// What:
/// `use std::fs;` imports the file-system calls that read,
/// write and remove the record.
/// Why:
/// The record is one small text file beside the database whose bytes can be compared with the database's identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::MetadataExt;` imports the Unix metadata fields that identify one file version.
/// Why:
/// Device,
/// inode,
/// size and change and modification times identify a file version;
/// a same-size in-place write within the filesystem's timestamp quantum can keep them equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync returns dev, ino, size, mtimeMs and ctimeMs.
/// ```
use std::os::unix::fs::MetadataExt;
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
/// `pub(super) fn matches(path: &Path, metadata: &fs::Metadata) -> bool` says whether the record names this file version.
/// Why:
/// A missing,
/// unreadable or different record answers false,
/// so the full SQLite check runs whenever the answer is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matches(path: string, metadata: Metadata): boolean {
///   try { return readFileSync(path, 'utf8').trim() === identityOf(metadata); } catch { return false; }
/// }
/// ```
pub(super) fn matches(
    path: &Path,
    metadata: &fs::Metadata,
) -> bool {
    // `read_to_string` answers the record's text or the failure that makes the record not match.
    let recorded: String = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => {
            return false;
        }
    };
    return recorded.trim_end() == identity_of(metadata);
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
///   try { writeFileSync(path, identityOf(metadata) + '\n'); } catch {}
/// }
/// ```
pub(super) fn write(
    path: &Path,
    metadata: &fs::Metadata,
) {
    // `write` stores the identity line; its failure is ignored so a read-only Cargo home never stops cargo.
    let _ = fs::write(path, format!("{}\n", identity_of(metadata)));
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

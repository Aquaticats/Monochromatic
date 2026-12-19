//! What:
//! Deletes a damaged Cargo last-use database and its SQLite rollback journal.
//! Why:
//! Deleting the journal before the database leaves only the damaged database if this process stops between the two
//! removals,
//! so Cargo's next run checks again and a stale journal never sits beside a fresh database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/removal.ts
//! export function removeDatabaseWithJournal(databasePath: string, device: number, inode: number): void;
//! export function journalPathOf(databasePath: string): string;
//! ```

/// What:
/// `use super::SQLITE_JOURNAL_SUFFIX;` imports the suffix SQLite appends to its rollback journal.
/// Why:
/// One constant names the suffix for the removal and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SQLITE_JOURNAL_SUFFIX } from './constants.ts';
/// ```
use super::SQLITE_JOURNAL_SUFFIX;
/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type.
/// Why:
/// The journal name is the database path's bytes with `-journal` appended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node strings hold the path text.
/// ```
use std::ffi::OsString;
/// What:
/// `use std::fs;` imports the file-system calls that inspect and remove the files.
/// Why:
/// The removal checks the database file's identity before deleting it with its journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync, rmSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io::ErrorKind;` imports the names of operating-system errors.
/// Why:
/// A missing journal is success;
/// every other failure is returned so the damaged database stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.code === 'ENOENT').toBe(true);
/// ```
use std::io::ErrorKind;
/// What:
/// `use std::os::unix::fs::MetadataExt;` imports the Unix device and inode fields.
/// Why:
/// Only the database file that was assessed may be removed,
/// so its device and inode are compared before deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync returns dev and ino.
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The removal works on paths and builds the journal path beside the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub(super) fn journal_path_of(database_path: &Path) -> PathBuf` builds the SQLite rollback journal name beside a
/// database.
/// Why:
/// A damaged database is deleted with its journal,
/// whose name is the database's own name plus `-journal`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journalPathOf = (databasePath: string): string => databasePath + '-journal';
/// ```
pub(super) fn journal_path_of(database_path: &Path) -> PathBuf {
    // `OsString` owns a copy of the path's bytes, and `push` appends text to those bytes.
    let mut journal_name: OsString = database_path.as_os_str().to_os_string();
    journal_name.push(SQLITE_JOURNAL_SUFFIX);
    // `PathBuf::from` turns the owned operating-system text back into an owned path.
    return PathBuf::from(journal_name);
}

/// What:
/// `pub(super) fn remove_database_with_journal(database_path: &Path, expected_device: u64, expected_inode: u64)` deletes
/// the journal and then the assessed database only.
/// Why:
/// The removal must refuse a database replaced since it was assessed,
/// and deleting the journal first leaves only the damaged database if this process stops between the two removals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeDatabaseWithJournal(databasePath: string, device: number, inode: number): void {
///   const current = lstatSync(databasePath);
///   if (!current.isFile() || current.dev !== device || current.ino !== inode) throw new Error('replaced');
///   removeIfPresent(databasePath + '-journal');
///   removeIfPresent(databasePath);
/// }
/// ```
pub(super) fn remove_database_with_journal(
    database_path: &Path,
    expected_device: u64,
    expected_inode: u64,
) -> std::io::Result<()> {
    // `symlink_metadata` does not follow a link at the database name; only the same regular file may be removed.
    let current = fs::symlink_metadata(database_path)?;
    if !current.file_type().is_file() {
        return Err(std::io::Error::other("the database is not a regular file"));
    }
    if current.dev() != expected_device || current.ino() != expected_inode {
        return Err(std::io::Error::other(
            "the database file changed after it was checked",
        ));
    }
    let journal_path: PathBuf = journal_path_of(database_path);
    remove_if_present(&journal_path)?;
    remove_if_present(database_path)?;
    return Ok(());
}

/// What:
/// `fn remove_if_present(path: &Path) -> std::io::Result<()>` deletes one file and treats absence as success.
/// Why:
/// SQLite removes its journal on a normal close,
/// so a damaged database often has no journal beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeIfPresent(path: string): void {
///   try { rmSync(path, { force: true }); } catch (error) { if (error.code !== 'ENOENT') throw error; }
/// }
/// ```
fn remove_if_present(path: &Path) -> std::io::Result<()> {
    // `match` turns only absence into success and sends every real failure to the caller.
    match fs::remove_file(path) {
        Ok(()) => {
            return Ok(());
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(());
        }
        Err(error) => {
            return Err(error);
        }
    }
}

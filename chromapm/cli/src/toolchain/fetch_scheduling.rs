//! What:
//! The record lock and the one place that starts a fetch worker:
//! `install --background` for tools that are missing after the local sync.
//! Why:
//! One record lock keeps one worker per record at a time;
//! a worker that cannot take the lock exits without downloading,
//! so two installs at once make one download.
//! A killed worker releases the lock with its process,
//! and the next `install --background` writes the record and starts a new worker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! lockTheRecord(path): File | undefined;
//! scheduleFetches(scope, lockDigest, missing): void;
//! ```

/// Imports `fs` from `std`,
/// for opening the record's lock file.
use std::fs;
/// Imports `File` and `OpenOptions` from `std::fs`.
use std::fs::{
    File,
    OpenOptions,
};
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the record types and its path helpers.
use super::fetch_record::{
    FetchRecord,
    FetchRelink,
    FetchState,
    FetchTool,
    fetch_record_path,
    record_lock_path,
    record_log_path,
    write_fetch_record,
};
/// Imports `Scope` from `super::scope`.
use super::scope::{
    Scope,
    ScopeKind,
};
/// Imports the detached worker starter.
use super::start_the_fetch_worker::start_the_fetch_worker;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Opens and tries to take the lock beside `record_path`.
/// Why:
/// `None` means another process holds the record,
/// which is how one worker at a time and one download for two installs are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function tryLockTheRecord(recordPath: string): File | undefined
/// ```
pub fn try_lock_the_record(record_path: &Path) -> Result<Option<File>, ToolchainError> {
    let lock_path = record_lock_path(record_path);
    if let Some(parent) = lock_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the fetch record folder {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    let file = match OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
    {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open the fetch record lock {}: {error}",
                shown_in_a_sentence(&lock_path)
            )));
        }
    };
    return match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(ToolchainError::failure(format!(
            "cannot take the fetch record lock {}: {error}",
            shown_in_a_sentence(&lock_path)
        ))),
    };
}

/// Whether another process holds the record's lock,
/// or the lock file is absent or free.
/// `false` means no worker lives for this record.
pub fn record_lock_is_held(record_path: &Path) -> Result<bool, ToolchainError> {
    let lock_path = record_lock_path(record_path);
    let file = match OpenOptions::new().read(true).write(true).open(&lock_path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open the fetch record lock {}: {error}",
                shown_in_a_sentence(&lock_path)
            )));
        }
    };
    return match file.try_lock() {
        Ok(()) => Ok(false),
        Err(fs::TryLockError::WouldBlock) => Ok(true),
        Err(fs::TryLockError::Error(error)) => Err(ToolchainError::failure(format!(
            "cannot take the fetch record lock {}: {error}",
            shown_in_a_sentence(&lock_path)
        ))),
    };
}

/// What:
/// Writes a record for the missing tools and starts one worker.
/// Why:
/// The command does no network work itself;
/// the record carries the tool ids and versions to the worker,
/// and a worker already holding the lock makes this a no-op.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scheduleFetches(scope: Scope, lockDigest: string, missing: [string, string][]): void
/// ```
pub fn schedule_fetches(
    scope: &Scope,
    lock_digest: &str,
    missing: &[(String, String)],
    relink: bool,
) -> Result<(), ToolchainError> {
    // What: the folder as the record's JSON holds it, which is text.
    // Why:  A folder whose name is no valid text would be written down under another name,
    //       and the worker would then install for a folder nobody named.
    let Some(folder) = scope.root.to_str() else {
        return Err(ToolchainError::failure(format!(
            "cannot download in the background for {}: the folder's name is not valid UTF-8, and the record of a background download holds it as text. Run the same command without --background",
            shown_in_a_sentence(&scope.root)
        )));
    };
    let record_path = fetch_record_path(scope, lock_digest);
    let Some(lock) = try_lock_the_record(&record_path)? else {
        return Ok(());
    };
    let mut tools: Vec<FetchTool> = Vec::new();
    for (id, version) in missing {
        tools.push(FetchTool {
            id: id.clone(),
            version: version.clone(),
            state: FetchState::Waiting,
            cause: None,
        });
    }
    let record = FetchRecord {
        folder: String::from(folder),
        global: scope.kind == ScopeKind::Global,
        tools,
        relink: match relink {
            true => Some(FetchRelink {
                state: FetchState::Waiting,
                cause: None,
            }),
            false => None,
        },
        worker_pid: 0,
    };
    write_fetch_record(&record_path, &record)?;
    return start_the_fetch_worker(&record_path, &record_log_path(&record_path), lock);
}

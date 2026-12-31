//! What:
//! The record lock and the two places that start a fetch worker:
//! `install --background` for tools that are missing after the local sync,
//! and `list` when a failed record's retry time has come.
//! Why:
//! One record lock keeps one worker per record at a time;
//! a worker that cannot take the lock exits without downloading,
//! so two installs at once make one download.
//! A killed worker releases the lock with its process,
//! and the next look writes the record and starts a new worker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! lockTheRecord(path): File | undefined;
//! scheduleFetches(scope, lockDigest, missing): void;
//! retryFailedIfDue(scope, lockDigest): FetchRecord | undefined;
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
    FetchState,
    FetchTool,
    fetch_record_path,
    overall_state,
    read_fetch_record,
    record_lock_path,
    record_log_path,
    unix_now_seconds,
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
) -> Result<(), ToolchainError> {
    let record_path = fetch_record_path(scope, lock_digest);
    let Some(lock) = try_lock_the_record(&record_path)? else {
        return Ok(());
    };
    let attempts: u32 = match read_fetch_record(&record_path) {
        Some(record) => record.attempts,
        None => 0,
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
        folder: scope.root.to_string_lossy().into_owned(),
        global: scope.kind == ScopeKind::Global,
        lock_digest: lock_digest.to_string(),
        tools,
        worker_pid: 0,
        attempts,
        next_attempt_unix_seconds: 0,
    };
    write_fetch_record(&record_path, &record)?;
    drop(lock);
    return start_the_fetch_worker(&record_path, &record_log_path(&record_path));
}

/// What:
/// Reads the folder's record,
/// and when it failed and its retry time has come,
/// queues the unfinished tools again and starts a worker.
/// Why:
/// `list` looks at the record on every run,
/// so a failed fetch comes back with the growing delay without any loop left running.
/// An explicit `install --background` calls `schedule_fetches` directly and tries at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryFailedIfDue(scope: Scope, lockDigest: string): FetchRecord | undefined
/// ```
pub fn retry_failed_if_due(
    scope: &Scope,
    lock_digest: &str,
) -> Option<FetchRecord> {
    let record_path = fetch_record_path(scope, lock_digest);
    let record = read_fetch_record(&record_path)?;
    if overall_state(&record) != FetchState::Failed {
        return Some(record);
    }
    if record.next_attempt_unix_seconds > unix_now_seconds() {
        return Some(record);
    }
    let Ok(Some(lock)) = try_lock_the_record(&record_path) else {
        return Some(record);
    };
    let Some(mut queued) = read_fetch_record(&record_path) else {
        return Some(record);
    };
    if overall_state(&queued) != FetchState::Failed
        || queued.next_attempt_unix_seconds > unix_now_seconds()
    {
        return Some(queued);
    }
    for tool in &mut queued.tools {
        if tool.state == FetchState::Failed {
            tool.state = FetchState::Waiting;
            tool.cause = None;
        }
    }
    queued.worker_pid = 0;
    queued.next_attempt_unix_seconds = 0;
    if let Err(error) = write_fetch_record(&record_path, &queued) {
        crate::notices::say(&format!(
            "chromapm list: cannot rewrite the fetch record: {}",
            error.text()
        ));
        return Some(queued);
    }
    drop(lock);
    if let Err(error) = start_the_fetch_worker(&record_path, &record_log_path(&record_path)) {
        crate::notices::say(&format!(
            "chromapm list: cannot start the fetch worker: {}",
            error.text()
        ));
    }
    return Some(queued);
}

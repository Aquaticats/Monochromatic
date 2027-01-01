//! What:
//! What a launcher does when its program is missing because a background fetch is still downloading it:
//! says one line naming the tool and its version on standard error,
//! waits on the fetch record's lock,
//! and either lets the launcher look for the program again or returns the recorded failure cause.
//! When the record says the tool is unfinished and no worker holds the lock,
//! the launcher itself runs the worker in the foreground,
//! which installs the record's tools and links them as `chromapm install` would.
//! Why:
//! The owner decided on 2026-12-31 ("Wait and say so") that a tool started while its download runs prints one line,
//! waits for the download,
//! and then runs,
//! and ends with the reason when the download fails.
//! The wait has no deadline of its own:
//! the download has one (the HTTP client's idle and total timeouts),
//! and a worker that dies releases the lock.
//! The record's lock is the event waited on;
//! no question is repeated in a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type WaitForDownload =
//!   | { kind: 'noRecord' }
//!   | { kind: 'ready' }
//!   | { kind: 'failed'; reason: string };
//! export function waitForTheDownload(record: LaunchRecord): WaitForDownload
//! ```

/// Imports `fs` from `std`,
/// for reading the lock file's text and opening the record lock.
use std::fs;
/// Imports `File` and `OpenOptions` from `std::fs`,
/// for the lock handle the wait blocks on.
use std::fs::{
    File,
    OpenOptions,
};
/// Imports `Path` from `std::path`,
/// for the record's paths.
use std::path::Path;

/// Imports the fetch record's type,
/// its state,
/// the tool row,
/// and the path readers.
use super::super::fetch_record::{
    FetchState,
    FetchTool,
    fetch_record_path,
    read_fetch_record,
    record_lock_path,
};
/// Imports the worker entry point,
/// which runs in the foreground when the worker died.
use super::super::fetch_worker::run_fetch_worker;
/// Imports the lock digest and lock parser,
/// so the fetch record path is computed from the same lock bytes as `install`.
use super::super::lock::{
    lock_digest,
    parse_lock,
};
/// Imports the environment view,
/// the scope kinds,
/// the scope builders
/// and the scope type.
use super::super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
    repo_scope,
};
/// Imports the launcher record the missing program came from.
use super::LaunchRecord;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The answer of waiting for a missing program's background download.
/// Why:
/// The launcher reports a missing program as before when no fetch names it,
/// looks for the program again when the download finished,
/// and prints the cause when the download failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitForDownload =
///   | { kind: 'noRecord' }
///   | { kind: 'ready' }
///   | { kind: 'failed'; reason: string };
/// ```
pub(super) enum WaitForDownload {
    /// No fetch record names this tool.
    NoRecord,
    /// The download finished,
    /// or the record is gone,
    /// so the launcher recomputes the program path.
    Ready,
    /// The download failed,
    /// and the sentence says why.
    Failed(
        /// The sentence naming the tool,
        /// its version and the recorded cause.
        String,
    ),
}

/// What:
/// The `FetchTool` row of `tool_id` in the record at `record_path`,
/// or `None` when the record or its row is not there.
/// Why:
/// A record holds several tools and this launcher is about one of them;
/// a missing record or row means nothing is being fetched for this tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fetchTool(recordPath: string, toolId: string): FetchTool | undefined
/// ```
fn fetch_tool(
    record_path: &Path,
    tool_id: &str,
) -> Option<FetchTool> {
    let record = read_fetch_record(record_path)?;
    return record
        .tools
        .into_iter()
        .find(|tool| return tool.id == tool_id);
}

/// What:
/// The failure sentence for `tool`:
/// the tool id and version and the cause the record holds.
/// Why:
/// The recorded cause is what the decision promises the call ends with,
/// and the fallback matches `fetch status` when the cause is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureText(tool: FetchTool): string {
///   return `${tool.id} ${tool.version} could not be downloaded: ${tool.cause ?? 'no cause was recorded'}`;
/// }
/// ```
fn failure_text(tool: &FetchTool) -> String {
    return format!(
        "{} {} could not be downloaded: {}",
        tool.id,
        tool.version,
        tool.cause.as_deref().unwrap_or("no cause was recorded")
    );
}

/// What:
/// The record's lock file opened for this process,
/// created only when `create` is set.
/// Why:
/// The fetch record lock is the event the launcher waits on:
/// blocking on it ends when the worker releases it,
/// and opening without creating keeps a locked wait from leaving a lock file a finished worker removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openRecordLock(recordPath: string, create: boolean): File | undefined
/// ```
fn open_record_lock(
    record_path: &Path,
    create: bool,
) -> Result<Option<File>, String> {
    let lock_path = record_lock_path(record_path);
    let opened = OpenOptions::new()
        .create(create)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path);
    return match opened {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "cannot open the fetch record lock {}: {error}",
            shown_in_a_sentence(&lock_path)
        )),
    };
}

/// What:
/// Decides what the launcher does while `lock_file` is held:
/// runs the worker in the foreground when the tool is still unfinished,
/// says the cause when it failed,
/// and lets the launcher look for the program when the record is gone or done.
/// Why:
/// Holding the record lock means no worker holds it,
/// so an unfinished tool's worker died and the launcher must start the install itself
/// instead of waiting for an event that will never come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settle(recordPath: string, env: EnvMap, lockFile: File, toolId: string): WaitForDownload
/// ```
fn settle(
    record_path: &Path,
    env: &EnvMap,
    lock_file: File,
    tool_id: &str,
) -> WaitForDownload {
    let Some(tool) = fetch_tool(record_path, tool_id) else {
        return WaitForDownload::Ready;
    };
    return match tool.state {
        FetchState::Done => WaitForDownload::Ready,
        FetchState::Failed => WaitForDownload::Failed(failure_text(&tool)),
        FetchState::Waiting | FetchState::Downloading => {
            run_fetch_worker(record_path, env, Some(lock_file));
            let Some(after) = fetch_tool(record_path, tool_id) else {
                return WaitForDownload::Ready;
            };
            return match after.state {
                FetchState::Done => WaitForDownload::Ready,
                FetchState::Failed => WaitForDownload::Failed(failure_text(&after)),
                FetchState::Waiting | FetchState::Downloading => WaitForDownload::Failed(format!(
                    "{} {} did not finish downloading after the worker ended",
                    after.id, after.version
                )),
            };
        }
    };
}

/// What:
/// The record path for the scope and lock `record` names,
/// or `None` when the scope cannot be built or the lock cannot be parsed.
/// Why:
/// A launcher whose lock is unreadable reports the missing program as before;
/// it does not invent a download.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordPathOf(record: LaunchRecord, env: EnvMap): string | undefined
/// ```
fn record_path_of(
    record: &LaunchRecord,
    env: &EnvMap,
) -> Option<std::path::PathBuf> {
    let root = record.lock_file.parent()?;
    let scope: Scope = match record.scope {
        ScopeKind::Repo => repo_scope(root, env).ok()?,
        ScopeKind::Global => global_scope(env).ok()?,
    };
    let lock_text = fs::read_to_string(&record.lock_file).ok()?;
    let label: String = shown_in_a_sentence(&record.lock_file);
    let parsed = parse_lock(record.scope, &lock_text, &label).ok()?;
    return Some(fetch_record_path(&scope, &lock_digest(&parsed.lock)));
}

/// What:
/// Waits for the background download of `record`'s tool when one is under way,
/// and answers what the launcher should do next.
/// Why:
/// Called only when the launcher found no program,
/// so a normal start of an installed tool reads nothing here and keeps its speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waitForTheDownload(record: LaunchRecord): WaitForDownload {
///   const env = EnvMap.fromProcess();
///   const recordPath = recordPathOf(record, env);
///   if (!recordPath) return { kind: 'noRecord' };
///   const tool = fetchTool(recordPath, record.tool_id);
///   if (!tool) return { kind: 'noRecord' };
///   if (tool.state === 'done') return { kind: 'ready' };
///   if (tool.state === 'failed') return { kind: 'failed', reason: failureText(tool) };
///   say(`chromapm: waiting for ${tool.id} ${tool.version} to download`);
///   const file = openRecordLock(recordPath);
///   tryLockOrBlock(file);
///   return settle(recordPath, env, file, record.tool_id);
/// }
/// ```
pub(super) fn wait_for_the_download(record: &LaunchRecord) -> WaitForDownload {
    let env: EnvMap = EnvMap::from_process();
    let Some(record_path) = record_path_of(record, &env) else {
        return WaitForDownload::NoRecord;
    };
    let Some(tool) = fetch_tool(&record_path, &record.tool_id) else {
        return WaitForDownload::NoRecord;
    };
    match tool.state {
        FetchState::Done => return WaitForDownload::Ready,
        FetchState::Failed => return WaitForDownload::Failed(failure_text(&tool)),
        FetchState::Waiting | FetchState::Downloading => {}
    }
    crate::notices::say(&format!(
        "chromapm: waiting for {} {} to download",
        tool.id, tool.version
    ));
    let file = match open_record_lock(&record_path, false) {
        Ok(Some(file)) => file,
        Ok(None) => {
            let Some(after) = fetch_tool(&record_path, &record.tool_id) else {
                return WaitForDownload::Ready;
            };
            match after.state {
                FetchState::Done => return WaitForDownload::Ready,
                FetchState::Failed => return WaitForDownload::Failed(failure_text(&after)),
                FetchState::Waiting | FetchState::Downloading => {
                    match open_record_lock(&record_path, true) {
                        Ok(Some(file)) => file,
                        Ok(None) => return WaitForDownload::Ready,
                        Err(reason) => return WaitForDownload::Failed(reason),
                    }
                }
            }
        }
        Err(reason) => return WaitForDownload::Failed(reason),
    };
    // What:     Linux and macOS take the record lock with `flock`, and Windows with `LockFileEx`; `File::lock` blocks
    //           on all three and the system releases the lock when the worker dies.
    // Why:      One blocking wait serves every platform without a timer or a repeated question.
    let held: Result<(), String> = match file.try_lock() {
        Ok(()) => Ok(()),
        Err(fs::TryLockError::WouldBlock) => match file.lock() {
            Ok(()) => Ok(()),
            Err(error) => Err(format!(
                "cannot wait for the fetch record lock {}: {error}",
                shown_in_a_sentence(&record_lock_path(&record_path))
            )),
        },
        Err(fs::TryLockError::Error(error)) => Err(format!(
            "cannot take the fetch record lock {}: {error}",
            shown_in_a_sentence(&record_lock_path(&record_path))
        )),
    };
    if let Err(reason) = held {
        return WaitForDownload::Failed(reason);
    }
    return settle(&record_path, &env, file, &record.tool_id);
}

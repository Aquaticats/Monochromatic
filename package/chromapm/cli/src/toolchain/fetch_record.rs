//! What:
//! One background fetch record per folder and lock digest,
//! stored under `<data home>/monochromatic-dev/chromapm/fetches/`:
//! the tools it covers,
//! each tool's state and failure cause,
//! the worker process number and the retry time after a failure.
//! Why:
//! The synchronous face of `install --background` only writes the record and starts its worker,
//! and `fetch status`,
//! `install` and `list` read the same file,
//! so the format and the path live in one module.
//! The retry delay starts at 30 seconds and is capped at one hour
//! (`doc/planning/the-git-wrapper-knows-only-chromapm.md`,
//! "The install command").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FetchState = 'waiting' | 'downloading' | 'done' | 'failed';
//! export type FetchRecord = { folder: string; lockDigest: string; tools: FetchTool[]; workerPid: number; attempts: number; nextAttemptUnixSeconds: number };
//! export function fetchRecordPath(scope: Scope, lockDigest: string): string;
//! ```

/// Imports `fs` from `std`,
/// for making the record's folder and reading it.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `SystemTime` and `UNIX_EPOCH` from `std::time`,
/// for the retry time measured in seconds.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Imports `Deserialize` and `Serialize` from `serde`,
/// for the record's JSON form.
use serde::{
    Deserialize,
    Serialize,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `sha256_hex` from `super::hash`.
use super::hash::sha256_hex;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports `write_atomically` from `super::util`.
use super::util::write_atomically;

/// The folder under the tool state directory that holds the records.
pub const FETCH_RECORDS_FOLDER: &str = "fetches";

/// The first wait before a failed fetch is tried again,
/// in seconds,
/// from the plan's install command section.
pub const FIRST_RETRY_DELAY_SECONDS: u64 = 30;

/// The longest wait before a failed fetch is tried again,
/// in seconds.
pub const LONGEST_RETRY_DELAY_SECONDS: u64 = 3600;

/// What:
/// The state of one tool in a fetch record.
/// Why:
/// `fetch status` prints these four words,
/// and the worker changes one tool at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchState = 'waiting' | 'downloading' | 'done' | 'failed';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FetchState {
    /// The tool is queued for the worker.
    Waiting,
    /// The worker is downloading or installing the tool.
    Downloading,
    /// The tool is installed at its locked version.
    Done,
    /// The fetch failed;
    /// `cause` holds why.
    Failed,
}

/// The text `fetch status` and `list` print for one state.
pub fn state_word(state: FetchState) -> &'static str {
    return match state {
        FetchState::Waiting => "waiting",
        FetchState::Downloading => "downloading",
        FetchState::Done => "done",
        FetchState::Failed => "failed",
    };
}

/// What:
/// One locked tool the record tracks.
/// Why:
/// A record may cover several missing tools,
/// and each one fails or finishes on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchTool = { id: string; version: string; state: FetchState; cause?: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FetchTool {
    /// The tool id of the lock row.
    pub id: String,
    /// The locked version to download.
    pub version: String,
    /// Where the tool stands now.
    pub state: FetchState,
    /// The last failure's cause,
    /// when `state` is `failed`.
    pub cause: Option<String>,
}

/// What:
/// One folder and lock digest's fetch record.
/// Why:
/// The record is written before the worker starts and read by status,
/// install and list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchRecord = { folder: string; lockDigest: string; tools: FetchTool[]; workerPid: number; attempts: number; nextAttemptUnixSeconds: number };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FetchRecord {
    /// The folder the scope's root is at.
    pub folder: String,
    /// Whether the record belongs to the machine-global scope.
    pub global: bool,
    /// The lock digest the record belongs to.
    pub lock_digest: String,
    /// The tools being fetched.
    pub tools: Vec<FetchTool>,
    /// The worker's process number,
    /// or 0 when no worker holds the record.
    pub worker_pid: u32,
    /// How many attempts failed in a row,
    /// which sets the next delay.
    pub attempts: u32,
    /// The Unix second before which `list` does not retry a failed record,
    /// or 0.
    pub next_attempt_unix_seconds: u64,
}

/// What:
/// The path of the record for `scope` and `lock_digest`.
/// Why:
/// One address is computed from the folder and lock digest alone,
/// so `install`,
/// `fetch status` and `list` find the same file whichever started the fetch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fetchRecordPath(scope: Scope, lockDigest: string): string {
///   const folderHash = sha256Hex(Buffer.from(scope.root));
///   return join(scope.stateDir, 'fetches', `${folderHash}-${lockDigest.replace(/^sha256:/, '')}.json`);
/// }
/// ```
pub fn fetch_record_path(
    scope: &Scope,
    lock_digest: &str,
) -> PathBuf {
    let folder_text: String = scope.root.to_string_lossy().into_owned();
    let folder_hash: String = sha256_hex(folder_text.as_bytes());
    let digest_text: &str = lock_digest.strip_prefix("sha256:").unwrap_or(lock_digest);
    return scope
        .state_dir
        .join(FETCH_RECORDS_FOLDER)
        .join(format!("{folder_hash}-{digest_text}.json"));
}

/// The lock file path beside `record_path`,
/// which guards the record's read and write.
pub fn record_lock_path(record_path: &Path) -> PathBuf {
    let mut name: std::ffi::OsString = record_path.as_os_str().to_os_string();
    name.push(".lock");
    return PathBuf::from(name);
}

/// The log file path beside `record_path`,
/// where the worker's output is appended.
pub fn record_log_path(record_path: &Path) -> PathBuf {
    let mut name: std::ffi::OsString = record_path.as_os_str().to_os_string();
    name.push(".log");
    return PathBuf::from(name);
}

/// What:
/// Reads the record at `path`,
/// or `None` when there is none or it cannot be decoded.
/// Why:
/// A missing or damaged record is no fetch to report,
/// and every caller then treats the folder as having no background work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readFetchRecord(path: string): FetchRecord | undefined
/// ```
pub fn read_fetch_record(path: &Path) -> Option<FetchRecord> {
    let text: String = fs::read_to_string(path).ok()?;
    return serde_json::from_str(&text).ok();
}

/// What:
/// Writes the record atomically,
/// creating its folder.
/// Why:
/// `install` and the worker can update the same record,
/// and an atomic rename keeps readers from seeing half a JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeFetchRecord(path: string, record: FetchRecord): void
/// ```
pub fn write_fetch_record(
    path: &Path,
    record: &FetchRecord,
) -> Result<(), ToolchainError> {
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the fetch record folder {}: {error}",
            crate::a_path_in_a_printed_line::shown_in_a_sentence(parent)
        )));
    }
    let mut text: String = match serde_json::to_string_pretty(record) {
        Ok(written) => written,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot encode the fetch record: {error}"
            )));
        }
    };
    text.push('\n');
    return write_atomically(path, text.as_bytes());
}

/// What:
/// The overall state of a record:
/// downloading while any tool downloads,
/// waiting while any tool waits,
/// failed while any tool failed,
/// and done otherwise.
/// Why:
/// The record's word is printed beside the folder and decides whether `list` retries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function overallState(record: FetchRecord): FetchState
/// ```
pub fn overall_state(record: &FetchRecord) -> FetchState {
    let mut any_waiting: bool = false;
    let mut any_failed: bool = false;
    for tool in &record.tools {
        match tool.state {
            FetchState::Downloading => return FetchState::Downloading,
            FetchState::Waiting => any_waiting = true,
            FetchState::Failed => any_failed = true,
            FetchState::Done => {}
        }
    }
    if any_waiting {
        return FetchState::Waiting;
    }
    if any_failed {
        return FetchState::Failed;
    }
    return FetchState::Done;
}

/// What:
/// The wait after the `attempts`-th failed attempt,
/// in seconds.
/// Why:
/// The plan fixes the first wait at 30 seconds and the cap at one hour,
/// and doubling starts from the first attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryDelaySeconds(attempts: number): number {
///   let delay = FIRST_RETRY_DELAY_SECONDS;
///   for (let index = 1; index < attempts; index += 1) delay = Math.min(delay * 2, LONGEST_RETRY_DELAY_SECONDS);
///   return delay;
/// }
/// ```
pub fn retry_delay_seconds(attempts: u32) -> u64 {
    let mut delay: u64 = FIRST_RETRY_DELAY_SECONDS;
    let rounds: u32 = attempts.saturating_sub(1);
    for _round in 0..rounds {
        if delay >= LONGEST_RETRY_DELAY_SECONDS {
            return LONGEST_RETRY_DELAY_SECONDS;
        }
        delay = (delay * 2).min(LONGEST_RETRY_DELAY_SECONDS);
    }
    return delay;
}

/// The current Unix second.
pub fn unix_now_seconds() -> u64 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(span) => span.as_secs(),
        Err(_) => 0,
    };
}

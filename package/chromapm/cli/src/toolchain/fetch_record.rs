//! What:
//! One background fetch record per folder and lock digest,
//! stored under `<data home>/monochromatic-dev/chromapm/fetches/`:
//! the tools it covers,
//! each tool's state and failure cause,
//! and the worker process number.
//! Why:
//! The synchronous face of `install --background` only writes the record and starts its worker,
//! and `fetch status`,
//! `install` and `list` read the same file,
//! so the format and the path live in one module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FetchState = 'waiting' | 'downloading' | 'done' | 'failed';
//! export type FetchRecord = { folder: string; global: boolean; tools: FetchTool[]; workerPid: number };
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
/// The state of the copied folder's pnpm relink in a fetch record.
/// Why:
/// The worker records whether the relink is waiting,
/// running,
/// done or failed,
/// and the next install retries an unfinished relink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchRelink = { state: FetchState; cause?: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FetchRelink {
    /// Where the relink stands now.
    pub state: FetchState,
    /// The last failure's cause,
    /// when `state` is `failed`.
    pub cause: Option<String>,
}

/// What:
/// The word `fetch status` prints for the relink's state.
/// Why:
/// A relink is not a download,
/// so its running state is called running rather than downloading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relinkStateWord = (state: FetchState) => state === 'downloading' ? 'running' : stateWord(state);
/// ```
pub fn relink_state_word(state: FetchState) -> &'static str {
    return match state {
        FetchState::Waiting => "waiting",
        FetchState::Downloading => "running",
        FetchState::Done => "done",
        FetchState::Failed => "failed",
    };
}

/// What:
/// One folder and lock digest's fetch record.
/// Why:
/// The record is written before the worker starts and read by status,
/// install and list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchRecord = { folder: string; global: boolean; tools: FetchTool[]; relink?: FetchRelink; workerPid: number };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FetchRecord {
    /// The folder the scope's root is at.
    pub folder: String,
    /// Whether the record belongs to the machine-global scope.
    pub global: bool,
    /// The tools being fetched.
    pub tools: Vec<FetchTool>,
    /// The copied folder's pnpm relink,
    /// when this record carries one.
    #[serde(default)]
    pub relink: Option<FetchRelink>,
    /// The worker's process number,
    /// or 0 when no worker holds the record.
    pub worker_pid: u32,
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
    let folder_hash: String = sha256_hex(scope.root.as_os_str().as_encoded_bytes());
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

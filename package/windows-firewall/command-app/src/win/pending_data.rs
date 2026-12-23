//! What:
//!     The pending folder and fresh data file names for raised changes.
//! Why:
//!     Each change gets its own file under the person's local application folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pendingFolder(): Result<string, string>
//! export function freshDataPath(folder: string): string
//! ```

/// What:
///     `std::sync::atomic::{ AtomicU64, Ordering }` makes a fresh number for each data file name.
/// Why:
///     Two pending changes at once never share one data file.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// What:
///     `std::time::{ SystemTime, UNIX_EPOCH }` gives another unique part of the data file name.
/// Why:
///     A file name combines the time with the process number and counter.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///     `FILE_COUNTER` numbers data files made in the same millisecond.
/// Why:
///     Two changes in one process never share one data file name.
static FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///     `pending_folder` returns `%LOCALAPPDATA%\wfwc\pending`.
/// Why:
///     The pending data files live where only this user can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pendingFolder(): string { return path.join(process.env.LOCALAPPDATA, 'wfwc', 'pending'); }
/// ```
pub(super) fn pending_folder() -> Result<std::path::PathBuf, String> {
    let base: Option<std::ffi::OsString> = std::env::var_os("LOCALAPPDATA");
    let Some(folder) = base else {
        return Err("cannot find your local application folder".to_string());
    };
    return Ok(std::path::PathBuf::from(folder)
        .join("wfwc")
        .join("pending"));
}

/// What:
///     `fresh_data_path` builds a new data file path inside the pending folder.
/// Why:
///     Each confirmed change gets its own data file and result file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshDataPath(folder: string): string { return path.join(folder, `change-${Date.now()}-${process.pid}-${counter++}.json`); }
/// ```
pub(super) fn fresh_data_path(folder: &std::path::Path) -> std::path::PathBuf {
    let millis: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| return duration.as_millis())
        .unwrap_or(0);
    let counter: u64 = FILE_COUNTER.fetch_add(1, Ordering::SeqCst);
    let process_id: u32 = std::process::id();
    let name: String = format!("change-{millis}-{process_id}-{counter}.json");
    return folder.join(name);
}

//! What:
//!  Marker-file waits and optional text reads for scenario hooks and logs.
//! Why:
//!  Scenarios wait until a hook writes a marker,
//!  stop when the watched process settles,
//!  and read logs that may not exist yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { pathExists, readOptionalText, waitForMarker } from './process-fixture.ts';
//! ```

/// Import the filesystem and error types used by the marker helpers.
/// What:
///     `fs` reads metadata and bytes and `io` names the error kinds.
/// Why:
///     A missing path is a false or empty answer while every other refusal is returned as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access, readFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `io` is the standard input/output module,
///  which holds `io::Error` and its `ErrorKind` categories.
///  Its sibling `std::fs` above holds the metadata and read calls whose failures it carries.
/// Why:
///  the marker helpers below treat only `ErrorKind::NotFound` as a false or empty answer,
///  and return every other refusal as the `io::Error` it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (error.code === 'ENOENT') return false; throw error;
/// ```
use std::io;

/// Import path borrowing for marker paths and error messages.
/// What:
///     `Path` borrows the caller's marker path.
/// Why:
///     The helpers never store the path beyond the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerPath = string;
/// ```
use std::path::Path;

/// Import the duration type for the marker timeout.
/// What:
///     `Duration` carries the caller's millisecond bound.
/// Why:
///     The wait never runs past the deadline the caller gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeoutMs: number;
/// ```
use std::time::Duration;

/// Import the errno names used to spell the captured filesystem refusals.
/// What:
///     `Errno::NOENT`,
/// `ACCESS`,
/// `NOTDIR` and `ISDIR` name the four refusals the TypeScript errors spell.
/// Why:
///     The captured rejection messages use words rather than raw numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code // 'ENOENT' | 'EACCES' | 'ENOTDIR' | 'EISDIR'
/// ```
use rustix::io::Errno;

/// What:
///  How long the marker poll waits between checks.
/// Why:
///  The TypeScript `MARKER_POLL_MS` constant is ten milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_POLL_MS = 10;
/// ```
const MARKER_POLL_MILLIS: u64 = 10;

/// What:
///  What a marker wait observed.
/// Why:
///  Callers branch on the three exact words the TypeScript promise resolves with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerWaitResult = 'marker' | 'settled' | 'timeout';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkerWait {
    /// The marker file exists.
    Marker,
    /// The watched process settled before the marker appeared.
    Settled,
    /// The timeout passed before either happened.
    Timeout,
}

/// Methods for reading a marker wait's captured word.
impl MarkerWait {
    /// What:
    ///  Return the exact lowercase word the TypeScript wait resolves with.
    /// Why:
    ///  Captured marker fixtures compare the returned words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await waitForMarker(...) // 'marker' | 'settled' | 'timeout'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Marker => "marker",
            Self::Settled => "settled",
            Self::Timeout => "timeout",
        };
    }
}

/// What:
///  Build the Node-style message for a refused filesystem call.
/// Why:
///  The captured rejection cases compare the message text of `EISDIR` and `ENOTDIR`,
///  and the helpers return `Result<_, String>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `ENOTDIR: not a directory, access '${path}'`
/// ```
fn node_filesystem_error_text(
    error: &io::Error,
    operation: &str,
    path: &Path,
) -> String {
    let display_path = path.display();
    let code: i32 = match error.raw_os_error() {
        Some(found) => found,
        None => return error.to_string(),
    };
    return match Errno::from_raw_os_error(code) {
        Errno::NOENT => format!("ENOENT: no such file or directory, {operation} '{display_path}'"),
        Errno::ACCESS => format!("EACCES: permission denied, {operation} '{display_path}'"),
        Errno::NOTDIR => format!("ENOTDIR: not a directory, {operation} '{display_path}'"),
        Errno::ISDIR => String::from("EISDIR: illegal operation on a directory, read"),
        _ => error.to_string(),
    };
}

/// What:
///  Report whether a path exists,
///  treating only `ENOENT` as absence.
/// Why:
///  The TypeScript `pathExists` catches `ENOENT` and rethrows every other error,
///  including `ENOTDIR` for a path below a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function pathExists(path: string): Promise<boolean> {
///   try { await access(path); return true; }
///   catch (error) { if (error.code === 'ENOENT') return false; throw error; }
/// }
/// ```
pub fn path_exists(path: &Path) -> Result<bool, String> {
    return match fs::metadata(path) {
        Ok(_metadata) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(node_filesystem_error_text(&error, "access", path)),
    };
}

/// What:
///  Read a text file that may not exist yet,
///  returning empty text for `ENOENT`.
/// Why:
///  The TypeScript `readOptionalText` treats a missing log as empty and errors on other refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function readOptionalText(path: string): Promise<string> {
///   try { return await readFile(path, 'utf8'); }
///   catch (error) { if (error.code === 'ENOENT') return ''; throw error; }
/// }
/// ```
pub fn read_optional_text(path: &Path) -> Result<String, String> {
    return match fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(node_filesystem_error_text(&error, "open", path)),
    };
}

/// What:
///  Wait until a marker exists,
///  the watched process settles,
///  or the timeout passes.
/// Why:
///  A hook barrier waits for the hook's marker while the process it watches may exit early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function waitForMarker({ path, timeoutMs, isSettled }): Promise<'marker' | 'settled' | 'timeout'> {
///   const deadline = performance.now() + timeoutMs;
///   for (;;) {
///     if (await pathExists(path)) return 'marker';
///     if (isSettled?.() === true) return 'settled';
///     if (performance.now() >= deadline) return 'timeout';
///     await sleep(MARKER_POLL_MS);
///   }
/// }
/// ```
pub async fn wait_for_marker(
    path: &Path,
    timeout: Duration,
    is_settled: Option<&dyn Fn() -> bool>,
) -> Result<MarkerWait, String> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        if path_exists(path)? {
            return Ok(MarkerWait::Marker);
        }
        if let Some(settled) = is_settled
            && settled()
        {
            return Ok(MarkerWait::Settled);
        }
        if tokio::time::Instant::now() >= deadline {
            return Ok(MarkerWait::Timeout);
        }
        tokio::time::sleep(Duration::from_millis(MARKER_POLL_MILLIS)).await;
    }
}

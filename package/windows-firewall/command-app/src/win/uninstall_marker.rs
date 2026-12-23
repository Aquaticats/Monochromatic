//! What:
//!     The small file that marks a removal which stopped before finishing.
//! Why:
//!     Every other command and doctor stop saying wfwc is whole until removal finishes,
//!     and running `wfwc uninstall` again finds the same marker and finishes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function markerPath(): string
//! export function isRemovalPending(): boolean
//! export function markRemovalStarted(): Result<void, string>
//! export function clearRemovalMarker(): Result<void, string>
//! ```

/// What:
///     `std::path::PathBuf` owns the marker path outside the protected data folder.
/// Why:
///     An ordinary user must be able to see that removal did not finish.
use std::path::PathBuf;

/// What:
///     `MARKER_FILE_NAME` is the file under ProgramData that marks an unfinished removal.
/// Why:
///     It lives beside the wfwc data folder, not inside it, so every user can read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FILE_NAME = 'wfwc-uninstall-in-progress';
/// ```
const MARKER_FILE_NAME: &str = "wfwc-uninstall-in-progress";
/// What:
///     `MARKER_TEXT` is the content written to the marker.
/// Why:
///     A non-empty file is the sign; the text keeps the file human readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_TEXT = 'wfwc removal did not finish; run wfwc uninstall again';
/// ```
const MARKER_TEXT: &str = "wfwc removal did not finish; run wfwc uninstall again";

/// What:
///     `marker_path` returns the full path of the unfinished-removal marker.
/// Why:
///     Every read,
///     write and delete uses this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerPath(): string
/// ```
pub fn marker_path() -> PathBuf {
    let base: PathBuf = match std::env::var_os("ProgramData") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from(r"C:\ProgramData"),
    };
    return base.join(MARKER_FILE_NAME);
}

/// What:
///     `is_removal_pending` says whether an incomplete removal marker is on the PC.
/// Why:
///     Setup and other commands refuse to claim wfwc is whole while this file exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRemovalPending(): boolean { return fs.existsSync(markerPath()); }
/// ```
pub fn is_removal_pending() -> bool {
    return marker_path().exists();
}

/// What:
///     `mark_removal_started` writes the marker before the first change of removal.
/// Why:
///     A kill after this point leaves a sign that removal must finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markRemovalStarted(): Result<void, string>
/// ```
pub fn mark_removal_started() -> Result<(), String> {
    let path: PathBuf = marker_path();
    if path.exists() {
        return Ok(());
    }
    std::fs::write(path.as_path(), MARKER_TEXT)
        .map_err(|error| return format!("cannot write the unfinished-removal marker: {error}"))?;
    return Ok(());
}

/// What:
///     `clear_removal_marker` deletes the marker after every removal step finished.
/// Why:
///     A failed removal keeps the marker so the next run still sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearRemovalMarker(): Result<void, string>
/// ```
pub fn clear_removal_marker() -> Result<(), String> {
    let path: PathBuf = marker_path();
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "cannot delete the unfinished-removal marker: {error}"
            ));
        }
    }
}

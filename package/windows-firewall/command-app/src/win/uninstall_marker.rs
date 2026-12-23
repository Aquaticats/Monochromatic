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
///     It lives beside the wfwc data folder,
///     not inside it,
///     so every user can read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FILE_NAME = 'wfwc-uninstall-in-progress';
/// ```
const MARKER_FILE_NAME: &str = "wfwc-uninstall-in-progress";
/// What:
///     `MARKER_TEXT` is the content written to the marker.
/// Why:
///     A non-empty file is the sign;
///     the text keeps the file human readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_TEXT = 'wfwc removal did not finish; run wfwc uninstall again';
/// ```
const MARKER_TEXT: &str = "wfwc removal did not finish; run wfwc uninstall again";
/// What:
///     `SNAPSHOT_FILE_NAME` holds the decision counts a killed removal left to finish.
/// Why:
///     The service is stopped after a kill and an ordinary user cannot read its protected state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_FILE_NAME = 'wfwc-uninstall-state.json';
/// ```
const SNAPSHOT_FILE_NAME: &str = "wfwc-uninstall-state.json";

/// What:
///     `RemovalSnapshot` is the plain decision count written at the start of removal.
/// Why:
///     A retry shows the same count and warning after a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalSnapshot = { decisions: number; ending: number; outboundBlocked: boolean };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RemovalSnapshot {
    /// How many decisions existed when removal started.
    pub decisions: usize,
    /// How many of them ended by themselves.
    pub ending: usize,
    /// Whether Windows blocks outgoing traffic by default.
    pub outbound_blocked: bool,
}

/// What:
///     `snapshot_path` returns the readable decision count file beside the marker.
/// Why:
///     Both writing and reading the snapshot use this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotPath(): string
/// ```
fn snapshot_path() -> PathBuf {
    let base: PathBuf = match std::env::var_os("ProgramData") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from(r"C:\ProgramData"),
    };
    return base.join(SNAPSHOT_FILE_NAME);
}

/// What:
///     `write_removal_snapshot` saves the decision counts before removal changes anything.
/// Why:
///     A kill after the service stops still lets a retry show the real count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRemovalSnapshot(snapshot: RemovalSnapshot): void
/// ```
pub fn write_removal_snapshot(snapshot: RemovalSnapshot) {
    let Ok(text) = serde_json::to_string(&snapshot) else {
        return;
    };
    let _ = std::fs::write(snapshot_path().as_path(), text);
}

/// What:
///     `read_removal_snapshot` reads the saved counts of an unfinished removal.
/// Why:
///     Inventory uses them when the service and firewall cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRemovalSnapshot(): RemovalSnapshot | undefined
/// ```
pub fn read_removal_snapshot() -> Option<RemovalSnapshot> {
    let text: String = std::fs::read_to_string(snapshot_path().as_path()).ok()?;
    return serde_json::from_str(text.as_str()).ok();
}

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
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot delete the unfinished-removal marker: {error}"
            ));
        }
    }
    let _ = std::fs::remove_file(snapshot_path().as_path());
    return Ok(());
}

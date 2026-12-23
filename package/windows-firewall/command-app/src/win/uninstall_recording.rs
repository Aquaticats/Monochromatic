//! What:
//!     Remembering whether Windows already recorded refused connections before setup switched it on,
//!     and restoring that setting when wfwc is removed.
//! Why:
//!     Setup changes Windows' audit policy,
//!     so removal must put it back when setup turned it on and leave it when it was already on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rememberRecordingBeforeSetup(): void
//! export function restoreRecordingAfterRemoval(): string | undefined
//! ```

/// What:
///     `std::path::PathBuf` owns the marker path inside the service data folder.
/// Why:
///     The data folder is removed with everything else,
///     so the note goes with it.
use std::path::PathBuf;

/// What:
///     `RECORDING_MARKER_NAME` is the file under the share of ProgramData that holds the earlier audit state.
/// Why:
///     Setup writes it once and removal reads it before deleting the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDING_MARKER_NAME = 'wfwc/recording-was-on-before-setup';
/// ```
const RECORDING_MARKER_NAME: &str = "recording-was-on-before-setup";

/// What:
///     `recording_marker_path` returns the note's path under ProgramData.
/// Why:
///     Setup and removal use the same path to remember and restore recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordingMarkerPath(): string
/// ```
fn recording_marker_path() -> PathBuf {
    let base: PathBuf = match std::env::var_os("ProgramData") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from(r"C:\ProgramData"),
    };
    return base.join("wfwc").join(RECORDING_MARKER_NAME);
}

/// What:
///     `remember_recording_before_setup` writes `on` or `off` once before setup changes recording.
/// Why:
///     Removal then knows whether to switch recording off again or leave it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberRecordingBeforeSetup(): void
/// ```
pub fn remember_recording_before_setup() {
    let path: PathBuf = recording_marker_path();
    if path.exists() {
        return;
    }
    let was_recording: bool = wfwc_windows_access::refused_connections_recorded().unwrap_or(true);
    let text: &str = if was_recording { "on\n" } else { "off\n" };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path.as_path(), text);
}

/// What:
///     `restore_recording_after_removal` restores the earlier audit setting and says what stayed.
/// Why:
///     Setup's change to recording must go when setup made it,
///     while an older wfwc that did not remember leaves recording alone and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreRecordingAfterRemoval(): string | undefined
/// ```
pub fn restore_recording_after_removal() -> Option<String> {
    let path: PathBuf = recording_marker_path();
    let previous: Option<String> = std::fs::read_to_string(path.as_path()).ok();
    let current: bool = wfwc_windows_access::refused_connections_recorded().unwrap_or(false);
    // `match` reads the remembered state or treats an old installation as unknown.
    match previous {
        Some(text) if text.trim() == "off" => {
            if !current {
                return None;
            }
            return match wfwc_windows_access::set_refused_connections_recorded(false) {
                Ok(()) => None,
                Err(error) => Some(format!(
                    "Windows still records what it stops, because switching it off failed: {error}."
                )),
            };
        }
        Some(_) => return None,
        None => {
            if current {
                return Some(
                    "Windows still records what it stops, because an older wfwc did not remember whether it was on before."
                        .to_string(),
                );
            }
            return None;
        }
    }
}

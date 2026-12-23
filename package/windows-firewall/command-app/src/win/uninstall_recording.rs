//! What:
//!     Remembering whether Windows already recorded refused connections before setup switched it on,
//!     and restoring that setting when wfwc is removed.
//! Why:
//!     Setup changes Windows' audit policy,
//!     so removal must put it back when setup turned it on and leave it when it was already on,
//!     and an ordinary user must not be able to choose that setting through a file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rememberRecordingBeforeSetup(): void
//! export function rememberCurrentRecordingState(recording: boolean): void
//! export function savedCurrentRecordingState(): boolean | undefined
//! export function restoreRecordingAfterRemoval(): string | undefined
//! ```

/// What:
///     `FORGOTTEN_NOTE` is the sentence removal shows when an older wfwc did not remember the setting.
/// Why:
///     The note says what stayed and why without naming implementation details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORGOTTEN_NOTE = 'Windows still records what it stops, because an older wfwc did not remember whether it was on before.';
/// ```
const FORGOTTEN_NOTE: &str = "Windows still records what it stops, because an older wfwc did not remember whether it was on before.";

/// What:
///     `remember_recording_before_setup` writes `on` or `off` once before setup changes recording.
/// Why:
///     Removal then knows whether to switch recording off again or leave it on,
///     reading the answer from the protected registry key rather than the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberRecordingBeforeSetup(): void
/// ```
pub fn remember_recording_before_setup() {
    if crate::win::admin_store::value_exists(crate::win::admin_store::RECORDING_MARKER_VALUE) {
        return;
    }
    let was_recording: bool = wfwc_windows_access::refused_connections_recorded().unwrap_or(true);
    let text: &str = if was_recording { "on\n" } else { "off\n" };
    let _ = crate::win::admin_store::write_string_value(
        crate::win::admin_store::RECORDING_MARKER_VALUE,
        text,
    );
}

/// What:
///     `remember_current_recording_state` saves whether setup last left Windows recording refusals.
/// Why:
///     A later mend with the service stopped reads this saved answer when Windows' policy cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberCurrentRecordingState(recording: boolean): void
/// ```
pub fn remember_current_recording_state(recording: bool) {
    let text: &str = if recording { "on" } else { "off" };
    let _ = crate::win::admin_store::write_string_value(
        crate::win::admin_store::RECORDING_STATE_VALUE,
        text,
    );
}

/// What:
///     `saved_current_recording_state` reads the recording state setup last saved.
/// Why:
///     Absent or unrecognized text gives no answer,
///     so the caller falls back to treating recording as off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function savedCurrentRecordingState(): boolean | undefined
/// ```
pub fn saved_current_recording_state() -> Option<bool> {
    let text: String =
        crate::win::admin_store::read_string_value(crate::win::admin_store::RECORDING_STATE_VALUE)?;
    // `match` reads the two words setup writes and treats anything else as no answer.
    return match text.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    };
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
    let previous: Option<String> =
        crate::win::admin_store::read_string_value(crate::win::admin_store::RECORDING_MARKER_VALUE);
    let current: bool = wfwc_windows_access::refused_connections_recorded().unwrap_or(false);
    let result: Option<String> = match previous {
        Some(text) if text.trim() == "off" => {
            if !current {
                None
            } else {
                match wfwc_windows_access::set_refused_connections_recorded(false) {
                    Ok(()) => None,
                    Err(error) => Some(format!(
                        "Windows still records what it stops, because switching it off failed: {error}."
                    )),
                }
            }
        }
        Some(_) => None,
        None => {
            if current {
                Some(FORGOTTEN_NOTE.to_string())
            } else {
                None
            }
        }
    };
    let _ = crate::win::admin_store::delete_value(crate::win::admin_store::RECORDING_MARKER_VALUE);
    let _ = crate::win::admin_store::delete_value(crate::win::admin_store::RECORDING_STATE_VALUE);
    let _ = crate::win::admin_store::delete_key_when_empty();
    return result;
}

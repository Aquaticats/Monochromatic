//! What:
//!     Reads the start bound and whole-number progress markers of one Windows exec attempt.
//! Why:
//!     The attempt runner and the Windows exec command share these readers without a use loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const startTimeout = () => Number(process.env.MVM_WINDOWS_EXEC_START_TIMEOUT_MS ?? 60000);
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each Windows exec reads its bounds from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import JavaScript's own whitespace trim.
use monochromatic_javascript_text::trim_javascript;

/// Environment variable naming the start bound of a Windows exec in milliseconds,
/// copied from `WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:15`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV = 'MVM_WINDOWS_EXEC_START_TIMEOUT_MS';
/// ```
const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV: &str = "MVM_WINDOWS_EXEC_START_TIMEOUT_MS";

/// Default longest wait for the command to start,
/// copied from `DEFAULT_START_TIMEOUT_MS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_START_TIMEOUT_MS = 60_000;
/// ```
const DEFAULT_START_TIMEOUT_MS: u64 = 60_000;

/// Read one positive whole number setting or its fallback.
pub(super) fn positive_number(
    who: &WhoAsked,
    variable: &str,
    fallback: u64,
) -> u64 {
    let value: &str = who.environment_text(variable).unwrap_or_default();
    if value.is_empty() {
        return fallback;
    }
    let Ok(number) = value.trim().parse::<f64>() else {
        return fallback;
    };
    if !number.is_finite() || number.fract() != 0.0 || number <= 0.0 || number > (u64::MAX as f64) {
        return fallback;
    }
    return number as u64;
}

/// Longest this computer waits for the session to open and the command to start.
pub(super) fn start_timeout_ms(who: &WhoAsked) -> u64 {
    return positive_number(
        who,
        WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
        DEFAULT_START_TIMEOUT_MS,
    );
}

/// Read one whole number the way JavaScript's `Number` does after trimming.
pub(super) fn parse_js_whole_number(text: &str) -> Option<i64> {
    let trimmed: &str = trim_javascript(text);
    if trimmed.is_empty() {
        return Some(0);
    }
    let Ok(number) = trimmed.parse::<f64>() else {
        return Option::None;
    };
    if !number.is_finite() || number.fract() != 0.0 {
        return Option::None;
    }
    if number < (i64::MIN as f64) || number > (i64::MAX as f64) {
        return Option::None;
    }
    return Some(number as i64);
}

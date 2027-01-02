//! What:
//!     Formats one warning line the way today's logger prints it on standard error.
//! Why:
//!     A zone failure or unreadable sizes warning keeps today's words and stream
//!     when the caller has not told the logger to drop warnings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/logger/core/src/sink/console.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The warning switches belong to the caller of this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the clock that stamps the warning line.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the timestamp formatter that writes today's ISO shape.
use crate::files_and_records_of_this_computer::spot_machine_log::format_iso_millis;

/// Format one warning line,
/// or nothing when the caller dropped warnings.
/// What:
///     `pub(crate) fn warning_line(prefix: &str, message: &str) -> Option<String>` answers nothing
///     when `MONOCHROMATIC_WARN` is `false` or `MONOCHROMATIC_LOG_CONSOLE` is `off`,
///     and otherwise today's logger line ending in a newline.
///     Its sibling is the logger itself,
/// which buffers records before writing them.
/// Why:
///     Tests that compare both programs set the suppression variables the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warningLine(prefix: string, message: string): string | undefined { ... }
/// ```
pub(crate) fn warning_line(
    prefix: &str,
    message: &str,
) -> Option<String> {
    return warning_line_for(&WhoAsked::of_this_process(), prefix, message);
}

/// Format one warning line for who asked,
/// or nothing when the caller dropped warnings.
/// What:
///     `warning_line_for` answers nothing when the caller's `MONOCHROMATIC_WARN` is `false`
///     or its `MONOCHROMATIC_LOG_CONSOLE` is `off`,
///     and otherwise today's logger line ending in a newline.
///     Its sibling `warning_line` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server keep their own logger settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warningLineFor(who, prefix, message) { ... }
/// ```
pub(crate) fn warning_line_for(
    who: &WhoAsked,
    prefix: &str,
    message: &str,
) -> Option<String> {
    let warned: &str = who
        .environment_text("MONOCHROMATIC_WARN")
        .unwrap_or_default();
    if warned == "false" {
        return None;
    }
    let destination: &str = who
        .environment_text("MONOCHROMATIC_LOG_CONSOLE")
        .unwrap_or_default();
    if destination == "off" {
        return None;
    }
    // What: the current moment in milliseconds, as the logger stamps it.
    // Why:  today's line carries the ISO time it was logged at.
    let now_ms: i64 = system_clock_ms();
    return Some(format!(
        "[warn] [{}] {prefix} {message}\n",
        format_iso_millis(now_ms)
    ));
}

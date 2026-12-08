//! What:
//!  The door over a diagnostic line's words:
//!  a debug record said only when `MONOCHROMATIC_VERBOSE` is exactly `true`,
//!  and a warning said unless `MONOCHROMATIC_WARN` is exactly `false`,
//!  each handed to the thread that writes it.
//! Why:
//!  The incumbent prints debug records only when `MONOCHROMATIC_VERBOSE=true` and warnings
//!      unless `MONOCHROMATIC_WARN=false` (`package/logger/core/src/sink/console.ts`),
//!  and its
//!      spec requires that diagnostics never corrupt a JSONL stream:
//!  each diagnostic is one
//!      complete line written in one call (`SPEC.md`,
//!  "Debug logging").
//!  The switches,
//!  the line's shape and the record of the lines this thread wrote are
//!      `the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote.rs`,
//!  which the queue's own notice about a stopped reader is written from as well,
//!  and the write is `diagnostic_lines_off_the_calling_thread.rs`,
//!  which says a line on a thread of its own so a reader that stopped draining never holds
//!      the command that said it.
//!  This file chooses the level and asks the one write;
//!  it holds no words of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const l = tagged({ tag: 'monochromatic-git-policy-cli' }); l.debug(message); l.warn(message);
//! ```

/// The one write a diagnostic line takes,
///  which the queue's own notice takes as well.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_line;
/// The current time in `toISOString` form.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::diagnostic_line;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::verbose_enabled;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::warnings_suppressed;

/// What:
///  The program's own field of a line, as the program stated it,
///  or nothing in a process that stated no words.
/// Why:
///  The name in that field is the program's,
///  so this door asks the queue's words for it and spells none itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = () => theWords()?.messagePrefix ?? '';
/// ```
fn prefix() -> &'static str {
    return crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::the_words()
        .map_or("", |words| return words.message_prefix);
}

/// What:
///  Print a debug diagnostic when verbose diagnostics are on.
///       `tag` names the function or module boundary,
///  as the incumbent's tagged loggers do.
/// Why:
///   Decisions such as "owner alive,
///  skipping" are invisible otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tagged({ tag }).debug(message);
/// ```
pub fn debug(
    tag: &str,
    message: &str,
) {
    if verbose_enabled() {
        write_line(diagnostic_line("debug", now_iso().as_str(), prefix(), tag, message).as_str());
    }
}

/// What:
///  Print a warning unless warnings are suppressed.
/// Why:
///   Conditions the user should know about that do not fail the command,
///  such as a
///       landed-capture record that could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tagged({ tag }).warn(message);
/// ```
pub fn warn(
    tag: &str,
    message: &str,
) {
    if !warnings_suppressed() {
        write_line(diagnostic_line("warn", now_iso().as_str(), prefix(), tag, message).as_str());
    }
}

/// The door's own words stay out of the release executable.
#[cfg(test)]
#[path = "debug_and_warning_lines_on_standard_error_tests.rs"]
mod tests;

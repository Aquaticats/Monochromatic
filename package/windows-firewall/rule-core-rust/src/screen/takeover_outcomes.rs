//! What:
//!     The other screens for an older wfwc:
//!     no older version,
//!     a failed plan read,
//!     a non-terminal run,
//!     a decline,
//!     the honest not-built message and the doctor words.
//! Why:
//!     Every outcome around the offer has one plain place for its words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverDeclinedScreen(): Screen
//! export function takeoverNonterminalScreen(): Screen
//! export function takeoverNotBuiltScreen(): Screen
//! ```

/// What:
///     `crate::screen::takeover_refusals::warning_line` builds one warning-styled heading line.
/// Why:
///     The failure and not-built screens in this file start with one warning line,
///     so their first word carries the warning emphasis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warningLine } from './takeover_refusals.ts';
/// ```
use super::takeover_refusals::warning_line;
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and no question.
/// Why:
///     Each take-over outcome screen reports a finished or refused state
///     and asks nothing,
///     so the `Screen` carries `None` as its question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line built from text runs.
/// Why:
///     Every outcome sentence and warning heading is a `Line`,
///     so it wraps and sanitizes like every other screen line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;

/// What:
///     `takeover_no_older_screen` says no older version was found and nothing changed.
/// Why:
///     A plan that stopped finding the older version must not ask a question it cannot carry out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverNoOlderScreen(): Screen
/// ```
pub fn takeover_no_older_screen() -> Screen {
    // `None` is the absent variant of `Option`: this screen asks no question.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  No older version of wfwc was found on this PC."),
        Line::plain("  Run wfwc again."),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_failed_screen` says planning could not read what the older version has.
/// Why:
///     A failed plan read is reported plainly with what to do,
///     including when a rollback was cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverFailedScreen(detail: string): Screen
/// ```
pub fn takeover_failed_screen(detail: &str) -> Screen {
    // `.to_lowercase()` returns a new owned `String` with every letter lowercased.
    // Why: The check for the rollback note ignores how the service capitalised it.
    let lower: String = detail.to_lowercase();
    // `if lower.contains("...")` tests whether the phrase appears anywhere in the text.
    if lower.contains("rollback is in progress") {
        // `Vec::from([...])` builds the owned line list from a fixed array;
        // `warning_line` styles the first line as a warning heading.
        let lines: Vec<Line> = Vec::from([
            warning_line(
                "  A take-over was cut off and the older version is still being put back.",
            ),
            Line::plain(
                "  Ask an administrator to finish putting the older version back, then try again.",
            ),
            Line::plain("  Nothing was changed."),
        ]);
        return Screen::new(lines, None);
    }
    let lines: Vec<Line> = Vec::from([
        warning_line("  wfwc could not read what the older version has."),
        Line::plain(
            "  Try again from an administrator terminal, or ask an administrator to look at the older wfwc by hand.",
        ),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_nonterminal_screen` says what `wfwc --yes` would do and that nothing was asked.
/// Why:
///     Without a terminal no question is asked and nothing changes unless `--yes` was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverNonterminalScreen(): Screen
/// ```
pub fn takeover_nonterminal_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was asked because this is not a terminal."),
        Line::plain("  wfwc --yes takes the older version's place and does those steps."),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_declined_screen` says the older version goes on working and the next command asks again.
/// Why:
///     Saying no leaves everything as it was and asks again next time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverDeclinedScreen(): Screen
/// ```
pub fn takeover_declined_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The older wfwc goes on working."),
        Line::plain("  wfwc will ask again next time."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_doctor_unreadable_reason` is the doctor check's reason when the plan cannot be read.
/// Why:
///     Doctor tells in plain words that the older version could not be read,
///     without raw words from the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverDoctorUnreadableReason(): string
/// ```
pub fn takeover_doctor_unreadable_reason() -> String {
    // `.to_string()` copies the borrowed message into the owned `String` the signature returns.
    return "what the older wfwc keeps could not be read".to_string();
}

/// What:
///     `takeover_half_done_doctor_reason` is the doctor check's reason for an unfinished take-over.
/// Why:
///     Doctor says a take-over is half done and names the command that mends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverHalfDoneDoctorReason(): string
/// ```
pub fn takeover_half_done_doctor_reason() -> String {
    return "a take-over was begun and is half done".to_string();
}

/// What:
///     `takeover_half_done_doctor_detail` tells what to do for a half-done take-over.
/// Why:
///     Doctor's explanatory line names running wfwc to go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverHalfDoneDoctorDetail(): string
/// ```
pub fn takeover_half_done_doctor_detail() -> String {
    return "Run wfwc to go on with taking the older version's place.".to_string();
}

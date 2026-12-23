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
///     `crate::screen::takeover_refusals::warning_line` builds the emphasised warning heading.
/// Why:
///     Failure and not-built screens start with one warning line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warningLine } from './takeover_refusals.ts';
/// ```
use super::takeover_refusals::warning_line;
/// What:
///     `crate::screen::Screen` is the screen value these builders return.
/// Why:
///     These outcome screens return lines without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` builds one logical screen line from spans.
/// Why:
///     Every outcome line uses the shared wrapping and sanitizing path.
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
    let lower: String = detail.to_lowercase();
    if lower.contains("rollback is in progress") {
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
///     `takeover_not_built_screen` says honestly that this build cannot carry out a confirmed takeover.
/// Why:
///     Carrying it out is the next piece,
///     so confirming says so and changes nothing rather than claiming success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverNotBuiltScreen(): Screen
/// ```
pub fn takeover_not_built_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        warning_line("  This build cannot take the older wfwc's place yet."),
        Line::plain("  Nothing was changed."),
        Line::plain("  The older wfwc goes on working."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_not_built_message` is the error text the confirmed step reports while the next piece is absent.
/// Why:
///     The setup step and the command show the same honest sentence in one named place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverNotBuiltMessage(): string
/// ```
pub fn takeover_not_built_message() -> String {
    return "This build cannot take the older wfwc's place yet.".to_string();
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

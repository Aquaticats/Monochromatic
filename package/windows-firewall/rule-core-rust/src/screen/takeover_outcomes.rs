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
///     `program_invocation` writes the program path with quotes when spaces need them.
/// Why:
///     Screens naming the new program after an older one is installed keep its full typable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programInvocation } from './program_command.ts';
/// ```
use super::program_command::program_invocation;
/// What:
///     `crate::screen::question::takeover_put_back_question` builds the yes-or-Enter question for putting back.
/// Why:
///     The put-back screen asks in the shared question words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeoverPutBackQuestion } from './question.ts';
/// ```
use super::question::takeover_put_back_question;
/// What:
///     `crate::screen::takeover_refusals::warning_line` builds one warning-styled heading line.
/// Why:
///     Failure,
///     cut-off and not-built screens in this file start with one warning line,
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
///     and the plan's own fields choose any other screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverFailedScreen(detail: string): Screen
/// ```
pub fn takeover_failed_screen(_detail: &str) -> Screen {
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
///     `takeover_put_back_screen` says a take-over was cut off and asks whether to finish putting the older version back.
/// Why:
///     One question finishes the rollback through wfwc without sending the person to a service command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackScreen(elevated: boolean): Screen
/// ```
pub fn takeover_put_back_screen(elevated: bool) -> Screen {
    let mut lines: Vec<Line> = Vec::from([
        warning_line("  A take-over was cut off and the older version is still being put back."),
        Line::plain("  Finishing puts it back as it was."),
    ]);
    if !elevated {
        lines.push(Line::empty());
        lines.push(Line::plain(
            "  An administrator is needed to put it back. Windows asks for permission next.",
        ));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(takeover_put_back_question()));
}

/// What:
///     `takeover_put_back_nonterminal_screen` says what `wfwc --yes` would do for a cut-off take-over.
/// Why:
///     Without a terminal no question is asked and nothing changes unless `--yes` was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackNonterminalScreen(): Screen
/// ```
pub fn takeover_put_back_nonterminal_screen(program: &str) -> Screen {
    // `command` is the full path with `--yes` as the person can type it.
    let command: String = program_invocation(program, "--yes");
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was asked because this is not a terminal."),
        Line::plain(&format!(
            "  {command} finishes putting the older version back."
        )),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `takeover_put_back_declined_screen` says the older version is still only partly back and wfwc asks again.
/// Why:
///     Saying no leaves the rollback where it is without claiming the older version runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackDeclinedScreen(): Screen
/// ```
pub fn takeover_put_back_declined_screen(program: &str) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was changed."),
        Line::plain("  The older version is still being put back."),
        Line::plain(&format!("  {command} will ask again next time.")),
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
pub fn takeover_nonterminal_screen(program: &str) -> Screen {
    // `command` is the full path with `--yes` as the person can type it.
    let command: String = program_invocation(program, "--yes");
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was asked because this is not a terminal."),
        Line::plain(&format!(
            "  {command} takes the older version's place and does those steps."
        )),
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
pub fn takeover_declined_screen(program: &str) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The older wfwc goes on working."),
        Line::plain(&format!("  {command} will ask again next time.")),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `setup_still_working_screen` says a quiet first setup is still setting wfwc up.
/// Why:
///     Taking over belongs only to an older version;
///     a PC without one says what setup itself is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupStillWorkingScreen(): Screen {
///   return oneLineScreen("  Still setting up wfwc ...");
/// }
/// ```
pub fn setup_still_working_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain("  Still setting up wfwc ...")]);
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
///     `takeover_waiting_doctor_reason` is why a check has to wait while an older wfwc is on the PC.
/// Why:
///     The first line of the report names the cause and what to do,
///     so the checks that wait for it need only a few words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverWaitingDoctorReason(): string
/// ```
pub fn takeover_waiting_doctor_reason() -> String {
    return "comes after the older wfwc".to_string();
}

/// What:
///     `takeover_untouched_doctor_reason` is the doctor check's reason for an older wfwc not taken over.
/// Why:
///     Doctor names the untouched older version as the one cause and leaves dependent checks unchecked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverUntouchedDoctorReason(): string
/// ```
pub fn takeover_untouched_doctor_reason() -> String {
    return "an older wfwc is still installed".to_string();
}

/// What:
///     `takeover_untouched_doctor_detail` tells what to do for an untouched older wfwc.
/// Why:
///     Doctor's explanatory line names running wfwc to take its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverUntouchedDoctorDetail(): string
/// ```
pub fn takeover_untouched_doctor_detail(program: &str) -> String {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    return format!("Run {command} to take its place.");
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
pub fn takeover_half_done_doctor_detail(program: &str) -> String {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    return format!("Run {command} to go on with taking the older version's place.");
}

/// What:
///     `takeover_put_back_doctor_reason` is the doctor check's reason while the older version is being put back.
/// Why:
///     Doctor says plainly what is so without raw service words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackDoctorReason(): string
/// ```
pub fn takeover_put_back_doctor_reason() -> String {
    return "the older version is still being put back".to_string();
}

/// What:
///     `takeover_put_back_doctor_detail` tells what to do while the older version is being put back.
/// Why:
///     Doctor names wfwc to ask about finishing the put-back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackDoctorDetail(): string
/// ```
pub fn takeover_put_back_doctor_detail(program: &str) -> String {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    return format!("Run {command} to ask about finishing putting the older version back.");
}

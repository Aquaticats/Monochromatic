//! What:
//!     The failure,
//!     put-back and refusal screens that name the started program by its full path.
//! Why:
//!     These screens live beside the progress screens under the repository file line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverRunFailedScreen(report: TakeoverFailureReport, program: string): Screen
//! export function takeoverInterruptedScreen(program: string): Screen
//! ```

/// What:
///     `program_invocation` writes the started program path with quotes when spaces need them.
/// Why:
///     Every retry and mend line on these screens names the full path the person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programInvocation } from './program_command.ts';
/// ```
use super::program_command::program_invocation;
/// What:
///     `Screen` is the screen value these builders return.
/// Why:
///     A failed,
///     put-back or interrupted take-over ends on one `Screen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `Line` is one logical screen line built from text runs.
/// Why:
///     These screens build their lines as `Line` values so they wrap and sanitize like the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `OlderVersionState` and `TakeoverFailureReport` are the failure facts these screens read.
/// Why:
///     These screens name what failed and how the older version stands from these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderVersionState, TakeoverFailureReport } from './run_values.ts';
/// ```
use crate::screen::run_values::{
    OlderVersionState,
    TakeoverFailureReport,
};
/// What:
///     `sanitize_external` escapes outside error text so it stays on its screen line.
/// Why:
///     Failure details and reasons may come from Windows and must not change the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;

/// What:
///     `takeover_run_failed_screen` says what failed,
///     whether the older version was looked up running again,
///     and what to do when going back failed too.
/// Why:
///     A failed take-over never claims the older version came back unless the lookup found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverRunFailedScreen(report: TakeoverFailureReport): Screen
/// ```
pub fn takeover_run_failed_screen(
    report: &TakeoverFailureReport,
    program: &str,
) -> Screen {
    // `sanitize_external` keeps outside error text from changing the screen's lines.
    let detail: String = sanitize_external(report.detail.as_str());
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    // `Vec::from` starts with the failure heading and what failed.
    let mut lines: Vec<Line> = Vec::from([
        Line::plain("  Taking over the older wfwc failed."),
        Line::plain(&format!("  What failed: {detail}")),
    ]);
    if let Some(reason) = &report.reason {
        // `sanitize_external` keeps the reason sentence on its own screen lines.
        let why: String = sanitize_external(reason.person_text().as_str());
        lines.push(Line::plain(&format!("  Why: {why}")));
    }
    if report.going_back_failed {
        lines.push(Line::plain("  Putting the older version back failed too."));
        if let Some(back_reason) = &report.going_back_reason {
            // `sanitize_external` keeps the put-back reason on its own screen lines.
            let back_text: String = sanitize_external(back_reason.person_text().as_str());
            // `forward_text` is the first reason so the same sentence is not shown twice.
            let forward_text: String = report
                .reason
                .as_ref()
                .map(|reason| return sanitize_external(reason.person_text().as_str()))
                .unwrap_or_default();
            if forward_text != back_text {
                lines.push(Line::plain(&format!(
                    "  Why putting it back failed: {back_text}"
                )));
            }
        }
    }
    // `push_older_version_state` writes the honest state the lookup found for the older version.
    push_older_version_state(&mut lines, report.older);
    if report.going_back_failed {
        lines.push(Line::plain(&format!(
            "  Type {command} again to finish putting it back."
        )));
    } else if report.older == OlderVersionState::RunningAgain {
        lines.push(Line::plain(&format!("  Type {command} to try again.")));
    } else {
        lines.push(Line::plain(&format!(
            "  Type {command} again to finish putting it back."
        )));
    }
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

/// What:
///     `push_older_version_state` adds the line naming what the older-version lookup found.
/// Why:
///     Failed and unknown-ending screens both must say that looked-up state without guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushOlderVersionState(lines: Line[], older: OlderVersionState): void
/// ```
fn push_older_version_state(
    lines: &mut Vec<Line>,
    older: OlderVersionState,
) {
    // `match` writes the honest state the lookup found for the older version.
    match older {
        OlderVersionState::RunningAgain => {
            lines.push(Line::plain("  The older version is running again."));
        }
        OlderVersionState::NotRunning => {
            lines.push(Line::plain("  The older version is not running again."));
        }
        OlderVersionState::AnotherProgram => {
            lines.push(Line::plain(
                "  The service is running another program, not the older version.",
            ));
        }
        OlderVersionState::CouldNotCheck => {
            lines.push(Line::plain(
                "  wfwc could not check whether the older version is running again.",
            ));
        }
    }
}

/// What:
///     `takeover_put_back_done_screen` says putting the older version back finished and names its looked-up state.
/// Why:
///     A cut-off rollback finished through wfwc is a success and names what the lookup found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackDoneScreen(older: OlderVersionState): Screen
/// ```
pub fn takeover_put_back_done_screen(older: OlderVersionState) -> Screen {
    // `Vec::from` starts with the success line.
    let mut lines: Vec<Line> =
        Vec::from([Line::plain("  Putting the older version back finished.")]);
    if older == OlderVersionState::NotRunning {
        // A stopped old version that stayed stopped is as it was before the take-over.
        lines.push(Line::plain(
            "  The older version is stopped, as it was before the take-over.",
        ));
    } else {
        // `push_older_version_state` adds the honest line the lookup found.
        push_older_version_state(&mut lines, older);
    }
    lines.push(Line::plain("  wfwc now asks about taking its place."));
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_put_back_failed_screen` says the put-back left the older version unlike it was before.
/// Why:
///     A put-back is a success only when the older version ran if it ran and stopped if it was stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackFailedScreen(older: OlderVersionState, oldWasRunning: boolean): Screen {
///   const lines = [plain("  Putting the older version back failed.")];
///   if (!oldWasRunning && older === OlderVersionState.RunningAgain) {
///     lines.push(plain("  The older version is running again, but it was stopped before the take-over."));
///   } else {
///     pushOlderVersionState(lines, older);
///   }
///   lines.push(plain("  Type wfwc again to check what is left and go on."));
///   return screen(lines, undefined);
/// }
/// ```
pub fn takeover_put_back_failed_screen(
    older: OlderVersionState,
    old_was_running: bool,
    program: &str,
) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    let mut lines: Vec<Line> = Vec::from([Line::plain("  Putting the older version back failed.")]);
    if !old_was_running && older == OlderVersionState::RunningAgain {
        lines.push(Line::plain(
            "  The older version is running again, but it was stopped before the take-over.",
        ));
    } else {
        // `push_older_version_state` adds the state the lookup found.
        push_older_version_state(&mut lines, older);
    }
    lines.push(Line::plain(&format!(
        "  Type {command} again to check what is left and go on."
    )));
    return Screen::new(lines, None);
}

/// What:
///     `takeover_unknown_ending_screen` says the service ended without saying how.
/// Why:
///     A program that prints no ending line is not guessed to have finished or restored the older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverUnknownEndingScreen(older: OlderVersionState): Screen
/// ```
pub fn takeover_unknown_ending_screen(
    older: OlderVersionState,
    program: &str,
) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    // `Vec::from` starts with the unknown-ending heading and says what is unknown.
    let mut lines: Vec<Line> = Vec::from([
        Line::plain("  Taking over the older wfwc failed."),
        Line::plain("  wfwc could not tell how taking over ended."),
    ]);
    // `push_older_version_state` adds the line the older-version lookup found.
    push_older_version_state(&mut lines, older);
    lines.push(Line::plain(&format!(
        "  Type {command} to check what is left and go on."
    )));
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_plan_changed_screen` refuses when `takeover-plan` no longer matches what the person saw.
/// Why:
///     The raised part compares the plan again before changing anything and says so plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPlanChangedScreen(program: string): Screen
/// ```
pub fn takeover_plan_changed_screen(program: &str) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    // `Vec::from` holds the refusal lines.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  wfwc will not take over the older version."),
        Line::plain(&format!(
            "  The older wfwc has changed since you saw it. Run {command} again."
        )),
        Line::plain("  Nothing was changed."),
    ]);
    // `Screen::new` wraps the refusal without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_service_changed_screen` refuses when the service program changed before running.
/// Why:
///     The raised part runs only the wfwc-svc.exe whose fingerprint the console sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverServiceChangedScreen(program: string): Screen
/// ```
pub fn takeover_service_changed_screen(program: &str) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    // `Vec::from` holds the refusal lines.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  wfwc will not take over the older version."),
        Line::plain(&format!(
            "  The wfwc-svc.exe beside wfwc changed after you saw it. Run {command} again."
        )),
        Line::plain("  Nothing was changed."),
    ]);
    // `Screen::new` wraps the refusal without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_interrupted_screen` says the run stopped before finishing and the next program goes on.
/// Why:
///     A closed terminal,
///     Ctrl+C or a raised part that ended must leave the person knowing the next run takes it up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverInterruptedScreen(program: string): Screen
/// ```
pub fn takeover_interrupted_screen(program: &str) -> Screen {
    // `command` is the full path the person started, quoted when it has spaces.
    let command: String = program_invocation(program, "");
    // `Vec::from` holds the interruption lines.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Taking the older version's place stopped before wfwc heard how it ended."),
        Line::plain(&format!(
            "  Type {command} to go on; it says what is left and what to do."
        )),
    ]);
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

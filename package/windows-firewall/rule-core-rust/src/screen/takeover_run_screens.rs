//! What:
//!     The words shown while the older wfwc is taken over and at each way it ends:
//!     the count that moves on one line,
//!     the still-working line,
//!     the done summary and the failure screens.
//! Why:
//!     Every word the person reads during the run comes from the one screen place in rule-core.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverProgressScreen(line: TakeoverProgressLine, rollingBack: boolean): Screen | undefined
//! export function takeoverDoneScreen(plan: OlderTakeover): Screen
//! ```

/// What:
///     `crate::screen::left_alone::left_alone_counted_phrase` writes folder and rule counts apart.
/// Why:
///     The end screen names the same left-alone folders and rules as the offer and `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftAloneCountedPhrase } from './left_alone.ts';
/// ```
use super::left_alone::left_alone_counted_phrase;
/// What:
///     `program_invocation` writes the program path with quotes when spaces need them.
/// Why:
///     Failure and refusal lines name the new program by the full path the person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programInvocation } from './program_command.ts';
/// ```
use super::program_command::program_invocation;
/// What:
///     `service_start_text` writes the counting line while Windows reports the service starting.
/// Why:
///     The count and limit belong to the same progress wording as every other step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceStartText } from './takeover_service_start_text.ts';
/// ```
use super::takeover_service_start_text::service_start_text;
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and no question.
/// Why:
///     A progress line,
///     a failure screen and the end screen all return one `Screen`
///     so the console renders them through the shared path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::command_values::{ OlderTakeover, SetupStep }` are the plan and step values screens read.
/// Why:
///     The done screen reads the plan counts and the setup-step line reads the step's label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupStep } from './command_values.ts';
/// ```
use crate::screen::command_values::{
    OlderTakeover,
    SetupStep,
};
/// What:
///     `crate::screen::layout::Line` is one logical screen line built from text runs.
/// Why:
///     The progress line,
///     the still-working line and every outcome sentence are built as `Line` values
///     so they wrap and sanitize like the rest of the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::run_values::{ OlderVersionState, TakeoverFailureReport }` are the failure facts screens read.
/// Why:
///     The failure screen names what failed and how the older version stands from these plain values.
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
///     `crate::screen::setup_screens::setup_step_label` writes one setup step in the person's words.
/// Why:
///     A setup step beside the take-over is named with the same words the offer used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setupStepLabel } from './setup_screens.ts';
/// ```
use crate::screen::setup_screens::setup_step_label;
/// What:
///     `crate::screen::text::{ format_plural, sanitize_external }` speak counts and escape outside text.
/// Why:
///     The done screen counts folders and rules in speech and failure details stay on their line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_plural,
    sanitize_external,
};
/// What:
///     `crate::takeover_progress::TakeoverProgressLine` is one JSON progress object the service printed.
/// Why:
///     Each screen reads the what word and the count and total from this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine } from '../takeover_progress.ts';
/// ```
use crate::takeover_progress::TakeoverProgressLine;

/// What:
///     `DONE_KEEP_LABEL` and `DONE_LEAVE_LABEL` are the end screen's two fixed label columns.
/// Why:
///     Their equal width starts both kept and left-alone values at the same column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DONE_KEEP_LABEL = "  Kept what you decided:  ";
/// const DONE_LEAVE_LABEL = "  Left alone:             ";
/// ```
const DONE_KEEP_LABEL: &str = "  Kept what you decided:  ";
/// The second end-screen label,
/// padded to the same value column as `DONE_KEEP_LABEL`.
const DONE_LEAVE_LABEL: &str = "  Left alone:             ";
/// What:
///     `DONE_VALUE_COLUMN` is the column where every end-screen value begins.
/// Why:
///     A wrapped end-screen value continues under its own value instead of under the label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DONE_VALUE_COLUMN = DONE_KEEP_LABEL.length;
/// ```
const DONE_VALUE_COLUMN: usize = DONE_KEEP_LABEL.len();

/// What:
///     `takeover_starting_screen` says the console is waiting for the take-over to begin.
/// Why:
///     Before the service prints its first progress line the person still sees a line saying what happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverStartingScreen(): Screen
/// ```
pub fn takeover_starting_screen() -> Screen {
    // `Line::plain` holds the starting sentence that fits on one line.
    let lines: Vec<Line> = Vec::from([Line::plain("  Taking the older version's place ...")]);
    // `Screen::new` wraps the line without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_put_back_starting_screen` says the console is waiting to put the older version back.
/// Why:
///     A resumed put-back names what it is doing before the first service progress line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackStartingScreen(): Screen {
///   return oneLineScreen("  Putting the older version back ...");
/// }
/// ```
pub fn takeover_put_back_starting_screen() -> Screen {
    // `Line::plain` holds the starting sentence that fits on one line.
    let lines: Vec<Line> = Vec::from([Line::plain("  Putting the older version back ...")]);
    // `Screen::new` wraps the line without a question.
    return Screen::new(lines, None);
}

/// What:
///     `TAKEOVER_STEP_TOTAL` is the number of take-over steps the service reports.
/// Why:
///     Rule counts name the putting-rules-in-place step by the same total the service reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_STEP_TOTAL = 8;
/// ```
const TAKEOVER_STEP_TOTAL: usize = 8;
/// What:
///     `TAKEOVER_RULES_STEP` is the take-over step that moves and removes rules.
/// Why:
///     Rule counts belong to that step and say its number before their own count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_RULES_STEP = 4;
/// ```
const TAKEOVER_RULES_STEP: usize = 4;
/// What:
///     `step_line` prefixes a phase sentence with `Step N of M:`,
///     and leaves the prefix out when there is only one step.
/// Why:
///     A count of steps never reads as a count of rules beside the rule progress lines,
///     and "Step 1 of 1" tells a person nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepLine(count: number, of: number, label: string): string {
///   return of <= 1 ? label : `Step ${count} of ${of}: ${label}`;
/// }
/// ```
fn step_line(
    count: usize,
    of: usize,
    label: &str,
) -> String {
    if of <= 1 {
        return label.to_string();
    }
    return format!("Step {count} of {of}: {label}");
}

/// What:
///     `rule_step_line` prefixes a rule count with the step it belongs to.
/// Why:
///     The person sees that `1200 of 1906` counts rules inside a named step,
///     not steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleStepLine(rollingBack: boolean, label: string, count: number, of: number): string {
///   const rules = `${label}: ${count} of ${of}`;
///   return rollingBack ? rules : stepLine(4, 8, rules);
/// }
/// ```
fn rule_step_line(
    rolling_back: bool,
    label: &str,
    count: usize,
    of: usize,
) -> String {
    let rules: String = format!("{label}: {count} of {of}");
    if rolling_back {
        // Putting the older version back is one step, so there is no other to count.
        return rules;
    }
    return step_line(TAKEOVER_RULES_STEP, TAKEOVER_STEP_TOTAL, rules.as_str());
}

/// What:
///     `takeover_progress_text` gives the person's words for one progress line,
///     without the indentation or wrapping.
/// Why:
///     The in-place line and its still-working variant share one wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverProgressText(line: TakeoverProgressLine, rollingBack: boolean): string | undefined
/// ```
fn takeover_progress_text(
    line: &TakeoverProgressLine,
    rolling_back: bool,
) -> Option<String> {
    // `match` turns each service word and the rollback side into one step or rule sentence.
    let text: String = match line.what.as_str() {
        "prepared" => step_line(line.count, line.of, "Getting ready to take over"),
        "staged" => step_line(line.count, line.of, "Getting the new files ready"),
        "stopped" => step_line(line.count, line.of, "Pausing the older version"),
        "rules_applied" => step_line(line.count, line.of, "Putting your rules in place"),
        "binaries_swapped" => step_line(line.count, line.of, "Putting the new programs in place"),
        "service_configured" => step_line(line.count, line.of, "Setting up the new service"),
        "files_kept" => step_line(line.count, line.of, "Keeping the older files"),
        "done" => step_line(line.count, line.of, "Finishing the take-over"),
        "adding" | "added" => {
            if rolling_back {
                rule_step_line(
                    rolling_back,
                    "Putting your old rules back",
                    line.count,
                    line.of,
                )
            } else {
                rule_step_line(rolling_back, "Moving your rules", line.count, line.of)
            }
        }
        "removing" | "removed" => {
            if rolling_back {
                rule_step_line(
                    rolling_back,
                    "Taking back the new rules",
                    line.count,
                    line.of,
                )
            } else {
                rule_step_line(
                    rolling_back,
                    "Taking away the old rules",
                    line.count,
                    line.of,
                )
            }
        }
        "service_start_pending" => service_start_text(line.count, line.of, rolling_back),
        "rolling_back" => step_line(line.count, line.of, "Putting the older version back"),
        "rolled_back" => step_line(line.count, line.of, "The older version is back"),
        "declined" => step_line(line.count, line.of, "Nothing was changed"),
        _ => {
            // `None` says this service word has no words for a person in this build.
            return None;
        }
    };
    // `Some(text)` hands the sentence to the screen or heartbeat builder.
    return Some(text);
}

/// What:
///     `takeover_progress_screen` builds the one updating line for one progress event.
/// Why:
///     The console writes it in place so the count moves on without filling the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverProgressScreen(line: TakeoverProgressLine, rollingBack: boolean): Screen | undefined {
///   const text = takeoverProgressText(line, rollingBack);
///   return text === undefined ? undefined : oneLineScreen('  ' + text);
/// }
/// ```
pub fn takeover_progress_screen(
    line: &TakeoverProgressLine,
    rolling_back: bool,
) -> Option<Screen> {
    // What:
    //     `takeover_progress_text(...)?` gives the text or returns `None` from this function at once.
    //     `?` on an `Option` is Rust's early return for an absent value.
    // Why:
    //     A service word with no screen wording produces no progress screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = takeoverProgressText(line, rollingBack);
    // if (text === undefined) return undefined;
    // ```
    let text: String = takeover_progress_text(line, rolling_back)?;
    // `format!` indents the line the way every progress screen is indented.
    let indented: String = format!("  {text}");
    // `Vec::from([Line::plain(...)])` makes the single-line screen.
    let lines: Vec<Line> = Vec::from([Line::plain(indented.as_str())]);
    // `Some(Screen::new(...))` wraps the result as a present screen.
    return Some(Screen::new(lines, None));
}

/// What:
///     `takeover_still_working_screen` builds the line shown when no new progress arrived for a while.
/// Why:
///     The screen never stands still for more than a few seconds without saying what is being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverStillWorkingScreen(last: TakeoverProgressLine | undefined, rollingBack: boolean): Screen
/// ```
pub fn takeover_still_working_screen(
    last: Option<&TakeoverProgressLine>,
    rolling_back: bool,
) -> Screen {
    // `starting` names the work before any progress line arrives.
    let starting: &str = if rolling_back {
        "Still putting the older version back ..."
    } else {
        "Still taking the older version's place ..."
    };
    // `match` repeats the last line with a reminder, or says what is still starting before any line.
    let text: String = match last {
        Some(line) => match takeover_progress_text(line, rolling_back) {
            Some(found) => format!("{found} (still working)"),
            None => starting.to_string(),
        },
        None => starting.to_string(),
    };
    // `format!` indents the still-working line like every progress line.
    let indented: String = format!("  {text}");
    // `Vec::from` builds the one-line screen from the indented text.
    let lines: Vec<Line> = Vec::from([Line::plain(indented.as_str())]);
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

/// What:
///     `setup_step_progress_screen` says which setup step beside the take-over runs now.
/// Why:
///     Other setup steps also get a line so a quiet wait there still says what is being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupStepProgressScreen(step: SetupStep, position: number, total: number): Screen {
///   const label = setupStepLabel(step);
///   return oneLineScreen(`  Setting up: ${position} of ${total}: ${label}`);
/// }
/// ```
pub fn setup_step_progress_screen(
    step: &SetupStep,
    position: usize,
    total: usize,
) -> Screen {
    // `setup_step_label` gives the step the same plain words the offer listed.
    let label: String = setup_step_label(step);
    // `format!` joins the count and the step label into one updating line.
    let text: String = format!("  Setting up: {position} of {total}: {label}");
    // `Vec::from` builds the one-line screen from that text.
    let lines: Vec<Line> = Vec::from([Line::plain(text.as_str())]);
    // `Screen::new` wraps the line without a question.
    return Screen::new(lines, None);
}

/// What:
///     `takeover_reading_service_program_phrase` names checking the new service program before starting.
/// Why:
///     A failure before the take-over starts says what failed in words rule-core owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverReadingServiceProgramPhrase(): string
/// ```
pub fn takeover_reading_service_program_phrase() -> String {
    // `to_string` turns the plain phrase into the owned detail the report carries.
    return "checking the new service program".to_string();
}

/// What:
///     `takeover_reading_plan_phrase` names reading the take-over plan again before starting.
/// Why:
///     A plan read failure says what failed in words rule-core owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverReadingPlanPhrase(): string
/// ```
pub fn takeover_reading_plan_phrase() -> String {
    // `to_string` turns the plain phrase into the owned detail the report carries.
    return "reading the take-over plan again".to_string();
}

/// What:
///     `takeover_unfinished_phrase` names the last step when the service stopped without an outcome.
/// Why:
///     A child that ended without saying done still gets a plain failure sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverUnfinishedPhrase(): string
/// ```
pub fn takeover_unfinished_phrase() -> String {
    // `to_string` turns the plain phrase into the owned detail the report carries.
    return "finishing the take-over".to_string();
}

/// What:
///     `takeover_safely_phrase` names failing to set up the take-over child so it can be ended safely.
/// Why:
///     The failure screen uses words rule-core owns instead of raw Windows text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverSafelyPhrase(): string
/// ```
pub fn takeover_safely_phrase() -> String {
    // `to_string` turns the plain phrase into the owned detail the report carries.
    return "starting the take-over safely".to_string();
}

/// What:
///     `takeover_rolled_back_detail` says a take-over cut off earlier was put back instead of going on.
/// Why:
///     The failure screen says what failed in the person's words without raw service text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverRolledBackDetail(): string
/// ```
pub fn takeover_rolled_back_detail() -> String {
    // `to_string` turns the plain phrase into the owned detail the report carries.
    return "the take-over that was cut off was put back before starting again".to_string();
}

/// What:
///     `takeover_done_screen` says at the end what was kept,
///     what was left alone and what the person can type now.
/// Why:
///     The person knows what the take-over did and what works next without reading the offer again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverDoneScreen(plan: OlderTakeover): Screen
/// ```
pub fn takeover_done_screen(plan: &OlderTakeover) -> Screen {
    // `format_plural` speaks the kept folder count and its noun.
    let folders: String = format_plural(plan.folder_answers, "folder", "folders");
    // `format_plural` speaks the kept single-program count and its noun.
    let programs: String = format_plural(plan.single_programs, "program", "programs");
    // `left_alone_counted_phrase` keeps folders and rules apart with the same nouns the offer uses.
    let left_alone: String = left_alone_counted_phrase(plan.folders_kept, plan.rules_kept);
    // `Vec::from` holds the end screen lines in reading order.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The older wfwc has been taken over."),
        Line::empty(),
        Line::plain(&format!("{DONE_KEEP_LABEL}{folders} and {programs}."))
            .with_continuation(DONE_VALUE_COLUMN),
        Line::plain(&format!(
            "{DONE_LEAVE_LABEL}{left_alone} it cannot take over, as they were."
        ))
        .with_continuation(DONE_VALUE_COLUMN),
        Line::empty(),
        Line::plain("  Type wfwc to see what was stopped today."),
        Line::plain("  Type wfwc doctor to check everything works."),
    ]);
    // `Screen::new` wraps the lines without a question.
    return Screen::new(lines, None);
}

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

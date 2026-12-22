//! What:
//!     The `wfwc setup` screens:
//!     an older version already installed,
//!     what setup will do and its one question,
//!     and what holds at the end.
//! Why:
//!     Setup says what it is going to do,
//!     asks once,
//!     and says at the end what holds,
//!     all in the one screen place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function setupOlderVersionScreen(): Screen
//! export function setupPlanScreen(plan: SetupPlan): Screen
//! export function setupHoldsScreen(holds: SetupHolds): Screen
//! ```

/// What:
///     `crate::screen::Screen` is the screen value these builders return.
/// Why:
///     Setup screens are lines plus,
///     for the plan,
///     the one confirmation question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` builds one logical screen line.
/// Why:
///     Setup lines are plain sentences laid out and wrapped like every other screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` or Enter question.
/// Why:
///     Setup asks once with the same confirmation words as every change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::{ max_index_digits, numbered_prefix }` write numbered setup step rows.
/// Why:
///     The plan lists steps in the same numbered shape as other choice lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits, numberedPrefix } from './rows.ts';
/// ```
use crate::screen::rows::{
    max_index_digits,
    numbered_prefix,
};
/// What:
///     `crate::screen::command_values::{ SetupHolds, SetupPlan, SetupStep }` are the setup values.
/// Why:
///     Each setup screen takes its plain value and reads its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupPlan, SetupStep } from './command_values.ts';
/// ```
use crate::screen::command_values::{
    SetupHolds,
    SetupPlan,
    SetupStep,
};

/// What:
///     `setup_older_version_screen` says an older wfwc is installed and nothing changed.
/// Why:
///     Taking over the older version is not part of this build,
///     so setup recognizes it and leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupOlderVersionScreen(): Screen
/// ```
pub fn setup_older_version_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  An older version of wfwc is installed on this PC."),
        Line::plain("  This build leaves it alone and changes nothing."),
        Line::plain("  Remove the older version first if you want to replace it."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `setup_step_label` writes one setup step as the plan lists it.
/// Why:
///     Each step's words match what setup will actually do,
///     including the folder path where one is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupStepLabel(step: SetupStep): string
/// ```
fn setup_step_label(step: &SetupStep) -> String {
    // `match` reads each step kind and keeps its folder path unescaped for Span sanitizing.
    match step {
        SetupStep::PutPrograms {
            folder,
        } => {
            return format!("put the programs in {}", folder.as_str());
        }
        SetupStep::InstallService => return "install the background service".to_string(),
        SetupStep::StartService => return "start the background service".to_string(),
        SetupStep::SwitchOnRecording => {
            return "switch on recording of refused connections".to_string();
        }
        SetupStep::PutOnPath {
            folder,
        } => {
            return format!("put {} on the PATH", folder.as_str());
        }
    }
}

/// What:
///     `setup_plan_screen` lists the steps setup will do and asks once,
///     or says everything is already set up.
/// Why:
///     The person sees every repair before Windows' permission window appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupPlanScreen(plan: SetupPlan): Screen
/// ```
pub fn setup_plan_screen(plan: &SetupPlan) -> Screen {
    if plan.steps.is_empty() {
        let ready: Vec<Line> = Vec::from([Line::plain("  Everything is already set up.")]);
        return Screen::new(ready, None);
    }
    // `Vec::new()` starts the plan lines empty before the heading and numbered steps.
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::plain("  wfwc setup will:"));
    lines.push(Line::empty());
    let max_digits: usize = max_index_digits(plan.steps.len());
    for (zero_based, step) in plan.steps.iter().enumerate() {
        let prefix: String = numbered_prefix(zero_based + 1, max_digits);
        let label: String = setup_step_label(step);
        let text: String = format!("{prefix}{label}");
        lines.push(Line::plain(&text));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `setup_holds_screen` says what holds at the end of setup and names anything that does not.
/// Why:
///     Setup reports what is true after it ran,
///     never claiming an item that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupHoldsScreen(holds: SetupHolds): Screen
/// ```
pub fn setup_holds_screen(holds: &SetupHolds) -> Screen {
    let all_hold: bool = holds.programs_present
        && holds.service_installed
        && holds.service_running
        && holds.recording
        && holds.on_path;
    // `Vec::new()` starts the outcome lines empty before the summary line.
    let mut lines: Vec<Line> = Vec::new();
    if all_hold {
        lines.push(Line::plain("  wfwc is set up."));
    } else {
        lines.push(Line::plain(
            "  wfwc setup finished, but not everything holds.",
        ));
    }
    let folder: &str = holds.folder.as_str();
    if holds.programs_present {
        lines.push(Line::plain(&format!("  The programs are in {folder}.")));
    } else {
        lines.push(Line::plain(&format!(
            "  The programs are not in {folder}."
        )));
    }
    if holds.service_installed && holds.service_running {
        lines.push(Line::plain(
            "  The background service is installed and running.",
        ));
    } else if holds.service_installed {
        lines.push(Line::plain(
            "  The background service is installed but not running.",
        ));
    } else {
        lines.push(Line::plain("  The background service is not installed."));
    }
    if holds.recording {
        lines.push(Line::plain("  Refused connections are recorded."));
    } else {
        lines.push(Line::plain("  Refused connections are not recorded."));
    }
    if holds.on_path {
        lines.push(Line::plain(
            "  wfwc is on the PATH. Open a new terminal to use it.",
        ));
    } else {
        lines.push(Line::plain("  wfwc is not on the PATH."));
    }
    return Screen::new(lines, None);
}

//! What:
//!     The end screens of a repair after setup already ran.
//! Why:
//!     A repair reports only the items it touched,
//!     while the long first-setup end lives in `setup_screens`.

/// What:
///     `crate::screen::Screen` is the screen value these builders return.
/// Why:
///     A mend end screen is lines without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::command_values::{ SetupHolds, SetupStep }` are the setup result and performed steps.
/// Why:
///     The mend screen names only the steps that ran and whether each now holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep } from './command_values.ts';
/// ```
use crate::screen::command_values::{
    SetupHolds,
    SetupStep,
};
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` builds screen lines and the done word.
/// Why:
///     A mend line uses the same layout and done emphasis as other screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     `crate::screen::text::format_plural` speaks kept decisions in singular or plural.
/// Why:
///     A mend can bring kept decisions back too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural } from './text.ts';
/// ```
use crate::screen::text::format_plural;

/// What:
///     `setup_all_hold` says whether every setup item holds or policy keeps the firewall off.
/// Why:
///     Both the first-setup end and a mend report whether everything holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupAllHold(holds: SetupHolds): boolean
/// ```
fn setup_all_hold(holds: &SetupHolds) -> bool {
    return holds.programs_present
        && holds.service_installed
        && holds.service_running
        && holds.recording
        && holds.on_path
        && (holds.firewall_on || holds.firewall_kept_off_by_policy);
}

/// What:
///     `mend_step_lines` names what one performed setup step achieved,
///     or what is still not true for that item.
/// Why:
///     A mend reports only items it touched and never claims an item that did not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mendStepLines(step: SetupStep, holds: SetupHolds): string[]
/// ```
fn mend_step_lines(
    step: &SetupStep,
    holds: &SetupHolds,
) -> Vec<String> {
    // `holds.folder.as_str()` lends the owned folder path as `&str`.
    let folder: &str = holds.folder.as_str();
    // `match` picks the one sentence or sentences for the step that ran.
    return match step {
        SetupStep::PutPrograms {
            ..
        }
        | SetupStep::ReplacePrograms {
            ..
        } => {
            if holds.programs_present {
                Vec::from([format!("The programs are in {folder}.")])
            } else {
                Vec::from([format!("The programs of this build are not in {folder}.")])
            }
        }
        SetupStep::InstallService => {
            if holds.service_installed && holds.service_running {
                Vec::from([String::from(
                    "The background service is installed and running.",
                )])
            } else if holds.service_installed {
                Vec::from([String::from(
                    "The background service is installed but not running.",
                )])
            } else {
                Vec::from([String::from("The background service is not installed.")])
            }
        }
        SetupStep::StartService => {
            if holds.service_running {
                Vec::from([String::from("The background service is running.")])
            } else {
                Vec::from([String::from("The background service is not running.")])
            }
        }
        SetupStep::SwitchOnRecording => {
            if holds.recording {
                Vec::from([String::from("wfwc remembers what Windows stops.")])
            } else {
                Vec::from([String::from("wfwc does not remember what Windows stops.")])
            }
        }
        SetupStep::PutOnPath {
            ..
        } => {
            if holds.on_path {
                Vec::from([String::from("The word wfwc works in every new terminal.")])
            } else {
                Vec::from([String::from("The word wfwc does not work in terminals.")])
            }
        }
        SetupStep::SwitchOnFirewall => {
            if holds.firewall_on {
                Vec::from([String::from("Windows Firewall is on.")])
            } else if !holds.firewall_kept_off_networks.is_empty() {
                let mut lines: Vec<String> = Vec::new();
                if !holds.firewall_on_networks.is_empty() {
                    lines.push(format!(
                        "Windows Firewall is on for {}.",
                        holds.firewall_on_networks
                    ));
                }
                lines.push(format!(
                    "A policy of whoever manages this PC keeps Windows Firewall off for {}.",
                    holds.firewall_kept_off_networks
                ));
                lines
            } else if holds.firewall_kept_off_by_policy {
                Vec::from([String::from(
                    "A policy of whoever manages this PC keeps Windows Firewall off, so nothing decided here has any effect.",
                )])
            } else {
                Vec::from([
                    String::from(
                        "Windows Firewall is off, so nothing decided here has any effect.",
                    ),
                    String::from("To switch it on, run wfwc in a terminal."),
                ])
            }
        }
        SetupStep::RegisterInstalledApp => Vec::from([String::from(
            "wfwc is listed in Installed apps in Windows settings.",
        )]),
        // A take-over or put-back has its own end screen, so it adds no mend line here.
        SetupStep::TakeOverOlder {
            ..
        }
        | SetupStep::PutOlderBack {
            ..
        } => Vec::new(),
    };
}

/// What:
///     `setup_mend_screen` reports only the setup items a mend did,
///     or the failed item that did not hold.
/// Why:
///     A repair after startup is not first setup,
///     so it does not print the whole first-setup end again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupMendScreen(holds: SetupHolds, steps: SetupStep[]): Screen
/// ```
pub fn setup_mend_screen(
    holds: &SetupHolds,
    steps: &[SetupStep],
) -> Screen {
    // `Vec::new()` starts the performed-item sentences empty.
    let mut details: Vec<String> = Vec::new();
    for step in steps {
        for line in mend_step_lines(step, holds) {
            details.push(line);
        }
    }
    let firewall_performed: bool = steps
        .iter()
        .any(|step| return matches!(step, SetupStep::SwitchOnFirewall));
    if !firewall_performed && !holds.firewall_on && !holds.firewall_kept_off_by_policy {
        for line in mend_step_lines(&SetupStep::SwitchOnFirewall, holds) {
            details.push(line);
        }
    }
    if holds.adopted_decisions > 0 {
        let back_word: String = format_plural(
            holds.adopted_decisions,
            "kept decision is back",
            "kept decisions are back",
        );
        details.push(format!("Your {back_word} in Windows Firewall."));
    }
    // `Vec::new()` starts the mend screen lines empty.
    let mut lines: Vec<Line> = Vec::new();
    let all_hold: bool = setup_all_hold(holds);
    if !all_hold {
        lines.push(Line::plain(
            "  wfwc setup finished, but not everything holds.",
        ));
    }
    if details.is_empty() {
        if all_hold {
            lines.push(Line::plain("  Done."));
        }
        return Screen::new(lines, None);
    }
    if all_hold {
        let first: &String = &details[0];
        lines.push(Line::new(Vec::from([
            Span::plain("  "),
            Span::styled("Done.", Emphasis::Done),
            Span::plain(&format!(" {first}")),
        ])));
        for detail in &details[1..] {
            lines.push(Line::plain(&format!("  {detail}")));
        }
    } else {
        for detail in &details {
            lines.push(Line::plain(&format!("  {detail}")));
        }
    }
    return Screen::new(lines, None);
}

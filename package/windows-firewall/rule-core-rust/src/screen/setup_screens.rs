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
///     `crate::screen::layout::{ Line, Span }` builds one logical screen line from text runs.
/// Why:
///     Setup lines are plain sentences laid out and wrapped like every other screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Line,
    Span,
};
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
///     `crate::screen::text::sanitize_external` escapes control characters in network names.
/// Why:
///     The firewall confirmation names off networks in plain text safe for the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::screen::text::{ display_width, format_plural }` measure columns and speak a count in the right number.
/// Why:
///     A wrapped step continues under its own number,
///     and setup says how many kept decisions came back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, formatPlural } from './text.ts';
/// ```
use crate::screen::text::{
    display_width,
    format_plural,
};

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
pub fn setup_step_label(step: &SetupStep) -> String {
    // `match` reads each step kind; `folder.as_str()` lends the path text as `&str`.
    // `.to_string()` copies a fixed literal into owned text the return type needs.
    match step {
        SetupStep::PutPrograms {
            folder,
        } => {
            return format!("put the programs in {}", folder.as_str());
        }
        SetupStep::ReplacePrograms {
            folder,
        } => {
            return format!(
                "replace the programs in {}. Everything you decided stays.",
                folder.as_str()
            );
        }
        SetupStep::InstallService => return "install the background service".to_string(),
        SetupStep::StartService => return "start the background service".to_string(),
        SetupStep::SwitchOnRecording => {
            return "remember what Windows stops, so wfwc can list it and ask about it".to_string();
        }
        SetupStep::PutOnPath {
            ..
        } => {
            return "make the word wfwc work in every terminal".to_string();
        }
        SetupStep::SwitchOnFirewall => return "switch on Windows Firewall".to_string(),
        SetupStep::TakeOverOlder {
            ..
        } => {
            return "take over the folders and programs of the older wfwc".to_string();
        }
        SetupStep::PutOlderBack {
            ..
        } => {
            return "finish putting the older version back".to_string();
        }
        SetupStep::RegisterInstalledApp => {
            return "put wfwc in Installed apps in Windows settings".to_string();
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
    // `.is_empty()` is true when the plan has no steps to show.
    if plan.steps.is_empty() {
        // `Vec::from([...])` builds the owned line list from a fixed array.
        let ready: Vec<Line> = Vec::from([Line::plain("  Everything is already set up.")]);
        return Screen::new(ready, None);
    }
    // `Vec::new()` starts the plan lines empty before the heading and numbered steps.
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::plain("  wfwc will:"));
    lines.push(Line::empty());
    let max_digits: usize = max_index_digits(plan.steps.len());
    for (zero_based, step) in plan.steps.iter().enumerate() {
        // What: `.enumerate()` pairs each step with its zero-based index;
        //       `numbered_prefix(zero_based + 1, ...)` writes the one-based row number.
        // Why: The plan numbers steps the way the person saw them in the question.
        let prefix: String = numbered_prefix(zero_based + 1, max_digits);
        let label: String = setup_step_label(step);
        // `.as_str()` lends the owned prefix text as `&str` for `display_width`.
        let prefix_width: usize = display_width(prefix.as_str());
        let spans: Vec<Span> = Vec::from([Span::plain(&prefix), Span::plain(&label)]);
        // `with_continuation` sets the column a wrapped step aligns under its number.
        lines.push(Line::new(spans).with_continuation(prefix_width));
        // `matches!` checks one step variant without reading its fields.
        if matches!(step, SetupStep::SwitchOnFirewall) {
            // `.repeat` builds a `String` of `prefix_width` spaces.
            let indent: String = " ".repeat(prefix_width);
            let note: String = format!(
                "{indent}It may change what reaches this PC: programs that nothing allows, mostly ones waiting for visitors, stop getting through. wfwc will list them."
            );
            lines.push(Line::plain(&note).with_continuation(prefix_width));
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `switch_firewall_confirmation_screen` asks whether to switch on Windows Firewall and says what may change.
/// Why:
///     Switching the firewall on is one step of the list that the person may decline while the rest of setup still happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchFirewallConfirmationScreen(): Screen
/// ```
pub fn switch_firewall_confirmation_screen() -> Screen {
    return switch_firewall_confirmation_screen_for("");
}

/// What:
///     `switch_firewall_confirmation_screen_for` asks whether to switch on Windows Firewall,
///     naming the off networks only when they differ.
/// Why:
///     When every network is off the sentence omits network names,
///     and a partly off firewall names every off profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchFirewallConfirmationScreenFor(networks: string): Screen
/// ```
pub fn switch_firewall_confirmation_screen_for(networks: &str) -> Screen {
    let safe: String = sanitize_external(networks);
    let opening: String = if safe.is_empty() {
        "Windows Firewall is off.".to_string()
    } else {
        format!("Windows Firewall is off for {safe}.")
    };
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!(
            "  {opening} Switching it on may change what reaches this PC: programs that nothing allows, mostly ones waiting for visitors, stop getting through. wfwc will list them. The rest of setup still happens if you leave it off."
        )),
        Line::empty(),
    ]);
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `firewall_kept_off_screen` says a policy of whoever manages this PC keeps the firewall off.
/// Why:
///     Setup offers no switch-on step when policy keeps it off,
///     and says that plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallKeptOffScreen(): Screen
/// ```
pub fn firewall_kept_off_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  A policy of whoever manages this PC keeps Windows Firewall off, so setup cannot switch it on.",
    )]);
    return Screen::new(lines, None);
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
    // `&&` requires every condition to hold; the last is true when the firewall is on
    // or a policy keeps it off.
    let all_hold: bool = holds.programs_present
        && holds.service_installed
        && holds.service_running
        && holds.recording
        && holds.on_path
        && (holds.firewall_on || holds.firewall_kept_off_by_policy);
    // `Vec::new()` starts the outcome lines empty before the summary line.
    let mut lines: Vec<Line> = Vec::new();
    if all_hold {
        lines.push(Line::plain("  wfwc is set up."));
    } else {
        lines.push(Line::plain(
            "  wfwc setup finished, but not everything holds.",
        ));
    }
    // `.as_str()` lends the owned folder path as `&str` for the sentences below.
    let folder: &str = holds.folder.as_str();
    if holds.programs_present {
        lines.push(Line::plain(&format!("  The programs are in {folder}.")));
    } else {
        // They are missing,
        // or a taking over that another build began has put the ones of that build there.
        lines.push(Line::plain(&format!(
            "  The programs of this build are not in {folder}."
        )));
        lines.push(Line::plain("  Start this wfwc again to put them there."));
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
        lines.push(Line::plain("  wfwc remembers what Windows stops."));
    } else {
        lines.push(Line::plain("  wfwc does not remember what Windows stops."));
    }
    if holds.on_path {
        lines.push(Line::plain("  The word wfwc works in every new terminal."));
    } else {
        lines.push(Line::plain("  The word wfwc does not work in terminals."));
    }
    if holds.adopted_decisions > 0 {
        let back_word: String = format_plural(
            holds.adopted_decisions,
            "kept decision is back",
            "kept decisions are back",
        );
        lines.push(Line::plain(&format!(
            "  Your {back_word} in Windows Firewall."
        )));
    }
    if holds.firewall_on {
        lines.push(Line::plain("  Windows Firewall is on."));
    } else if !holds.firewall_kept_off_networks.is_empty() {
        if !holds.firewall_on_networks.is_empty() {
            lines.push(Line::plain(&format!(
                "  Windows Firewall is on for {}.",
                holds.firewall_on_networks
            )));
        }
        lines.push(Line::plain(&format!(
            "  A policy of whoever manages this PC keeps Windows Firewall off for {}.",
            holds.firewall_kept_off_networks
        )));
    } else if holds.firewall_kept_off_by_policy {
        lines.push(Line::plain(
            "  A policy of whoever manages this PC keeps Windows Firewall off, so nothing decided here has any effect.",
        ));
    } else {
        lines.push(Line::plain(
            "  Windows Firewall is off, so nothing decided here has any effect.",
        ));
        lines.push(Line::plain("  To switch it on, run wfwc in a terminal."));
    }
    return Screen::new(lines, None);
}
/// What:
///     `blank_line_screen` returns a screen holding one empty line,
///     which is the vertical gap between two sections.
/// Why:
///     Screens stack their lines without a break until a builder inserts this gap,
///     and `screen::blank_line_screen` lets callers put one between two sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blankLineScreen(): Screen
/// ```
pub fn blank_line_screen() -> Screen {
    return Screen::new(Vec::from([Line::empty()]), None);
}

/// What:
///     `setup_offer_screen` gives one sentence why setup is offered,
///     then the same steps and question as `setup_plan_screen`.
/// Why:
///     Any command offers setup first when the background service cannot do its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupOfferScreen(reason: string, plan: SetupPlan): Screen
/// ```
pub fn setup_offer_screen(
    reason: &str,
    plan: &SetupPlan,
) -> Screen {
    let base: Screen = setup_plan_screen(plan);
    // `Vec::from([...])` builds the owned line list; `format!` builds the reason sentence.
    let mut lines: Vec<Line> = Vec::from([Line::plain(&format!("  {reason}"))]);
    for line in base.lines {
        lines.push(line);
    }
    // What: `.clone()` copies the optional question so the new screen owns its own.
    // Why: `base` is consumed line by line above, and the question must survive for the offer.
    return Screen::new(lines, base.question.clone());
}

/// What:
///     `setup_declined_again_screen` says nothing changed and wfwc will offer setup again.
/// Why:
///     Enter at the offer leaves everything unchanged and no answer is remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupDeclinedAgainScreen(): Screen
/// ```
pub fn setup_declined_again_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain("  wfwc will offer this again.")]);
    return Screen::new(lines, None);
}

/// What:
///     `setup_needs_administrator_screen` says setting up needs an administrator before the permission window.
/// Why:
///     A person without raised rights is told before Windows asks for permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupNeedsAdministratorScreen(): Screen
/// ```
pub fn setup_needs_administrator_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  Setting up needs an administrator. Windows asks for permission next.",
    )]);
    return Screen::new(lines, None);
}

/// What:
///     `setup_nonterminal_screen` says what is missing and that wfwc --yes does it without a terminal.
/// Why:
///     Without a terminal nothing is asked,
///     and --yes never switches Windows Firewall on by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupNonterminalScreen(has_firewall_step: bool): Screen
/// ```
pub fn setup_nonterminal_screen(has_firewall_step: bool) -> Screen {
    let mut lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was asked because this is not a terminal."),
        Line::plain("  wfwc --yes sets up what is missing."),
    ]);
    if has_firewall_step {
        for line in firewall_needs_a_terminal_screen().lines {
            lines.push(line);
        }
    }
    return Screen::new(lines, None);
}

/// What:
///     `firewall_needs_a_terminal_screen` says that `--yes` leaves Windows Firewall as it is.
/// Why:
///     Only a person who was asked may switch it on,
///     and a script has to be told that this one step is left over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallNeedsATerminalScreen(): Screen
/// ```
pub fn firewall_needs_a_terminal_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  --yes does not switch Windows Firewall on. Run wfwc in a terminal to switch it on.",
    )]);
    return Screen::new(lines, None);
}
/// What:
///     `setup_failed_screen` says setup did not finish,
///     what is done and what is not,
///     and the next step.
/// Why:
///     A step that failed after others ran must not claim that nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupFailedScreen(details: string[]): Screen
/// ```
pub fn setup_failed_screen(details: &[String]) -> Screen {
    // What: `&[String]` is a borrowed slice of owned detail strings;
    //       `Vec::from([Line::new(Vec::from([Span::styled(...)]))])` nests a fixed array inside a list.
    // Why: Each failure detail becomes its own indented line after the warning heading.
    let mut lines: Vec<Line> = Vec::from([Line::new(Vec::from([crate::screen::Span::styled(
        "  Setting up did not finish.",
        crate::screen::Emphasis::Warning,
    )]))]);
    for detail in details {
        lines.push(Line::plain(&format!("  {detail}")));
    }
    return Screen::new(lines, None);
}

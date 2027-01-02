//! What:
//!     Screens for the command states that the accepted recording does not show:
//!     a long search,
//!     a changed fact,
//!     an unanswered service,
//!     a program allowed but still refused,
//!     a change without a terminal,
//!     an empty search or word.
//! Why:
//!     Every word a person reads lives in the one screen place,
//!     even for states found while building the commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stillSearchingScreen(path: WindowsPath): Screen
//! export function notAsSeenScreen(): Screen
//! ```

/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and at most one question.
/// Why:
///     Each command-state builder returns lines without a question through the shared screen value,
///     never printing itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line and `Span` one text run inside it.
/// Why:
///     Each state becomes one or more lines,
///     and the still-searching path stays whole in an unbreakable span.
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
///     `crate::screen::rows::program_display_name` names a program the way every row does:
///     its product name when known and its file name otherwise.
/// Why:
///     The still-refused and blocked-waiting screens name the program
///     they are talking about by that same display name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName } from './rows.ts';
/// ```
use crate::screen::rows::program_display_name;
/// What:
///     `crate::screen::stopped::command_line` builds one screen line whose command words are styled
///     as something the person can type.
/// Why:
///     These screens point to `wfwc`,
///     `wfwc rules` or `--yes`,
///     and the typed words carry the shared command emphasis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text::format_plural` speaks a count with its singular or plural noun
///     and `sanitize_external` escapes control characters in outside text.
/// Why:
///     Progress counts stay grammatical,
///     and rule names and typed words from outside must stay on one screen line.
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
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case,
///     where a plain `String` would treat `C:\Games` and `c:\games` as different.
/// Why:
///     The still-searching screen shows the folder path text whole
///     and the open-port conflict screen reads its file name from the same path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is one program the lookup found,
///     with its path,
///     product name and signer.
/// Why:
///     The still-refused screen and the open-port blocked-program screen name the program that stays blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `still_searching_screen` says that a folder search is still running and names the folder.
/// Why:
///     A large folder takes seconds,
///     and the person needs to know the command is working and where it looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillSearchingScreen(path: WindowsPath): Screen
/// ```
pub fn still_searching_screen(path: &WindowsPath) -> Screen {
    // What: `Vec::from([...])` builds an owned list from a fixed array of spans;
    //       `Span::unbreakable` marks text that must never wrap and `path.as_str()` lends the path text.
    // Why: The folder path stays whole on one line even in a narrow terminal.
    let spans: Vec<Span> = Vec::from([
        Span::plain("  Still searching "),
        Span::unbreakable(path.as_str()),
        Span::plain(" ..."),
    ]);
    let line: Line = Line::new(spans);
    let lines: Vec<Line> = Vec::from([line]);
    // `None` is the absent variant of `Option`: this screen has no question.
    return Screen::new(lines, None);
}

/// What:
///     `still_searching_found_screen` says a folder search is still running and how many programs it found so far.
/// Why:
///     The service reports progress counts while a large folder takes seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillSearchingFoundScreen(found: number): Screen
/// ```
pub fn still_searching_found_screen(found: u32) -> Screen {
    // What: `usize::try_from(found)` turns the count into the index width `usize`,
    //       returning a `Result`; `.unwrap_or(usize::MAX)` replaces a failure with the largest index.
    // Why: A count wider than this platform's `usize` cannot occur,
    //      and the fallback keeps the function total instead of panicking.
    let found_text: String = format_plural(
        usize::try_from(found).unwrap_or(usize::MAX),
        "program",
        "programs",
    );
    let lines: Vec<Line> = Vec::from([Line::plain(&format!(
        "  Still searching ... {found_text} found so far."
    ))]);
    return Screen::new(lines, None);
}

/// What:
///     `not_as_seen_screen` says the thing changed since the person looked and nothing changed.
/// Why:
///     A change refused because its fact differs says so and points at looking again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notAsSeenScreen(): Screen
/// ```
pub fn not_as_seen_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Something changed since you looked, so nothing was changed."),
        command_line("  Look again:  ", "wfwc", ""),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `service_still_working_screen` says the service took a read request and is still working on it.
/// Why:
///     A taken request that takes long says it is still being worked on instead of being refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceStillWorkingScreen(): Screen
/// ```
pub fn service_still_working_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The background part of wfwc took your request and is still working on it."),
        Line::plain("  Type wfwc, it offers to repair a stuck service."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `change_still_working_screen` says a taken change may still change something.
/// Why:
///     A taken change that takes long is never called refused and names how to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeStillWorkingScreen(): Screen
/// ```
pub fn change_still_working_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The background part of wfwc took your change and is still working on it."),
        Line::plain("  It may have changed something, so check with wfwc rules and wfwc."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `change_outcome_unknown_screen` quotes why a sent change's outcome is unknown.
/// Why:
///     A change that may have happened is never called refused and names how to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeOutcomeUnknownScreen(message: string): Screen
/// ```
pub fn change_outcome_unknown_screen(message: &str) -> Screen {
    let safe_message: String = sanitize_external(message);
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The change was sent, but its answer did not arrive."),
        Line::plain(&format!("  {safe_message}")),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `service_not_answering_screen` says the background part did not answer and points to setup.
/// Why:
///     A stopped or hung service must neither hang the command nor claim a change happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceNotAnsweringScreen(): Screen
/// ```
pub fn service_not_answering_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  The background part of wfwc did not answer."),
        Line::plain("  Type wfwc, it offers to repair this."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `allowed_but_refused_screen` says a program was allowed but another rule still blocks it.
/// Why:
///     Windows lets a block win over an allow,
///     so success must not be claimed when a named block rule remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedButRefusedScreen(program: ProgramMatch, blockingRuleName: string): Screen
/// ```
pub fn allowed_but_refused_screen(
    program: &ProgramMatch,
    blocking_rule_name: &str,
) -> Screen {
    let name: String = program_display_name(program);
    // `sanitize_external` returns a new owned `String` with outside text made safe.
    let rule_text: String = sanitize_external(blocking_rule_name);
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!("  {name} was allowed, but it is still refused.")),
        Line::plain(&format!(
            "  A rule named \"{rule_text}\" blocks it, and Windows lets a block win over an allow."
        )),
        // `&format!(...)` builds an owned `String` and borrows it for the call's `&str` parameter.
        command_line(
            "  To find that rule:  ",
            &format!("wfwc rules {rule_text}"),
            "",
        ),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `yes_required_screen` says a change without a terminal needs `--yes` and nothing changed.
/// Why:
///     A script must never have a change forced by an unasked question,
///     and this says plainly what to add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function yesRequiredScreen(): Screen
/// ```
pub fn yes_required_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was asked because this is not a terminal, so nothing was changed."),
        command_line("  To do it, add  ", "--yes", "  to the command."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `other_rules_empty_screen` says no rule on this PC has the typed words in its name or program.
/// Why:
///     Searching Windows' and other programs' rules reports a miss without failing
///     and names both places it looked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRulesEmptyScreen(words: string): Screen
/// ```
pub fn other_rules_empty_screen(words: &str) -> Screen {
    let safe_words: String = sanitize_external(words);
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!(
            "  No rule on this PC has \"{safe_words}\" in its name or in the program it is about."
        )),
        command_line("  See what you have decided:  ", "wfwc rules", ""),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `empty_word_screen` says what to type when the word after allow or block was blank.
/// Why:
///     An empty name matches nothing and the person needs the three things a word may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyWordScreen(): Screen
/// ```
pub fn empty_word_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Type a program name, a full path, or a number from the list."),
        command_line("  See what was stopped:  ", "wfwc", ""),
    ]);
    return Screen::new(lines, None);
}
/// What:
///     `firewall_off_screen` says which networks have Windows Firewall off,
///     whether a network this PC is on now is among them,
///     and what that means for decisions.
/// Why:
///     A firewall off for another profile warns about a later network too,
///     and only an active off network stops decisions taking effect now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallOffScreen(networks: string, active_off: boolean, kept_off_by_policy: boolean, mention_wfwc: boolean): Screen
/// ```
pub fn firewall_off_screen(
    networks: &str,
    active_off: bool,
    kept_off_by_policy: bool,
    mention_wfwc: bool,
) -> Screen {
    let safe: String = sanitize_external(networks);
    let all_off: bool = safe.is_empty();
    let plural: bool = safe.contains(" and ") || safe.contains(", ");
    let joins_later: &str = if plural {
        "If this PC joins one of those networks later, nothing decided here has any effect."
    } else {
        "If this PC joins that network later, nothing decided here has any effect."
    };
    if kept_off_by_policy {
        if all_off {
            let lines: Vec<Line> = Vec::from([Line::plain(
                "  A policy of whoever manages this PC keeps Windows Firewall off, so nothing decided here has any effect.",
            )]);
            return Screen::new(lines, None);
        }
        if active_off {
            let lines: Vec<Line> = Vec::from([Line::plain(&format!(
                "  A policy of whoever manages this PC keeps Windows Firewall off for {safe}, so nothing decided here has any effect."
            ))]);
            return Screen::new(lines, None);
        }
        let lines: Vec<Line> = Vec::from([Line::plain(&format!(
            "  A policy of whoever manages this PC keeps Windows Firewall off for {safe}. {joins_later}"
        ))]);
        return Screen::new(lines, None);
    }
    if all_off || active_off {
        let sentence: String = if all_off {
            "  Windows Firewall is off, so nothing decided here has any effect.".to_string()
        } else {
            format!("  Windows Firewall is off for {safe}, so nothing decided here has any effect.")
        };
        // `mut` allows pushing the optional repair line onto the owned list.
        let mut lines: Vec<Line> = Vec::from([Line::plain(&sentence)]);
        if mention_wfwc {
            lines.push(Line::plain("  Type wfwc, it offers to repair this."));
        }
        return Screen::new(lines, None);
    }
    let mut lines: Vec<Line> = Vec::from([Line::plain(&format!(
        "  Windows Firewall is off for {safe}. {joins_later}"
    ))]);
    if mention_wfwc {
        lines.push(Line::plain("  Type wfwc, it offers to repair this."));
    }
    return Screen::new(lines, None);
}

/// What:
///     `firewall_policy_screen` says a policy of the organization overrules the local rules.
/// Why:
///     When policy overrules local rules,
///     nothing decided in wfwc has any effect and the person is told first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallPolicyScreen(): Screen
/// ```
pub fn firewall_policy_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([Line::plain(
        "  A policy of whoever manages this PC overrules the rules here, so nothing decided here has any effect.",
    )]);
    return Screen::new(lines, None);
}
/// What:
///     `terminal_word_missing_screen` says the word wfwc does not work in every terminal.
/// Why:
///     A missing PATH entry is something bare `wfwc` offers to repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalWordMissingScreen(): Screen
/// ```
pub fn terminal_word_missing_screen(mention_wfwc: bool) -> Screen {
    let mut lines: Vec<Line> = Vec::from([Line::plain(
        "  The word wfwc does not work in every terminal.",
    )]);
    if mention_wfwc {
        lines.push(Line::plain("  Type wfwc, it offers to repair this."));
    }
    return Screen::new(lines, None);
}

/// What:
///     `no_setup_command_screen` answers a typed `setup` command with what to type instead.
/// Why:
///     Setup is offered by wfwc itself and is no command of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noSetupCommandScreen(): Screen
/// ```
pub fn no_setup_command_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  There is no setup command."),
        Line::plain("  Type wfwc; it offers to set up what is needed."),
    ]);
    return Screen::new(lines, None);
}
/// What:
///     `open_port_blocked_program_screen` says a block on the waiting program wins and names wfwc allow.
/// Why:
///     A block will stop visitors too,
///     so opening the port cannot let them in until the program is allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPortBlockedProgramScreen(program: ProgramMatch, ruleName: string): Screen
/// ```
pub fn open_port_blocked_program_screen(
    program: &ProgramMatch,
    rule_name: &str,
) -> Screen {
    let name: String = program_display_name(program);
    let rule_text: String = sanitize_external(rule_name);
    // `&program.path` borrows the program's `WindowsPath` field read-only;
    // the call is fully qualified so the file needs no separate import of the row helper.
    let file_name: String = crate::screen::rows::program_file_name(&program.path);
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!(
            "  {name} is waiting for visitors, but a block wins over an open port."
        )),
        Line::plain(&format!(
            "  A rule named \"{rule_text}\" blocks it in both directions."
        )),
        command_line(
            "  Allow it first:  ",
            &format!("wfwc allow {file_name}"),
            "",
        ),
    ]);
    return Screen::new(lines, None);
}
/// What:
///     `open_port_conflict_screen` says a block on the waiting program wins over the opened port,
///     and names wfwc allow.
/// Why:
///     The service reports this conflict with the change,
///     and the person must know the visitor still cannot reach the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPortConflictScreen(program: WindowsPath): Screen
/// ```
pub fn open_port_conflict_screen(program: &WindowsPath) -> Screen {
    // What: `match` on `file_name()` picks the last path part when there is one;
    //       `Some(text)` is the present variant and `None` falls back to the whole path.
    // Why: A path ending in a separator still needs a name to show.
    let file_name: String = match program.file_name() {
        Some(text) => sanitize_external(text),
        None => sanitize_external(program.as_str()),
    };
    let lines: Vec<Line> = Vec::from([
        Line::plain(&format!(
            "  {file_name} is waiting for visitors, but a block wins over an open port."
        )),
        Line::plain("  A block rule keeps it blocked in both directions."),
        command_line(
            "  Allow it first:  ",
            &format!("wfwc allow {file_name}"),
            "",
        ),
    ]);
    return Screen::new(lines, None);
}

//! What:
//!     The screen lines that name whole-program blocking rules an allow deletes,
//!     that name rules keeping a folder's programs blocked,
//!     and that name a rule for some connections that stays after an allow.
//! Why:
//!     These sentences belong to allowing over blocking rules,
//!     and keeping them beside the change screens lets each file stay under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function blockingRulesLines(change: ProgramChange): Line[]
//! export function folderBlockedByOtherRulesLines(request: FolderAllowRequest): Line[]
//! export function withARuleThatBlocksSome(done: Screen, program: ProgramMatch, ruleName: string): Screen
//! ```

/// What:
///     `crate::screen::Screen` is a whole screen,
///     its lines and its question.
/// Why:
///     The note after an allow is added to a screen that is already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line.
/// Why:
///     Each note is one or more lines with the shared two-space margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::program_command::program_invocation` quotes a program path for a command line.
/// Why:
///     The folder note shows a follow-up `wfwc allow` command whose path may contain spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programInvocation } from './program_command.ts';
/// ```
use crate::screen::program_command::program_invocation;
/// What:
///     `crate::screen::rows::program_display_name` names a program as every row does.
/// Why:
///     The note after an allow says whose connections stay blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName } from './rows.ts';
/// ```
use crate::screen::rows::program_display_name;
/// What:
///     `crate::screen::stopped::command_line` builds a line holding one command to type.
/// Why:
///     The folder note ends with the command for one blocked program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text::sanitize_external` escapes control characters in rule names.
/// Why:
///     Rule names come from Windows and must not fake a line or change colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::screen::values::{ FolderAllowRequest, ProgramChange }` are the change values these notes read.
/// Why:
///     The lines read blocking rules and counts from the same values the screens take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderAllowRequest, ProgramChange } from './values.ts';
/// ```
use crate::screen::values::{
    FolderAllowRequest,
    ProgramChange,
};
/// What:
///     `crate::word_lookup_types::ProgramMatch` is one found program.
/// Why:
///     The program that was allowed is named in the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `indented_line` wraps one sentence in the two-space screen margin.
/// Why:
///     These note lines share the indentation of every confirmation screen.
fn indented_line(text: &str) -> Line {
    // What: `format!` builds an owned `String` and `&full` borrows it for `Line::plain`.
    // Why: Every note sentence starts with the same two-space margin.
    let full: String = format!("  {text}");
    return Line::plain(&full);
}

/// What:
///     `blocking_rules_lines` writes each whole-program rule that keeps one program off the internet,
///     its Windows origin when it came with Windows,
///     and that yes deletes them.
/// Why:
///     A person reads every rule that goes before saying yes,
///     and one rule and several rules are told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRulesLines(change: ProgramChange): Line[]
/// ```
pub(super) fn blocking_rules_lines(change: &ProgramChange) -> Vec<Line> {
    // What: `Vec::new()` starts the empty owned list of rule lines.
    // Why: Only a program with blocking rules gains these lines.
    let mut lines: Vec<Line> = Vec::new();
    // Each blocking rule adds its quoted name and its Windows origin when it has one.
    for rule in &change.blocking_rules {
        let name: String = sanitize_external(&rule.name);
        lines.push(indented_line(&format!(
            "A rule named \"{name}\" keeps it off the internet."
        )));
        if rule.came_with_windows {
            lines.push(indented_line(
                "This rule came with Windows. An update of Windows may bring it back.",
            ));
        }
    }
    // `len()` counts the rules so the deletion sentence speaks of one or several.
    let count: usize = change.blocking_rules.len();
    if count == 1 {
        lines.push(indented_line("This deletes that rule."));
    } else if count > 1 {
        lines.push(indented_line("This deletes those rules."));
    }
    return lines;
}

/// What:
///     `folder_blocked_by_other_rules_lines` writes how many programs blocking rules keep blocked,
///     up to three rules,
///     whether the others can use the internet,
///     that allowing the folder deletes none of them,
///     and how to allow one program instead.
/// Why:
///     Somebody allowing a folder has not looked at each program,
///     so the screen says what stays blocked and how to go on for one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderBlockedByOtherRulesLines(request: FolderAllowRequest): Line[]
/// ```
pub(super) fn folder_blocked_by_other_rules_lines(request: &FolderAllowRequest) -> Vec<Line> {
    // What: `Vec::new()` starts the empty owned list of note lines.
    // Why: A folder without a blocked program gains no extra line.
    let mut lines: Vec<Line> = Vec::new();
    let blocked: usize = request.programs_blocked_by_other_rules;
    if blocked == 0 {
        return lines;
    }
    let rule_count: usize = request.blocking_rules.len();
    // What: `windows_phrase` names Windows only when every matching rule came with it.
    // Why: A rule another program made is not a rule of Windows.
    let windows_phrase: &str = if request.all_blocking_rules_came_with_windows {
        " of Windows"
    } else {
        ""
    };
    let rule_noun: &str = if rule_count == 1 { "a rule" } else { "rules" };
    let keep_verb: &str = if rule_count == 1 { "keeps" } else { "keep" };
    let all_stay: bool = blocked >= request.program_count;
    let who_stays: String = if request.program_count == 1 {
        "It stays".to_string()
    } else if all_stay {
        "All of them stay".to_string()
    } else if blocked == 1 {
        "1 of them stays".to_string()
    } else {
        format!("{blocked} of them stay")
    };
    let whom: &str = if blocked == 1 { "it" } else { "them" };
    lines.push(indented_line(&format!(
        "{who_stays} blocked, because {rule_noun}{windows_phrase} {keep_verb} {whom} off the internet:"
    )));
    for rule in &request.blocking_rules {
        let safe_name: String = sanitize_external(&rule.name);
        lines.push(Line::plain(&format!("    \"{safe_name}\"")));
    }
    if request.more_blocking_rules == 1 {
        lines.push(indented_line(
            "1 more rule keeps a program in this folder blocked.",
        ));
    } else if request.more_blocking_rules > 1 {
        let more: String = format!(
            "{} more rules keep programs in this folder blocked.",
            request.more_blocking_rules
        );
        lines.push(indented_line(&more));
    }
    if !all_stay && request.programs_with_own_decision == 0 {
        lines.push(indented_line(
            "The others will be able to use the internet.",
        ));
    }
    let deleted_word: &str = if rule_count == 1 {
        "that rule"
    } else {
        "those rules"
    };
    lines.push(indented_line(&format!(
        "Allowing the folder does not delete {deleted_word}."
    )));
    if let Some(path) = &request.blocked_program_path {
        let invocation: String = program_invocation(path.as_str(), "");
        // What: `command` is the complete `wfwc allow` line a person types for that one program.
        // Why: The note says how to go on for one of the folder's blocked programs.
        let command: String = format!("wfwc allow {invocation}");
        let lead: &str = if blocked == 1 {
            "  To let it use the internet:  "
        } else {
            "  To let one of them use the internet:  "
        };
        lines.push(command_line(lead, &command, ""));
    }
    return lines;
}

/// What:
///     `with_a_rule_that_blocks_some` adds to the screen after an allow
///     that a rule still blocks some connections of the program,
///     and how to find that rule.
/// Why:
///     A rule for one port or address is not deleted by allowing the program.
///     Everything else gets out,
///     so this is "Done."
///     with a note and not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withARuleThatBlocksSome(done: Screen, program: ProgramMatch, ruleName: string): Screen
/// ```
pub fn with_a_rule_that_blocks_some(
    mut done: Screen,
    program: &ProgramMatch,
    rule_name: &str,
) -> Screen {
    let name: String = program_display_name(program);
    let safe_rule: String = sanitize_external(rule_name);
    done.lines.push(indented_line(&format!(
        "A rule named \"{safe_rule}\" still blocks some connections of {name}."
    )));
    done.lines.push(command_line(
        "  To find that rule:  ",
        &format!("wfwc rules {safe_rule}"),
        "",
    ));
    return done;
}

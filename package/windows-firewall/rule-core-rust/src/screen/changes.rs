//! What:
//!     Confirmation screens before a change:
//!     allowing or blocking a program,
//!     blocking or allowing a folder,
//!     undoing the last change,
//!     and conflicts or answers that already hold.
//! Why:
//!     Every change shows its full path and consequences before asking `y`,
//!     and Enter alone leaves it unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programChangeConfirmationScreen(change: ProgramChange): Screen
//! export function folderBlockConfirmationScreen(request: FolderBlockRequest): Screen
//! ```

/// What:
///     `crate::rule::Action` says whether a rule allows or blocks traffic.
/// Why:
///     Change confirmation wording and already-holds wording depend on the chosen action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from '../rule.ts';
/// ```
use crate::rule::Action;
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and at most one confirmation question.
/// Why:
///     Each confirmation or conflict in this file ends in one screen value with its question at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::allow_over_rules_lines` writes the lines naming blocking rules an allow deletes
///     and rules keeping a folder's programs blocked.
/// Why:
///     The confirmation screens include those notes while this file stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockingRulesLines, folderBlockedByOtherRulesLines } from './allow_over_rules_lines.ts';
/// ```
use crate::screen::allow_over_rules_lines::{
    blocking_rules_lines,
    folder_blocked_by_other_rules_lines,
};
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }`:
///     `Line` is one logical screen line,
///     `Span` one text run inside it and `Emphasis` the style such as command or warning.
/// Why:
///     Each confirmation or conflict line is built from spans,
///     heading runs carry heading emphasis and commands carry command emphasis.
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
///     `crate::screen::question::{ confirmation_question, confirmation_anyway_question }`
///     build the `y` or Enter questions.
/// Why:
///     Every confirmation asks `Type y` with the shared meanings,
///     and risky shared-host changes add `anyway`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationAnywayQuestion, confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::{
    confirmation_anyway_question,
    confirmation_question,
};
/// What:
///     `crate::screen::rows` helpers:
///     `program_display_name` and `program_file_name` name a program,
///     and `sanitized_path` escapes a path.
/// Why:
///     Confirmation screens name the program and show its full path safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName, programFileName, programPlaceLine, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    program_display_name,
    program_file_name,
    program_place_line,
    sanitized_path,
};
/// What:
///     `crate::screen::rule_rows::{ blocked_where_text, rule_limit_conflict_text }`
///     write the blocked path and limited port of a conflict.
/// Why:
///     The conflict screen explains which block wins and over which port or address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockedWhereText, ruleLimitConflictText } from './rule_rows.ts';
/// ```
use crate::screen::rule_rows::{
    blocked_where_text,
    rule_limit_conflict_text,
};
/// What:
///     `crate::screen::stopped::command_line` builds a line holding one command to type.
/// Why:
///     Conflict and first-confirmation screens end with a command hint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text::sanitize_external` escapes control characters in text from outside this program.
/// Why:
///     Rule names come from Windows,
///     and a hostile name must not fake a line or change the screen's colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::screen::values` holds every change value these screens take.
/// Why:
///     Values come in from the command loop and only text comes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerAlreadyHolds, BlockConflict, FolderAllowRequest, FolderBlockRequest,
///   ProgramChange } from './values.ts';
/// ```
use crate::screen::values::{
    AnswerAlreadyHolds,
    BlockConflict,
    FolderAllowRequest,
    FolderBlockRequest,
    ProgramChange,
};
/// What:
///     `crate::windows_programs::is_windows_itself` recognizes `System`,
///     the core of Windows reported without a path.
/// Why:
///     Allowing or blocking it needs its own words that say what it is and what the change means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from '../windows_programs.ts';
/// ```
use crate::windows_programs::is_windows_itself;

/// What:
///     `change_confirmation_line` builds a plain confirmation sentence line with a two-space lead.
/// Why:
///     Every confirmation line starts indented by two spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indentedLine(text: string): Line { return Line.plain(`  ${text}`); }
/// ```
fn indented_line(text: &str) -> Line {
    // What: `format!` builds an owned `String`; `&full` borrows it for `Line::plain`.
    // Why: Every confirmation sentence starts with the same two-space margin.
    let full: String = format!("  {text}");
    return Line::plain(&full);
}

/// What:
///     `program_change_confirmation_screen` shows the program file and full path before allowing or blocking it,
///     with any blocked folder,
///     signer or shared-host warning.
/// Why:
///     A change names the exact file and path,
///     and `svchost.exe` needs the warning that allowing it allows every service it hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programChangeConfirmationScreen(change: ProgramChange): Screen
/// ```
pub fn program_change_confirmation_screen(change: &ProgramChange) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The screen grows a line at a time as each consequence is added.
    let mut lines: Vec<Line> = Vec::new();
    // `.as_str()` lends the path text and `.to_string()` copies it into owned text;
    // `&str` would only borrow the path from the change record.
    let path_text: String = change.program.path.as_str().to_string();
    let file_name: String = program_file_name(&change.program.path);
    let is_allow: bool = change.action == Action::Allow;
    // What: `is_windows_itself(...)` checks the one classifier for `System`.
    // Why: System has no file path to show, so its question says what it is and what allowing or blocking does.
    if is_windows_itself(&change.program.path) {
        // The first line names System and says it is the core of Windows.
        let name_spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::styled("System", Emphasis::Name),
            Span::plain(" is the core of Windows."),
        ]);
        lines.push(Line::new(name_spans));
        // The second line says what Windows itself does on the network.
        lines.push(indented_line(
            "It opens shared folders and looks for other PCs on the network.",
        ));
        // The third line says what this answer lets Windows do or stops it doing.
        if is_allow {
            lines.push(indented_line("Allowing it lets Windows reach them."));
        } else {
            lines.push(indented_line(
                "Blocking it keeps Windows from reaching them, so shared folders may stop opening.",
            ));
        }
        lines.push(Line::empty());
        // What: `Some(confirmation_anyway_question())` wraps the `y anyway` question as the screen's question.
        // Why: A change of Windows itself asks `y anyway` before anything changes.
        return Screen::new(lines, Some(confirmation_anyway_question()));
    }
    // `&&` joins two conditions: this allows and the program runs many services.
    if is_allow && change.program.runs_many_services {
        // `Vec::from([...])` builds an owned list of spans from a fixed array.
        let first_spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::unbreakable(&path_text),
            Span::plain(" runs many parts of Windows at once."),
        ]);
        lines.push(Line::new(first_spans));
        lines.push(indented_line(
            "Allowing it would let all of them use the internet, not just the one that was stopped.",
        ));
        for rule_line in blocking_rules_lines(change) {
            lines.push(rule_line);
        }
        lines.push(Line::empty());
        // What: `Some(confirmation_anyway_question())` wraps the present variant of `Option`
        //       as the screen's question; `None` would mean no question.
        // Why: Risky shared-host changes ask `y anyway` before changing anything.
        return Screen::new(lines, Some(confirmation_anyway_question()));
    }
    let mut first_spans: Vec<Span> = Vec::new();
    first_spans.push(Span::plain("  "));
    first_spans.push(Span::styled(&file_name, Emphasis::Name));
    if is_allow {
        first_spans.push(Span::plain(" will be able to use the internet."));
    } else {
        first_spans.push(Span::plain(" will not be able to use the internet."));
    }
    lines.push(Line::new(first_spans));
    lines.push(program_place_line("  ", &change.program.path));
    // `Option<&BlockedFolder>` borrows the folder note when this program sits in a blocked folder.
    // `.as_ref()` lends the optional blocked folder as `Option<&BlockedFolder>` without moving it.
    let folder_note: Option<&crate::screen::values::BlockedFolder> = change.blocked_folder.as_ref();
    // `if let Some(folder)` runs only when the program sits inside a blocked folder.
    if let Some(folder) = folder_note {
        let folder_text: String = sanitized_path(&folder.path);
        let other: usize = folder.other_programs_blocked;
        if other == 0 {
            lines.push(indented_line(&format!(
                "You blocked its folder, {folder_text}."
            )));
        } else if other == 1 {
            lines.push(indented_line(&format!(
                "You blocked its folder, {folder_text}. The other program stays blocked."
            )));
        } else {
            lines.push(indented_line(&format!(
                "You blocked its folder, {folder_text}. The other {other} stay blocked."
            )));
        }
    }
    // `.as_deref()` lends `Option<String>` as `Option<&str>` without copying the signer text.
    let signer: Option<&str> = change.program.signer.as_deref();
    if let Some(company) = signer
        && !company.trim().is_empty()
    {
        let company_text: String = sanitize_external(company);
        lines.push(indented_line(&format!(
            "Signed by {company_text}, so this also covers its updates."
        )));
    }
    for rule_line in blocking_rules_lines(change) {
        lines.push(rule_line);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `folder_looking_line` says which folder path was searched and how many programs it holds.
/// Why:
///     Every folder change shows the full folder path,
///     and an empty folder says none were found instead of a zero count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderLookingLine(path: WindowsPath, count: number): Line
/// ```
fn folder_looking_line(
    path: &crate::windows_path::WindowsPath,
    program_count: usize,
) -> Line {
    let mut spans: Vec<Span> = Vec::new();
    // What: `mut` allows pushing runs onto the one owned `Vec<Span>`;
    //       `Span::unbreakable` marks the folder path as never wrapped.
    // Why: The lead stays plain while the path and the found count follow it.
    spans.push(Span::plain("  Looking for programs in "));
    spans.push(Span::unbreakable(path.as_str()));
    if program_count == 0 {
        spans.push(Span::plain(" ... none found."));
    } else {
        spans.push(Span::plain(&format!(" ... {program_count} found.")));
    }
    return Line::new(spans);
}

/// What:
///     `folder_block_confirmation_screen` shows which folder and how many programs it holds before blocking them all.
/// Why:
///     Blocking a folder covers every program in it and every program that appears later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderBlockConfirmationScreen(request: FolderBlockRequest): Screen
/// ```
pub fn folder_block_confirmation_screen(request: &FolderBlockRequest) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The folder block confirmation adds its warning and count sentences in order.
    let mut lines: Vec<Line> = Vec::new();
    lines.push(folder_looking_line(&request.path, request.program_count));
    lines.push(Line::empty());
    if request.program_count == 0 {
        lines.push(indented_line(
            "Programs that appear in this folder later will be blocked, by themselves.",
        ));
    } else {
        // `.min` picks the smaller value so the own count never exceeds the folder count.
        let own: usize = request
            .programs_with_own_decision
            .min(request.program_count);
        if own == 0 {
            lines.push(indented_line(
                "None of them will be able to use the internet.",
            ));
        } else {
            let keep: String = if own == 1 {
                // `.to_string()` copies the literal into owned text so both branches have one type.
                "1 of them keeps what you decided about it.".to_string()
            } else {
                format!("{own} of them keep what you decided about them.")
            };
            // `.saturating_sub` subtracts without going below zero when all keep their own answer.
            let rest: usize = request.program_count.saturating_sub(own);
            if rest == 0 {
                lines.push(indented_line(&format!(
                    "{keep} None of them follows this folder decision."
                )));
            } else {
                lines.push(indented_line(&format!(
                    "{keep} The rest will be stopped from using the internet."
                )));
            }
        }
        lines.push(indented_line(
            "Programs that appear in this folder later are blocked too, by themselves.",
        ));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `folder_allow_confirmation_screen` shows which folder and how many programs it holds before allowing them all.
/// Why:
///     Allowing a folder covers every program in it and every program that appears later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAllowConfirmationScreen(request: FolderAllowRequest): Screen
/// ```
pub fn folder_allow_confirmation_screen(request: &FolderAllowRequest) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(folder_looking_line(&request.path, request.program_count));
    lines.push(Line::empty());
    if request.program_count == 0 {
        lines.push(indented_line(
            "Programs that appear in this folder later will be allowed, by themselves.",
        ));
    } else {
        let own: usize = request
            .programs_with_own_decision
            .min(request.program_count);
        let blocked: usize = request.programs_blocked_by_other_rules;
        if own == 0 {
            if blocked == 0 {
                lines.push(indented_line(
                    "All of them will be able to use the internet.",
                ));
            }
        } else {
            let keep: String = if own == 1 {
                "1 of them keeps what you decided about it.".to_string()
            } else {
                format!("{own} of them keep what you decided about them.")
            };
            let rest: usize = request.program_count.saturating_sub(own);
            if rest == 0 {
                lines.push(indented_line(&format!(
                    "{keep} None of them follows this folder decision."
                )));
            } else if blocked == 0 {
                lines.push(indented_line(&format!(
                    "{keep} The rest can use the internet."
                )));
            } else {
                lines.push(indented_line(&keep));
            }
        }
        // "Of them" means the programs that were found,
        // so this stands before the sentence about later ones.
        for blocked_line in folder_blocked_by_other_rules_lines(request) {
            lines.push(blocked_line);
        }
        lines.push(indented_line(
            "Programs that appear in this folder later are allowed too, by themselves.",
        ));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `already_holds_screen` says the program already has the answer asked for and nothing changed.
/// Why:
///     Repeating a stored answer does not change anything and says who set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alreadyHoldsScreen(value: AnswerAlreadyHolds): Screen
/// ```
pub fn already_holds_screen(value: &AnswerAlreadyHolds) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The already-holds screen adds its sentence and the nothing-changed line.
    let mut lines: Vec<Line> = Vec::new();
    let name: String = program_display_name(&value.program);
    let first: String = if value.action == Action::Allow {
        format!("  {name} can already use the internet. You allowed it.")
    } else {
        format!("  {name} is already blocked. You blocked it.")
    };
    lines.push(Line::plain(&first));
    lines.push(Line::plain("  Nothing was changed."));
    return Screen::new(lines, None);
}

/// What:
///     `block_conflict_screen` explains that Windows lets a wider block win over a limited allow.
/// Why:
///     A narrow allow under a blocked folder or program stays blocked,
///     and the person needs to know why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockConflictScreen(value: BlockConflict): Screen
/// ```
pub fn block_conflict_screen(value: &BlockConflict) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let name: String = program_display_name(&value.program);
    let limit_clause: String = rule_limit_conflict_text(value.allow.target.limit());
    lines.push(Line::plain(&format!(
        "  {name} stays blocked{limit_clause}."
    )));
    let blocked_path: String = blocked_where_text(&value.block.target);
    lines.push(Line::plain(&format!(
        "  You blocked {blocked_path}, and Windows lets a block win over an allow."
    )));
    lines.push(command_line("  To change that:  ", "wfwc rules", ""));
    return Screen::new(lines, None);
}

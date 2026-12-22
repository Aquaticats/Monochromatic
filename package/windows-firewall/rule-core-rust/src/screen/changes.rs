//! What:
//!     Confirmation screens before a change:
//!     allowing or blocking a program,
//!     blocking or allowing a folder,
//!     opening a port,
//!     undoing the last change,
//!     and conflicts or answers that already hold.
//! Why:
//!     Every change shows its full path and consequences before asking `y`,
//!     and Enter alone leaves it unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programChangeConfirmationScreen(change: ProgramChange): Screen
//! export function openPortConfirmationScreen(request: OpenPortRequest): Screen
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
///     `crate::screen::Screen` is the screen value these builders return.
/// Why:
///     A confirmation screen is lines plus its question at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Screen, Span }` are the screen structure and layout pieces.
/// Why:
///     Confirmation screens are lines of emphasised spans plus a question at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Screen, Span } from './layout.ts';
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
///     `crate::screen::rows` writes aligned words for paths,
///     program names and conflict limits.
/// Why:
///     Confirmation and conflict screens use the same safe path and name wording as lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName, programFileName, sanitizedPath } from './rows.ts';
/// import { ruleChoiceDescription } from './rule_choices.ts';
/// import { blockedWhereText, ruleLimitConflictText } from './rule_rows.ts';
/// ```
use crate::screen::rows::{
    program_display_name,
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::rule_choices::rule_choice_description` writes what a rule choice does.
/// Why:
///     Undoing a deletion names the rule that comes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceDescription } from './rule_choices.ts';
/// ```
use crate::screen::rule_choices::rule_choice_description;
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
///     `crate::screen::text::{ format_ago, sanitize_external }` speak elapsed time
///     and escape external text.
/// Why:
///     Undo says how long ago the change happened,
///     and rule names come from Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatAgo, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_ago,
    sanitize_external,
};
/// What:
///     `crate::screen::values` holds every change value these screens take.
/// Why:
///     Values come in from the command loop and only text comes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerAlreadyHolds, BlockConflict, FolderAllowRequest, FolderBlockRequest,
///   OpenPortRequest, ProgramChange, UndoConfirmation, UndoneChange } from './values.ts';
/// ```
use crate::screen::values::{
    AnswerAlreadyHolds,
    BlockConflict,
    FolderAllowRequest,
    FolderBlockRequest,
    OpenPortRequest,
    ProgramChange,
    UndoConfirmation,
    UndoneChange,
};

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
    let mut lines: Vec<Line> = Vec::new();
    let path_text: String = change.program.path.as_str().to_string();
    let is_allow: bool = change.action == Action::Allow;
    if is_allow && change.program.runs_many_services {
        let first_spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::unbreakable(&path_text),
            Span::plain(" runs many parts of Windows at once."),
        ]);
        lines.push(Line::new(first_spans));
        lines.push(indented_line(
            "Allowing it would let all of them use the internet, not just the one that was stopped.",
        ));
        lines.push(Line::empty());
        return Screen::new(lines, Some(confirmation_anyway_question()));
    }
    let file_name: String = program_file_name(&change.program.path);
    let mut first_spans: Vec<Span> = Vec::new();
    first_spans.push(Span::plain("  "));
    first_spans.push(Span::styled(&file_name, Emphasis::Name));
    if is_allow {
        first_spans.push(Span::plain(" will be able to use the internet."));
    } else {
        first_spans.push(Span::plain(" will not be able to use the internet."));
    }
    lines.push(Line::new(first_spans));
    let path_spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::unbreakable(change.program.path.as_str()),
    ]);
    lines.push(Line::new(path_spans));
    // `Option<&BlockedFolder>` borrows the folder note when this program sits in a blocked folder.
    let folder_note: Option<&crate::screen::values::BlockedFolder> = change.blocked_folder.as_ref();
    if let Some(folder) = folder_note {
        let folder_text: String = sanitized_path(&folder.path);
        let other: usize = folder.other_programs_blocked;
        if other == 1 {
            lines.push(indented_line(&format!(
                "You blocked its folder, {folder_text}. The other 1 stays blocked."
            )));
        } else {
            lines.push(indented_line(&format!(
                "You blocked its folder, {folder_text}. The other {other} stay blocked."
            )));
        }
    }
    let signer: Option<&str> = change.program.signer.as_deref();
    if let Some(company) = signer
        && !company.trim().is_empty()
    {
        let company_text: String = sanitize_external(company);
        lines.push(indented_line(&format!(
            "Signed by {company_text}, so this also covers its updates."
        )));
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
    let mut lines: Vec<Line> = Vec::new();
    lines.push(folder_looking_line(&request.path, request.program_count));
    lines.push(Line::empty());
    if request.program_count == 0 {
        lines.push(indented_line(
            "Programs that appear in this folder later will be blocked, by themselves.",
        ));
    } else {
        lines.push(indented_line(
            "None of them will be able to use the internet.",
        ));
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
        lines.push(indented_line(
            "All of them will be able to use the internet.",
        ));
        lines.push(indented_line(
            "Programs that appear in this folder later are allowed too, by themselves.",
        ));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `open_port_confirmation_screen` says who waits on a port,
///     which rule turns visitors away and what opening it lets in.
/// Why:
///     `wfwc open` shows the waiting program and the deleted rule before asking `y`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPortConfirmationScreen(request: OpenPortRequest): Screen
/// ```
pub fn open_port_confirmation_screen(request: &OpenPortRequest) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let port: u16 = request.port;
    // `Option<&BlockingRule>` borrows a matching rule when one turns visitors away.
    let blocking: Option<&crate::screen::values::BlockingRule> = request.blocking_rule.as_ref();
    let waiting: Option<&crate::word_lookup_types::ProgramMatch> = request.waiting_program.as_ref();
    if let Some(program) = waiting {
        let name: String = program_display_name(program);
        lines.push(indented_line(&format!(
            "{name} is waiting for visitors on port {port}."
        )));
        if let Some(rule) = blocking {
            let rule_name: String = sanitize_external(&rule.name);
            if rule.came_with_windows {
                lines.push(indented_line(&format!(
                    "A rule named \"{rule_name}\" turns them away. Windows made it when its pop-up was closed."
                )));
            } else {
                lines.push(indented_line(&format!(
                    "A rule named \"{rule_name}\" turns them away."
                )));
            }
        }
        lines.push(Line::empty());
    } else {
        lines.push(indented_line(&format!(
            "Nothing on this PC is waiting for visitors on port {port} right now."
        )));
        lines.push(indented_line("Start the server first if you expected one."));
        lines.push(Line::empty());
    }
    if blocking.is_some() {
        lines.push(indented_line(
            "This deletes that rule, and lets in people on your home network.",
        ));
    } else if waiting.is_some() {
        lines.push(indented_line("This lets in people on your home network."));
    } else {
        lines.push(indented_line(
            "This lets in people on your home network as soon as something does.",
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

/// What:
///     `undo_confirmation_screen` says how long ago the last change happened and what undo will do.
/// Why:
///     `wfwc undo` confirms what returns to the firewall,
///     including a deleted rule's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoConfirmationScreen(undo: UndoConfirmation, now: number): Screen
/// ```
pub fn undo_confirmation_screen(
    undo: &UndoConfirmation,
    now_unix_seconds: i64,
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let seconds_ago: i64 = now_unix_seconds.saturating_sub(undo.changed_at_unix_seconds);
    let ago: String = format_ago(seconds_ago);
    // `match` picks the earlier change's kind without moving the borrowed value.
    match &undo.change {
        UndoneChange::ProgramAllowed {
            path,
        } => {
            let file_name: String = program_file_name(path);
            lines.push(indented_line(&format!(
                "{ago} you allowed {file_name}. It will be blocked again."
            )));
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        UndoneChange::ProgramBlocked {
            path,
        } => {
            let file_name: String = program_file_name(path);
            lines.push(indented_line(&format!(
                "{ago} you blocked {file_name}. It will be allowed again."
            )));
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        UndoneChange::FolderAllowed {
            path,
        } => {
            let folder_text: String = sanitized_path(path);
            lines.push(indented_line(&format!(
                "{ago} you allowed the folder {folder_text}. It will be blocked again."
            )));
        }
        UndoneChange::FolderBlocked {
            path,
        } => {
            let folder_text: String = sanitized_path(path);
            lines.push(indented_line(&format!(
                "{ago} you blocked the folder {folder_text}. It will be allowed again."
            )));
        }
        UndoneChange::PortOpened {
            port,
            restored_rule_name,
        } => {
            lines.push(indented_line(&format!(
                "{ago} you let in visitors on port {port}. They will be turned away again."
            )));
            // `Option<&String>` is either the rule name that returns or nothing.
            let restored: Option<&String> = restored_rule_name.as_ref();
            if let Some(rule_name) = restored {
                let safe_name: String = sanitize_external(rule_name);
                lines.push(indented_line(&format!(
                    "The rule \"{safe_name}\" comes back."
                )));
            }
        }
        UndoneChange::RuleDeleted {
            rule,
        } => {
            let description: String = rule_choice_description(rule);
            lines.push(indented_line(&format!(
                "{ago} you deleted a rule that {description}. It comes back."
            )));
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

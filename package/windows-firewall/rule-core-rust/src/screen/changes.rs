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
///     `sanitized_path` escapes a path and `waiting_program_display_name` names a waiting program.
/// Why:
///     Confirmation screens name the program and show its full path safely,
///     and the conflict screens name the waiting program the same way the lists do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName, programFileName, sanitizedPath, waitingProgramDisplayName } from './rows.ts';
/// ```
use crate::screen::rows::{
    program_display_name,
    program_file_name,
    sanitized_path,
    waiting_program_display_name,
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
///     `crate::screen::text::sanitize_external` escapes control characters in text
///     that came from outside this program.
/// Why:
///     Rule names and paths come from Windows,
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
///   OpenPortRequest, ProgramChange, UndoConfirmation, UndoneChange } from './values.ts';
/// ```
use crate::screen::values::{
    AnswerAlreadyHolds,
    BlockConflict,
    FolderAllowRequest,
    FolderBlockRequest,
    OpenPortRequest,
    ProgramChange,
    WaitingProgram,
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
    let is_allow: bool = change.action == Action::Allow;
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
        lines.push(Line::empty());
        // What: `Some(confirmation_anyway_question())` wraps the present variant of `Option`
        //       as the screen's question; `None` would mean no question.
        // Why: Risky shared-host changes ask `y anyway` before changing anything.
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
        if own == 0 {
            lines.push(indented_line(
                "All of them will be able to use the internet.",
            ));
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
            } else {
                lines.push(indented_line(&format!(
                    "{keep} The rest can use the internet."
                )));
            }
        }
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
    // `.as_ref()` lends the optional blocking rule without moving it out of the request.
    let blocking: Option<&crate::screen::values::BlockingRule> = request.blocking_rule.as_ref();
    // `&request.waiting_program` borrows the waiting program enum read-only;
    // `match` on it below reads each case without cloning.
    let waiting: &WaitingProgram = &request.waiting_program;
    if let WaitingProgram::Named {
        program,
        services,
    } = waiting
    {
        let name: String = waiting_program_display_name(program, services.as_slice());
        lines.push(indented_line(&format!(
            "{name} is waiting for visitors on port {port}."
        )));
        let path_spans: Vec<Span> =
            Vec::from([Span::plain("  "), Span::unbreakable(program.path.as_str())]);
        lines.push(Line::new(path_spans));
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
    // `matches!` checks one variant without reading its fields.
    } else if matches!(waiting, WaitingProgram::Unnamed) {
        lines.push(indented_line(&format!(
            "A program is waiting for visitors on port {port}, but Windows does not tell its name."
        )));
        lines.push(indented_line(
            "Something is on this port, so opening it lets people in.",
        ));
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
    // `.is_some()` is true when an optional blocking rule is present.
    if blocking.is_some() {
        lines.push(indented_line(
            "This deletes that rule, and lets in people on your home network.",
        ));
    } else if matches!(waiting, WaitingProgram::Nothing) {
        lines.push(indented_line(
            "This lets in people on your home network as soon as something does.",
        ));
    } else {
        lines.push(indented_line("This lets in people on your home network."));
    }
    if let Some(other_name) = &request.other_rule_letting_visitors_in {
        let safe_name: String = sanitize_external(other_name);
        lines.push(indented_line(&format!(
            "The rule \"{safe_name}\" also lets visitors in on port {port}."
        )));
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

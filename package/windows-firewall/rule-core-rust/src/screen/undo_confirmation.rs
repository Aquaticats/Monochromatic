//! What:
//!     The confirmation screen shown before undoing the last change.
//! Why:
//!     Undo names how long ago the change happened and what will be taken back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function undoConfirmationScreen(undo: UndoConfirmation, now: number): Screen
//! ```

/// What:
///     `crate::screen::Screen` is the screen value this builder returns.
/// Why:
///     Undo is lines plus its confirmation question.
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Line, Span }` are the screen structure pieces.
/// Why:
///     Undo lines are built from spans.
use crate::screen::layout::{
    Line,
    Span,
};
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` question.
/// Why:
///     Undo asks before changing anything.
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::{ program_file_name, sanitized_path }` name paths safely.
/// Why:
///     Undo shows the program or folder path safely.
use crate::screen::rows::{
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::rule_choices::rule_choice_description` writes what a rule does.
/// Why:
///     Undo names the rule that returns or goes back.
use crate::screen::rule_choices::rule_choice_description;
/// What:
///     `crate::screen::text::{ format_ago, sanitize_external }` speak elapsed time and escape external text.
/// Why:
///     Undo says how long ago the change happened and keeps stranger names safe.
use crate::screen::text::{
    format_ago,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ UndoConfirmation, UndoneChange }` are the undo shapes.
/// Why:
///     Undo renders every earlier change kind.
use crate::screen::values::{
    UndoConfirmation,
    UndoneChange,
};

/// What:
///     `indented_line` wraps one sentence in the two-space screen margin.
/// Why:
///     Undo lines share the indentation of every confirmation screen.
fn indented_line(text: &str) -> Line {
    let full: String = format!("  {text}");
    return Line::plain(&full);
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
        UndoneChange::RuleChanged {
            rule,
        } => {
            let description: String = rule_choice_description(rule);
            lines.push(indented_line(&format!(
                "{ago} you changed a rule that {description}. It goes back to what it did before."
            )));
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

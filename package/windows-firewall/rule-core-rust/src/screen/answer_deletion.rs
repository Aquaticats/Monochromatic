//! What:
//!     The screens for forgetting one of the person's own answers:
//!     a program answer,
//!     a folder answer or a port answer.
//! Why:
//!     Deleting an own answer says what happens to the program,
//!     its folder programs or its port visitors before asking `y`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function deleteOwnAnswerConfirmationScreen(deletion: OwnAnswerDeletion): Screen
//! ```

/// What:
///     `crate::rule::Action` is the stored action of the folder answer that decides again.
/// Why:
///     Forgetting a covered program answer says whether its folder answer blocks or allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from '../rule.ts';
/// ```
use crate::rule::Action;
/// What:
///     `crate::screen::Screen` is the screen value this builder returns.
/// Why:
///     A deletion screen is lines plus its question at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Line, Span }` are the screen structure and layout pieces.
/// Why:
///     A deletion screen is lines of spans,
///     and a full program or folder path stays whole.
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
///     Forgetting an answer uses the shared confirmation meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::program_file_name` names a program file in a deletion sentence.
/// Why:
///     A program answer is named by its file name while its full path follows on its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName } from './rows.ts';
/// ```
use crate::screen::rows::program_file_name;
/// What:
///     `crate::screen::text::format_plural` speaks a folder count with singular and plural.
/// Why:
///     A folder deletion says how many programs in the folder lose the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural } from './text.ts';
/// ```
use crate::screen::text::format_plural;
/// What:
///     `crate::screen::values::OwnAnswerDeletion` holds the answer deletion kind and its facts.
/// Why:
///     These screens take a plain deletion value rather than reading stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnAnswerDeletion } from './values.ts';
/// ```
use crate::screen::values::OwnAnswerDeletion;
/// What:
///     `crate::windows_path::WindowsPath` is the crate's case-insensitive Windows path text.
/// Why:
///     Program and folder answers carry the full Windows path the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `action_word` writes `blocked` or `allowed` for the folder answer that decides again.
/// Why:
///     The sentence after forgetting a covered program answer names the folder answer's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionWord(action: Action): string
/// ```
fn action_word(action: Action) -> &'static str {
    if action == Action::Allow {
        return "allowed";
    }
    return "blocked";
}

/// What:
///     `program_forget_line` writes what happens to a program once its own answer is forgotten.
/// Why:
///     A program is stopped again,
///     may use the internet,
///     or falls back to the wider folder answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programForgetLine(fileName: string, defaultAllows: boolean, widerFolder: Action | undefined): Line
/// ```
fn program_forget_line(
    file_name: &str,
    programs_without_answer_may_use_internet: Option<bool>,
    wider_folder_action: Option<Action>,
) -> Line {
    if let Some(action) = wider_folder_action {
        return Line::plain(&format!(
            "  This forgets what you decided about {file_name}. What you decided about its folder counts again: {}.",
            action_word(action)
        ));
    }
    match programs_without_answer_may_use_internet {
        Some(true) => {
            return Line::plain(&format!(
                "  This forgets what you decided about {file_name}. It can use the internet, like any program you did not decide on."
            ));
        }
        Some(false) => {
            return Line::plain(&format!(
                "  This forgets what you decided about {file_name}. It will be stopped again until you decide."
            ));
        }
        None => {
            return Line::plain(&format!(
                "  This forgets what you decided about {file_name}. What Windows does with it then could not be read."
            ));
        }
    }
}

/// What:
///     `folder_forget_line` writes which folder decision is forgotten and how many programs it covered.
/// Why:
///     A folder decision keeps the whole folder path and states the program count in spoken plural words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderForgetLine(path: WindowsPath, programCount: number): Line
/// ```
fn folder_forget_line(
    path: &WindowsPath,
    program_count: usize,
) -> Line {
    let programs: String = format_plural(program_count, "program", "programs");
    let tail: String = format!(" and the {programs} in it.");
    let spans: Vec<Span> = Vec::from([
        Span::plain("  This forgets what you decided about "),
        Span::unbreakable(path.as_str()),
        Span::plain(&tail),
    ]);
    return Line::new(spans);
}

/// What:
///     `folder_after_line` writes what folder programs do once their folder decision is forgotten.
/// Why:
///     The same deletion says how many keep their own decision,
///     whether uncovered programs are stopped again,
///     or what Windows does when the decision is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAfterLine(programCount: number, programsWithoutAnswerMayUseInternet: boolean | null,
///   programsWithOwnDecision: number): Line
/// ```
fn folder_after_line(
    program_count: usize,
    programs_without_answer_may_use_internet: Option<bool>,
    programs_with_own_decision: usize,
) -> Line {
    if program_count == 0 {
        return Line::plain("  There are no programs in it now.");
    }
    let own: usize = programs_with_own_decision.min(program_count);
    let without: usize = program_count.saturating_sub(own);
    let mut sentences: Vec<String> = Vec::new();
    if own > 0 {
        let own_word: String = if own == 1 {
            "1 program keeps what you decided about it.".to_string()
        } else {
            format!("{own} programs keep what you decided about them.")
        };
        sentences.push(own_word);
    }
    if without > 0 {
        let pronoun: &str = if without == 1 { "it" } else { "them" };
        let subject: String = if own == 0 {
            String::new()
        } else if without == 1 {
            "The other program ".to_string()
        } else {
            format!("The other {without} programs ")
        };
        let rest: String = match programs_without_answer_may_use_internet {
            Some(true) => {
                if own == 0 && without == 1 {
                    "It can use the internet, like any program you did not decide on.".to_string()
                } else if own == 0 {
                    "They can use the internet, like any program you did not decide on.".to_string()
                } else {
                    format!(
                        "{subject}can use the internet, like any program you did not decide on."
                    )
                }
            }
            Some(false) => match (own == 0, without == 1) {
                (true, false) => "They will be stopped again until you decide.".to_string(),
                (true, true) => "It will be stopped again until you decide.".to_string(),
                (false, _) => format!("{subject}will be stopped again until you decide."),
            },
            None => format!("What Windows does with {pronoun} then could not be read."),
        };
        sentences.push(rest);
    } else {
        sentences.push("None of them follows this folder decision.".to_string());
    }
    return Line::plain(&format!("  {}", sentences.join(" ")));
}

/// What:
///     `delete_own_answer_confirmation_screen` shows what forgetting one own answer does before asking `y`.
/// Why:
///     Deleting a program,
///     folder or port answer explains the consequence and shows every full path before Windows changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteOwnAnswerConfirmationScreen(deletion: OwnAnswerDeletion): Screen
/// ```
pub fn delete_own_answer_confirmation_screen(deletion: &OwnAnswerDeletion) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    // `match` reads the deletion kind without moving its owned path text.
    match deletion {
        OwnAnswerDeletion::Program {
            path,
            programs_without_answer_may_use_internet,
            wider_folder_action,
        } => {
            let file_name: String = program_file_name(path);
            lines.push(program_forget_line(
                &file_name,
                *programs_without_answer_may_use_internet,
                *wider_folder_action,
            ));
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        OwnAnswerDeletion::Folder {
            path,
            program_count,
            programs_without_answer_may_use_internet,
            programs_with_own_decision,
        } => {
            lines.push(folder_forget_line(path, *program_count));
            lines.push(folder_after_line(
                *program_count,
                *programs_without_answer_may_use_internet,
                *programs_with_own_decision,
            ));
        }
        OwnAnswerDeletion::Port {
            port,
            other_rule_name,
            other_rules_read_failed,
        } => {
            if let Some(name) = other_rule_name {
                let safe_name: String = crate::screen::text::sanitize_external(name);
                lines.push(Line::plain(&format!(
                    "  This forgets what you decided about port {port}. The rule \"{safe_name}\" still lets them in."
                )));
            } else if *other_rules_read_failed {
                lines.push(Line::plain(&format!(
                    "  This forgets what you decided about port {port}. What else lets visitors in could not be read."
                )));
            } else {
                lines.push(Line::plain(&format!(
                    "  This closes port {port} again. Visitors will be turned away."
                )));
            }
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

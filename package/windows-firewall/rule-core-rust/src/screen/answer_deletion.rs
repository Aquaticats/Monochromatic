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
    programs_without_answer_may_use_internet: bool,
    wider_folder_action: Option<Action>,
) -> Line {
    if let Some(action) = wider_folder_action {
        return Line::plain(&format!(
            "  This forgets your answer for {file_name}. Your answer for its folder decides again: {}.",
            action_word(action)
        ));
    }
    if programs_without_answer_may_use_internet {
        return Line::plain(&format!(
            "  This forgets your answer for {file_name}. It can use the internet, like any program you did not decide on."
        ));
    }
    return Line::plain(&format!(
        "  This forgets your answer for {file_name}. It will be stopped again until you decide."
    ));
}

/// What:
///     `folder_forget_line` writes which folder answer is forgotten and how many programs it covered.
/// Why:
///     A folder deletion keeps the whole folder path and states the program count in spoken plural words.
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
        Span::plain("  This forgets your answer for "),
        Span::unbreakable(path.as_str()),
        Span::plain(&tail),
    ]);
    return Line::new(spans);
}

/// What:
///     `folder_after_line` writes what folder programs do once their folder answer is forgotten.
/// Why:
///     The same deletion says whether uncovered programs are stopped again or may use the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAfterLine(programsWithoutAnswerMayUseInternet: boolean): Line
/// ```
fn folder_after_line(
    program_count: usize,
    programs_without_answer_may_use_internet: bool,
) -> Line {
    if program_count == 0 {
        return Line::plain("  There are no programs in it now.");
    }
    if programs_without_answer_may_use_internet {
        if program_count == 1 {
            return Line::plain(
                "  With no other answer, it can use the internet, like any program you did not decide on.",
            );
        }
        return Line::plain(
            "  Unanswered programs in it can use the internet, like any program you did not decide on.",
        );
    }
    if program_count == 1 {
        return Line::plain("  With no other answer, it will be stopped again until you decide.");
    }
    return Line::plain(
        "  Programs in it without another answer will be stopped again until you decide.",
    );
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
        } => {
            lines.push(folder_forget_line(path, *program_count));
            lines.push(folder_after_line(
                *program_count,
                *programs_without_answer_may_use_internet,
            ));
        }
        OwnAnswerDeletion::Port {
            port,
        } => {
            lines.push(Line::plain(&format!(
                "  This forgets your answer for port {port}. Other rules and Windows decide who reaches it."
            )));
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

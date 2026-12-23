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
///     `crate::screen::layout::Line` is one logical screen line and `Span` one styled text run inside it.
/// Why:
///     A deletion screen is lines of spans,
///     and a full program or folder path stays whole as an unbreakable `Span`.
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
use crate::screen::values::{
    OtherRuleDecision,
    OtherRuleProgramDecision,
    OwnAnswerDeletion,
};
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case,
///     where a plain `String` would treat `C:\Games` and `c:\games` as different.
/// Why:
///     Program and folder answers carry the full Windows path the person chose,
///     and the deletion screen shows it through `as_str` without copying.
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
    // `if` compares the two stored action kinds; the result is a `&'static str` literal
    // that lives for the whole program, so no `String` allocation is needed.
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
    deciding_rule: Option<&OtherRuleDecision>,
    other_rules_read_failed: bool,
) -> Line {
    // `if let Some(decision)` names the rule of Windows or another program that decides after deletion.
    if let Some(decision) = deciding_rule {
        // `sanitize_external` strips control characters from the stored rule name.
        let safe_name: String = crate::screen::text::sanitize_external(&decision.rule_name);
        // An allowing rule still lets the program use the internet.
        if decision.action == Action::Allow {
            return Line::plain(&format!(
                "  This forgets what you decided about {file_name}. The rule \"{safe_name}\" still lets it use the internet."
            ));
        }
        // A blocking rule still keeps the program off the internet.
        return Line::plain(&format!(
            "  This forgets what you decided about {file_name}. The rule \"{safe_name}\" still keeps it off the internet."
        ));
    }
    // A folder block cannot be overridden by another rule's allow, so only uncertain cases speak of unread rules.
    if other_rules_read_failed && wider_folder_action != Some(Action::Block) {
        // `could not be read` says the deciding rules are unknown rather than absent.
        return Line::plain(&format!(
            "  This forgets what you decided about {file_name}. What other rules do with it then could not be read."
        ));
    }
    // What: `if let Some(action)` runs only when a wider folder answer exists;
    //       `Option<Action>` is Rust's "value or nothing" wrapper.
    // Why: A program covered by a folder decision falls back to that folder answer.
    if let Some(action) = wider_folder_action {
        // `&format!(...)` builds an owned `String` and borrows it for `Line::plain`.
        return Line::plain(&format!(
            "  This forgets what you decided about {file_name}. What you decided about its folder counts again: {}.",
            action_word(action)
        ));
    }
    // `match` picks between Windows allowing,
    // stopping and unknown behaviour for a program without a folder answer.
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
    // `format_plural` returns the spoken count with the singular or plural noun.
    let programs: String = format_plural(program_count, "program", "programs");
    let tail: String = format!(" and the {programs} in it.");
    // What: `Vec::from([...])` makes an owned list from a fixed array of spans;
    //       `Span::unbreakable` marks the path as text that must never be wrapped.
    // Why: The folder path stays whole on its line even in a narrow terminal.
    let spans: Vec<Span> = Vec::from([
        Span::plain("  This forgets what you decided about "),
        Span::unbreakable(path.as_str()),
        Span::plain(&tail),
    ]);
    // `Line::new` is the screen line constructor; no `;` value is returned here directly.
    return Line::new(spans);
}

/// What:
///     `folder_other_rule_sentence` names one rule of Windows or another program deciding about a folder program.
/// Why:
///     Deleting a folder decision names the rule that still blocks or lets that program out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderOtherRuleSentence(decision: OtherRuleProgramDecision): string
/// ```
fn folder_other_rule_sentence(decision: &OtherRuleProgramDecision) -> String {
    // `program_file_name` shows only the last part of the program path.
    let program: String = program_file_name(&decision.path);
    // `sanitize_external` strips control characters from the stored rule name.
    let safe_name: String = crate::screen::text::sanitize_external(&decision.rule_name);
    // An allowing rule lets the program use the internet.
    if decision.action == Action::Allow {
        return format!("The rule \"{safe_name}\" lets {program} use the internet.");
    }
    // A blocking rule keeps the program off the internet.
    return format!("The rule \"{safe_name}\" keeps {program} off the internet.");
}

/// What:
///     `folder_after_line` writes what folder programs do once their folder decision is forgotten.
/// Why:
///     The same deletion says how many keep their own decision,
///     names rules of Windows deciding about some programs,
///     and says whether the rest are stopped again or what Windows does when the decision is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAfterLine(programCount: number, programsWithoutAnswerMayUseInternet: boolean | null,
///   programsWithOwnDecision: number, otherRuleDecisions: OtherRuleProgramDecision[],
///   otherRulesReadFailed: boolean): Line
/// ```
fn folder_after_line(
    program_count: usize,
    programs_without_answer_may_use_internet: Option<bool>,
    programs_with_own_decision: usize,
    other_rule_decisions: &[OtherRuleProgramDecision],
    other_rules_read_failed: bool,
) -> Line {
    if program_count == 0 {
        return Line::plain("  There are no programs in it now.");
    }
    // What: `.min` picks the smaller of two counts and `.saturating_sub` subtracts without going
    //       below zero, since the stored own count can never exceed the folders count.
    // Why: A wrong stored count must not underflow a `usize` and panic.
    let own: usize = programs_with_own_decision.min(program_count);
    let without: usize = program_count.saturating_sub(own);
    // What: `Vec::new()` starts an empty owned list of `String`;
    //       `String` is owned growable text where `&str` only borrows.
    // Why: Each consequence is one sentence pushed before they are joined.
    let mut sentences: Vec<String> = Vec::new();
    if own > 0 {
        // `.to_string()` copies a borrowed literal into an owned `String`.
        let own_word: String = if own == 1 {
            "1 program keeps what you decided about it.".to_string()
        } else {
            format!("{own} programs keep what you decided about them.")
        };
        sentences.push(own_word);
    }
    if without == 0 {
        sentences.push("None of them follows this folder decision.".to_string());
        // `.join(" ")` puts one space between the sentences.
        return Line::plain(&format!("  {}", sentences.join(" ")));
    }
    // `affected` counts uncovered programs with a named rule of Windows or another program.
    let affected: usize = other_rule_decisions.len().min(without);
    // Each listed deciding rule adds its sentence about that program.
    for decision in other_rule_decisions.iter().take(affected) {
        sentences.push(folder_other_rule_sentence(decision));
    }
    // `saturating_sub` counts programs left for the folder deletion to decide without going below zero.
    let remaining: usize = without.saturating_sub(affected);
    // Unread rules leave every remaining program's future unknown.
    if other_rules_read_failed && affected == 0 {
        // `if` picks the pronoun for one remaining program or several.
        let pronoun: &str = if remaining == 1 { "it" } else { "them" };
        sentences.push(format!(
            "What other rules do with {pronoun} then could not be read."
        ));
        return Line::plain(&format!("  {}", sentences.join(" ")));
    }
    if remaining > 0 {
        // `if` picks the pronoun for one remaining program or several.
        let pronoun: &str = if remaining == 1 { "it" } else { "them" };
        // `bool` says whether the rest starts a new sentence with no earlier subject.
        let no_subject: bool = own == 0 && affected == 0;
        // `if` picks the subject naming the programs left after own decisions and named rules.
        let subject: String = if no_subject {
            // `String::new()` is the empty owned text, the same as `""` but growable.
            String::new()
        } else if affected > 0 {
            // Named rules already took the earlier programs, so the rest are the remaining ones.
            if remaining == 1 {
                "The remaining program ".to_string()
            } else {
                format!("The remaining {remaining} programs ")
            }
        } else if remaining == 1 {
            "The other program ".to_string()
        } else {
            format!("The other {remaining} programs ")
        };
        // `match` on `Option<bool>` gives three arms: Windows allows, stops, or could not be read.
        let rest: String = match programs_without_answer_may_use_internet {
            Some(true) => {
                // One program without an earlier subject speaks of "It".
                if no_subject && remaining == 1 {
                    "It can use the internet, like any program you did not decide on.".to_string()
                } else if no_subject {
                    // Several programs without an earlier subject speak of "They".
                    "They can use the internet, like any program you did not decide on.".to_string()
                } else {
                    format!(
                        "{subject}can use the internet, like any program you did not decide on."
                    )
                }
            }
            Some(false) => {
                // One program without an earlier subject speaks of "It".
                if no_subject && remaining == 1 {
                    "It will be stopped again until you decide.".to_string()
                } else if no_subject {
                    // Several programs without an earlier subject speak of "They".
                    "They will be stopped again until you decide.".to_string()
                } else {
                    format!("{subject}will be stopped again until you decide.")
                }
            }
            None => format!("What Windows does with {pronoun} then could not be read."),
        };
        sentences.push(rest);
    }
    // `.join(" ")` joins the owned sentences with one space between them.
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
    // What: `Vec::new()` starts an empty owned list of `Line`;
    //       each arm below pushes the sentences for one deletion kind.
    // Why: The screen grows while the deletion kind is read.
    let mut lines: Vec<Line> = Vec::new();
    // `match` reads the deletion kind without moving its owned path text.
    match deletion {
        OwnAnswerDeletion::Program {
            path,
            programs_without_answer_may_use_internet,
            wider_folder_action,
            deciding_rule,
            other_rules_read_failed,
        } => {
            let file_name: String = program_file_name(path);
            // `*` reads the `bool` and `Option<Action>` out of the borrowed record;
            // `bool` and `Action` are `Copy`, so this copies instead of moving.
            lines.push(program_forget_line(
                &file_name,
                *programs_without_answer_may_use_internet,
                *wider_folder_action,
                deciding_rule.as_ref(),
                *other_rules_read_failed,
            ));
            // `Vec::from([...])` makes the path line's spans from a fixed array.
            let path_spans: Vec<Span> =
                Vec::from([Span::plain("  "), Span::unbreakable(path.as_str())]);
            lines.push(Line::new(path_spans));
        }
        OwnAnswerDeletion::Folder {
            path,
            program_count,
            programs_without_answer_may_use_internet,
            programs_with_own_decision,
            other_rule_decisions,
            other_rules_read_failed,
        } => {
            lines.push(folder_forget_line(path, *program_count));
            lines.push(folder_after_line(
                *program_count,
                *programs_without_answer_may_use_internet,
                *programs_with_own_decision,
                other_rule_decisions.as_slice(),
                *other_rules_read_failed,
            ));
        }
        OwnAnswerDeletion::Port {
            port,
            other_rule_name,
            other_rules_read_failed,
        } => {
            // What: `if let Some(name)` runs only when another rule also lets visitors in;
            //       `other_rule_name` is `Option<String>`.
            // Why: The port deletion says which other rule still lets them in.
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
    // `Line::empty()` is the blank separator before the question.
    lines.push(Line::empty());
    // What: `Some(confirmation_question())` wraps the question as the present variant of `Option`;
    //       `None` would mean no question at the end.
    // Why: Forgetting an own answer asks `y` before changing anything.
    return Screen::new(lines, Some(confirmation_question()));
}

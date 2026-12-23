//! What:
//!     `wfwc allow <what>` and `wfwc block <what>`:
//!     finding the program or folder the word means,
//!     and routing the lookup result to its screen or confirmation.
//! Why:
//!     Programs and folders go through the same commands and the same list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runAllowOrBlock(env: Environment, action: Action, what: string, yes: boolean): number
//! ```

/// What:
///     `crate::cmd_program_confirm` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::cmd_program_confirm::{
    confirm_folder_change,
    confirm_program_change,
};
/// What:
///     `crate::environment` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::output` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use crate::output::{
    ask_question,
    show_screen,
};
/// What:
///     `wfwc_rule_core::screen` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_rule_core::screen::{
    AnswerMeaning,
    Screen,
    change_failed_screen,
    empty_word_screen,
    missing_path_screen,
    no_match_screen,
    not_program_screen,
    nothing_changed_screen,
    number_not_in_list_screen,
    program_choices_screen,
    program_suggestions_screen,
    service_not_answering_screen,
};
/// What:
///     `wfwc_rule_core` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use wfwc_rule_core::{
    Action,
    RefusedProgram,
    ResolvedWord,
};

/// What:
///     `handle_program_or_folder` routes one resolved word to its confirmation.
/// Why:
///     One match asks,
///     several offer a choice,
///     and missing or non-program words report their screen and change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleResolved(env: Environment, action: Action, word: string, resolved: ResolvedWord, yes: boolean): number
/// ```
fn handle_resolved(
    env: &mut dyn Environment,
    action: Action,
    word: &str,
    resolved: ResolvedWord,
    yes: bool,
) -> i32 {
    // `match` maps every lookup result to its screen or confirmation.
    match resolved {
        ResolvedWord::Program {
            program,
        } => return confirm_program_change(env, action, program, yes),
        ResolvedWord::Folder {
            path,
        } => return confirm_folder_change(env, action, path, yes),
        ResolvedWord::Choices {
            choices,
        } => {
            let screen: Screen = program_choices_screen(word, choices.as_slice());
            let meaning: AnswerMeaning = ask_question(env, &screen);
            let AnswerMeaning::Choose {
                index,
            } = meaning
            else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            let Some(program) = choices.get(index - 1) else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            return confirm_program_change(env, action, program.clone(), yes);
        }
        ResolvedWord::Suggestions {
            suggestions,
        } => {
            let screen: Screen = program_suggestions_screen(word, suggestions.as_slice());
            let meaning: AnswerMeaning = ask_question(env, &screen);
            let AnswerMeaning::Choose {
                index,
            } = meaning
            else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            let Some(program) = suggestions.get(index - 1) else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            return confirm_program_change(env, action, program.clone(), yes);
        }
        ResolvedWord::NoMatch => {
            if let Some(program) = env.find_program_on_path(word) {
                return confirm_program_change(env, action, program, yes);
            }
            let screen: Screen = no_match_screen(word);
            show_screen(env, &screen);
            return 1;
        }
        ResolvedWord::NumberNotInList {
            list_length,
        } => {
            let screen: Screen = number_not_in_list_screen(word, list_length);
            show_screen(env, &screen);
            return 1;
        }
        ResolvedWord::EmptyWord => {
            let screen: Screen = empty_word_screen();
            show_screen(env, &screen);
            return 1;
        }
        ResolvedWord::NotProgram {
            path,
        } => {
            let screen: Screen = not_program_screen(&path);
            show_screen(env, &screen);
            return 1;
        }
        ResolvedWord::MissingPath {
            path,
        } => {
            let screen: Screen = missing_path_screen(&path);
            show_screen(env, &screen);
            return 1;
        }
    }
}

/// What:
///     `run_allow_or_block` resolves the typed word through the service and handles its result.
/// Why:
///     Looking needs no permission window,
///     and the last shown list is passed to the service so a number picks the line the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAllowOrBlock(env: Environment, action: Action, what: string, yes: boolean): number {
///   const last = env.loadLastShown();
///   const resolved = env.serviceResolve(what, last);
///   ...
/// }
/// ```
pub fn run_allow_or_block(
    env: &mut dyn Environment,
    action: Action,
    what: &str,
    yes: bool,
) -> i32 {
    let last_shown: Vec<RefusedProgram> = env.load_last_shown();
    let answer: ReadAnswer<ResolvedWord> = env.service_resolve(what, last_shown);
    let resolved: ResolvedWord = match answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    return handle_resolved(env, action, what, resolved, yes);
}

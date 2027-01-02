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
///     `crate::cmd_program_confirm::{ confirm_folder_change, confirm_program_change }` show one
///     program or folder confirmation and apply the answer.
/// Why:
///     A resolved word here becomes either a program or a folder answer,
///     and both confirmations live in that sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmFolderChange, confirmProgramChange } from './cmd_program_confirm.ts';
/// ```
use crate::cmd_program_confirm::{
    confirm_folder_change,
    confirm_program_change,
};
/// What:
///     `crate::environment::{ Environment, ReadAnswer }` are the machine boundary and the service's
///     three-way reply to a lookup.
/// Why:
///     The command resolves the typed word through the environment and tells a refusal or
///     silence apart from a lookup result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::output::{ ask_question, show_screen }` print screens and read the chosen number.
/// Why:
///     Several matching programs or suggestions ask for one number and leaving prints a screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    show_screen,
};
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, Screen, change_failed_screen, empty_word_screen,
///     missing_path_screen, no_match_screen, not_program_screen, nothing_changed_screen,
///     number_not_in_list_screen, program_choices_screen, program_suggestions_screen,
///     service_not_answering_screen }` are the screen type and every lookup and choice screen.
/// Why:
///     Each lookup outcome has its own screen from the shared screen module,
///     so this file only routes to the right one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, Screen, changeFailedScreen, emptyWordScreen, missingPathScreen, noMatchScreen, notProgramScreen, nothingChangedScreen, numberNotInListScreen, programChoicesScreen, programSuggestionsScreen, serviceNotAnsweringScreen } from 'wfwc_rule_core';
/// ```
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
    service_still_working_screen,
};
/// What:
///     `wfwc_rule_core::{ Action, RefusedProgram, ResolvedWord }` are the allow or block action,
///     one refused line from the last shown list and the result of resolving a typed word.
/// Why:
///     The command sends the last shown list with the lookup and matches the returned
///     `ResolvedWord` variants to their screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, RefusedProgram, ResolvedWord } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    RefusedProgram,
    ResolvedWord,
};

/// What:
///     `handle_resolved` routes one resolved word to its confirmation.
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
    // What:     `ResolvedWord` is an enum with one variant per lookup outcome;
    //           this `match` reads the variant and its fields directly.
    // Why:      The compiler requires every outcome to be handled,
    //           and each outcome has its own screen or confirmation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (resolved.kind) {
    //   case 'program': return confirmProgramChange(env, action, resolved.program, yes);
    //   case 'folder': return confirmFolderChange(env, action, resolved.path, yes);
    //   ...
    // }
    // ```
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
            // `.as_slice()` borrows the owned choice list for the screen builder.
            let screen: Screen = program_choices_screen(word, choices.as_slice());
            let meaning: AnswerMeaning = ask_question(env, &screen);
            // `let ... else` takes the chosen index or prints the nothing-changed screen
            // and leaves with code 1 when the person typed anything else.
            let AnswerMeaning::Choose {
                index,
            } = meaning
            else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            // `.get(index - 1)` returns the chosen choice or `None` when the number is out of range;
            // both the choice and the missing case are handled without panicking.
            let Some(program) = choices.get(index - 1) else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            // `.clone()` copies the borrowed choice because the confirmation takes it by value.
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
            // `if let Some(program) = ...` runs the body only when the PATH lookup found a program.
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
    // What:     `Vec<RefusedProgram>` is the owned growable list (sibling of `&[RefusedProgram]`);
    //           it is moved into `service_resolve`, which takes ownership of the last shown list.
    // Why:      A typed number must pick the line this person saw in that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastShown: RefusedProgram[] = env.loadLastShown();
    // const answer: ReadAnswer<ResolvedWord> = env.serviceResolve(what, lastShown);
    // ```
    let last_shown: Vec<RefusedProgram> = env.load_last_shown();
    let answer: ReadAnswer<ResolvedWord> = env.service_resolve(what, last_shown);
    let resolved: ResolvedWord = match answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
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

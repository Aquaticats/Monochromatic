//! What:
//!     `wfwc uninstall`:
//!     show how many decisions exist,
//!     ask once where they go,
//!     remove wfwc through one permission window,
//!     and show what stayed and went.
//! Why:
//!     The command and the entry in Installed apps both end here,
//!     and nothing is removed without the person saying what happens to the decisions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runUninstall(env: Environment, decisions: DecisionsChoice | undefined, yes: boolean): number
//! ```

/// What:
///     `crate::environment::Environment` is the machine and service boundary the command works through.
/// Why:
///     Working through the trait lets Linux tests cover every removal branch with a fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::output::{ ask_question, confirm_screen, show_screen }` print screens,
///     read answers and ask `y` with the one confirmation rule.
/// Why:
///     Every removal question and screen goes through the same rules as other commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::uninstall_types::{ DecisionsChoice, UninstallInventory, UninstallOutcome }`
///     are where decisions go,
///     what removal found and what removal reported.
/// Why:
///     The inventory drives the screens,
///     the choice drives the raised removal and the outcome drives the last screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionsChoice, UninstallInventory, UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::{
    DecisionsChoice,
    UninstallInventory,
    UninstallOutcome,
};
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, Screen, UninstallDecisions, change_failed_screen,
///     nothing_changed_screen, permission_denied_screen, uninstall_choice_confirmation_screen,
///     uninstall_done_screen, uninstall_ending_only_question_screen, uninstall_lines_only,
///     uninstall_nonterminal_screen, uninstall_nothing_screen, uninstall_question_screen,
///     uninstall_zero_question_screen }` are the answer meaning,
///     the Screen type and every question,
///     confirmation and outcome screen of removal.
/// Why:
///     No command writes words of its own,
///     so every removal screen comes from the shared screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, Screen, UninstallDecisions, changeFailedScreen, nothingChangedScreen, permissionDeniedScreen, uninstallChoiceConfirmationScreen, uninstallDoneScreen, uninstallEndingOnlyQuestionScreen, uninstallLinesOnly, uninstallNonterminalScreen, uninstallNothingScreen, uninstallQuestionScreen, uninstallZeroQuestionScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    Screen,
    UninstallDecisions,
    change_failed_screen,
    nothing_changed_screen,
    permission_denied_screen,
    uninstall_choice_confirmation_screen,
    uninstall_done_screen,
    uninstall_ending_only_question_screen,
    uninstall_lines_only,
    uninstall_nonterminal_screen,
    uninstall_nothing_screen,
    uninstall_question_screen,
    uninstall_zero_question_screen,
};

/// What:
///     `counts_from_inventory` copies the inventory's counts into the screen's plain counts value.
/// Why:
///     Every removal screen takes the same counts from the one inventory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countsFromInventory(inventory: UninstallInventory): UninstallDecisions
/// ```
fn counts_from_inventory(inventory: &UninstallInventory) -> UninstallDecisions {
    return UninstallDecisions {
        total: inventory.decisions,
        ending: inventory.ending,
        outbound_blocked: inventory.outbound_blocked,
        kinds: inventory.kinds,
        ending_kinds: inventory.ending_kinds,
    };
}

/// What:
///     `ask_decisions` turns the inventory into the person's choice of where decisions go.
/// Why:
///     One short question asks once,
///     and Enter leaves wfwc installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askDecisions(env: Environment, inventory: UninstallInventory): DecisionsChoice | undefined
/// ```
fn ask_decisions(
    env: &mut dyn Environment,
    inventory: &UninstallInventory,
) -> Option<DecisionsChoice> {
    let counts: UninstallDecisions = counts_from_inventory(inventory);
    if inventory.ending == inventory.decisions {
        // Nothing decided and nothing that can be kept both leave one question: remove wfwc or not.
        let screen: Screen = if inventory.decisions == 0 {
            uninstall_zero_question_screen()
        } else {
            uninstall_ending_only_question_screen(&counts)
        };
        let meaning: AnswerMeaning = ask_question(env, &screen);
        if meaning != AnswerMeaning::Confirm {
            let left: Screen = nothing_changed_screen();
            show_screen(env, &left);
            return None;
        }
        // `Some(...)` wraps the keep choice, which keeps nothing when every decision ends by itself.
        return Some(DecisionsChoice::Keep);
    }
    let screen: Screen = uninstall_question_screen(&counts);
    let meaning: AnswerMeaning = ask_question(env, &screen);
    // `match` maps the three answers of the one question to the two choices or leaving.
    return match meaning {
        AnswerMeaning::Confirm => Some(DecisionsChoice::Keep),
        AnswerMeaning::Delete => Some(DecisionsChoice::Delete),
        _ => {
            let left: Screen = nothing_changed_screen();
            show_screen(env, &left);
            None
        }
    };
}

/// What:
///     `confirm_chosen_decisions` confirms removal when a terminal option already chose.
/// Why:
///     Enter never changes anything in a terminal,
///     even when an option names the choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmChosenDecisions(env: Environment, inventory: UninstallInventory, choice: DecisionsChoice, yes: boolean): boolean
/// ```
fn confirm_chosen_decisions(
    env: &mut dyn Environment,
    inventory: &UninstallInventory,
    choice: DecisionsChoice,
    yes: bool,
) -> bool {
    let counts: UninstallDecisions = counts_from_inventory(inventory);
    let keep: bool = choice == DecisionsChoice::Keep;
    let screen: Screen = uninstall_choice_confirmation_screen(&counts, keep);
    return confirm_screen(env, &screen, yes);
}

/// What:
///     `show_outcome` prints the removal outcome and returns the exit code.
/// Why:
///     Done,
///     refused permission and failure each have one outcome screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showOutcome(env: Environment, outcome: UninstallOutcome): number
/// ```
fn show_outcome(
    env: &mut dyn Environment,
    outcome: UninstallOutcome,
) -> i32 {
    // `match` maps each outcome to its screen and exit code.
    match outcome {
        UninstallOutcome::Done(summary) => {
            let screen: Screen = uninstall_done_screen(&summary);
            show_screen(env, &screen);
            return 0;
        }
        UninstallOutcome::PermissionDenied => {
            let screen: Screen = permission_denied_screen();
            show_screen(env, &screen);
            return 1;
        }
        UninstallOutcome::Failed(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    }
}

/// What:
///     `run_uninstall` performs the whole removal command for a terminal or a script.
/// Why:
///     This is the one entry point of `wfwc uninstall`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runUninstall(env: Environment, decisions: DecisionsChoice | undefined, yes: boolean): number
/// ```
pub fn run_uninstall(
    env: &mut dyn Environment,
    decisions: Option<DecisionsChoice>,
    yes: bool,
) -> i32 {
    // What:     `Result<UninstallInventory, String>` is either what removal found
    //           or why it could not be read; `match` reads the inventory or prints the failure screen.
    // Why:      A failed inventory read stops removal before anything can be asked or deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inventory: UninstallInventory;
    // try { inventory = env.uninstallInventory(); } catch (message) { showScreen(env, changeFailedScreen(message)); return 1; }
    // ```
    let inventory: UninstallInventory = match env.uninstall_inventory() {
        Ok(value) => value,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    if !inventory.has_anything {
        let screen: Screen = uninstall_nothing_screen();
        show_screen(env, &screen);
        return 0;
    }
    // What:     `let Some(value) = decisions else { ... }` takes the typed decision choice
    //           or prints the nonterminal note and returns 1 when it is missing.
    // Why:      Without a terminal a person cannot answer the removal question,
    //           so `--decisions` and `--yes` must both be given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decisions === undefined) { showScreen(env, uninstallNonterminalScreen()); return 1; }
    // const value = decisions;
    // ```
    let chosen: DecisionsChoice = if !env.is_terminal() {
        let Some(value) = decisions else {
            let screen: Screen = uninstall_nonterminal_screen();
            show_screen(env, &screen);
            return 1;
        };
        if !yes {
            let screen: Screen = uninstall_nonterminal_screen();
            show_screen(env, &screen);
            return 1;
        }
        let counts: UninstallDecisions = counts_from_inventory(&inventory);
        let keep: bool = value == DecisionsChoice::Keep;
        let screen: Screen = uninstall_choice_confirmation_screen(&counts, keep);
        let lines: Screen = uninstall_lines_only(&screen);
        show_screen(env, &lines);
        value
    } else if let Some(value) = decisions {
        if !confirm_chosen_decisions(env, &inventory, value, yes) {
            return 1;
        }
        value
    } else {
        let Some(value) = ask_decisions(env, &inventory) else {
            return 1;
        };
        value
    };
    let keep: bool = chosen == DecisionsChoice::Keep;
    if !env.is_elevated() {
        let permission: Screen = wfwc_rule_core::screen::permission_window_screen();
        show_screen(env, &permission);
    }
    let outcome: UninstallOutcome = env.perform_uninstall(keep);
    let code: i32 = show_outcome(env, outcome);
    if code == 0 {
        env.remove_person_state();
    }
    return code;
}

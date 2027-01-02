//! What:
//!     The shared path after a person confirmed a change:
//!     Windows' permission window line,
//!     the raised change,
//!     saving the last change and showing its outcome.
//! Why:
//!     Every change opens the permission window once for that change and shows one outcome screen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runConfirmedChange(env: Environment, change: ConfirmedChange, undo: UndoneChange): i32
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment }` are the change path values.
/// Why:
///     This file performs the confirmed change through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange, Environment } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    Environment,
};
/// What:
///     `crate::output::show_screen` writes one screen through the environment.
/// Why:
///     Every outcome screen goes through the one output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showScreen } from './output.ts';
/// ```
use crate::output::show_screen;
/// What:
///     `crate::rule_left_after_an_allow::{ RuleLeft, rule_left_after_an_allow }` find a rule
///     that still blocks a program after it was allowed.
/// Why:
///     Success is not claimed for a program that stays blocked,
///     and a rule for one port that stays is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleLeft, ruleLeftAfterAnAllow } from './rule_left_after_an_allow.ts';
/// ```
use crate::rule_left_after_an_allow::{
    RuleLeft,
    rule_left_after_an_allow,
};
/// What:
///     `wfwc_rule_core::screen::{ Screen, done_after_folder_change_screen, done_after_open_port_screen,
///     done_after_program_change_screen, done_after_rule_delete_screen, done_after_undo_screen,
///     change_failed_screen, not_as_seen_screen, permission_denied_screen, permission_window_screen,
///     service_not_answering_screen, allowed_but_refused_screen,
///     with_a_rule_that_blocks_some }` are the outcome screens.
/// Why:
///     The outcome of a confirmed change is written with the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    allowed_but_refused_screen,
    change_failed_screen,
    change_outcome_unknown_screen,
    change_still_working_screen,
    done_after_folder_change_screen,
    done_after_open_port_screen,
    done_after_program_change_screen,
    done_after_rule_delete_screen,
    done_after_undo_screen,
    not_as_seen_screen,
    permission_denied_screen,
    permission_window_screen,
    service_not_answering_screen,
    with_a_rule_that_blocks_some,
};
/// What:
///     `wfwc_rule_core::{ Action, Rule }` are allowing or blocking and one stored decision.
/// Why:
///     The done screen depends on the action,
///     and the decision tells what was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Rule,
};

/// What:
///     `ChangeKind` tells the outcome screen which change finished.
///     Its sibling is the `ConfirmedChange` itself,
///     which carries the full request fields for applying.
/// Why:
///     The done line differs for a program,
///     a folder,
///     a port,
///     a rule deletion and an undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeKind =
///   | { kind: 'program'; action: Action; program: ProgramMatch }
///   | { kind: 'folder' } | { kind: 'open_port' } | { kind: 'rule_delete' }
///   | { kind: 'rule_change' } | { kind: 'own_answer_delete' } | { kind: 'undo' };
/// ```
#[derive(Clone, Debug)]
pub enum ChangeKind {
    /// One program was allowed or blocked.
    Program {
        /// The action that finished.
        action: Action,
        /// The program the change applied to.
        program: wfwc_rule_core::ProgramMatch,
    },
    /// A folder change finished.
    Folder,
    /// Visitors on a port were let in.
    OpenPort,
    /// One rule of Windows or another program was deleted.
    RuleDelete,
    /// One rule of Windows or another program was changed.
    RuleChange,
    /// One of the person's own answers was forgotten.
    OwnAnswerDelete,
    /// The last change was taken back.
    Undo,
}

/// What:
///     `show_change_answer` renders the screen for one change answer and returns its exit code.
/// Why:
///     Every command that changes something ends through this one outcome table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showChangeAnswer(env: Environment, answer: ChangeAnswer, kind: ChangeKind, rule: Rule | undefined): i32
/// ```
pub fn show_change_answer(
    env: &mut dyn Environment,
    answer: &ChangeAnswer,
    kind: &ChangeKind,
    rule: Option<&Rule>,
) -> i32 {
    // `match` maps every service answer to its one screen and exit code.
    match answer {
        ChangeAnswer::Changed {
            conflicts,
            ..
        } => {
            if let ChangeKind::OpenPort = kind
                && let Some(conflict) = conflicts.first()
            {
                let screen: Screen =
                    wfwc_rule_core::screen::open_port_conflict_screen(&conflict.program);
                show_screen(env, &screen);
                return 1;
            }
            // Forgetting an allow or taking a change back allows nothing,
            // so whether an allow helped is not the question then.
            let may_have_allowed: bool =
                !matches!(kind, ChangeKind::OwnAnswerDelete | ChangeKind::Undo);
            let left: Option<RuleLeft> = if may_have_allowed {
                rule_left_after_an_allow(env, rule)
            } else {
                None
            };
            if let Some(blocking) = &left
                && blocking.blocks_everything
            {
                let screen: Screen =
                    allowed_but_refused_screen(&blocking.program, blocking.rule_name.as_str());
                show_screen(env, &screen);
                return 1;
            }
            if may_have_allowed
                && let Some(screen) =
                    crate::own_block_after_an_allow::own_block_after_an_allow(rule, conflicts)
            {
                show_screen(env, &screen);
                return 1;
            }
            let mut screen: Screen = match kind {
                ChangeKind::Program {
                    action,
                    program,
                } => done_after_program_change_screen(*action, program),
                ChangeKind::Folder | ChangeKind::OwnAnswerDelete | ChangeKind::RuleChange => {
                    done_after_folder_change_screen()
                }
                ChangeKind::OpenPort => done_after_open_port_screen(
                    env.firewall_report().unwrap_or_default().this_network,
                ),
                ChangeKind::RuleDelete => done_after_rule_delete_screen(),
                ChangeKind::Undo => done_after_undo_screen(),
            };
            // The allow worked,
            // and a rule for one port or address that stays is named under "Done."
            if let Some(blocking) = &left {
                screen = with_a_rule_that_blocks_some(
                    screen,
                    &blocking.program,
                    blocking.rule_name.as_str(),
                );
            }
            show_screen(env, &screen);
            return 0;
        }
        ChangeAnswer::NotAsSeen {
            ..
        } => {
            let screen: Screen = not_as_seen_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::Refused {
            reason,
        } => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::StillWorking => {
            let screen: Screen = change_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::OutcomeUnknown {
            message,
        } => {
            let screen: Screen = change_outcome_unknown_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::PermissionDenied => {
            let screen: Screen = permission_denied_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::Undone | ChangeAnswer::NothingToUndo | ChangeAnswer::UndoTooLate => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    }
}

/// What:
///     `perform_confirmed_change` shows the permission line when needed,
///     performs the change and shows its outcome.
/// Why:
///     No command repeats the permission window rule or the outcome handling,
///     and the service alone keeps what undo takes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performConfirmedChange(env: Environment, change: ConfirmedChange, kind: ChangeKind,
///   rule: Rule | undefined): i32
/// ```
pub fn perform_confirmed_change(
    env: &mut dyn Environment,
    change: &ConfirmedChange,
    kind: ChangeKind,
    rule: Option<&Rule>,
) -> i32 {
    if !env.is_elevated() && !env.raised_change_ready() {
        let permission: Screen = permission_window_screen();
        show_screen(env, &permission);
    }
    let answer: ChangeAnswer = env.perform_change(change);
    return show_change_answer(env, &answer, &kind, rule);
}

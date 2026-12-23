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
///     `crate::other_rules::blocking_rule_for` finds a block rule still refusing an allowed program.
/// Why:
///     Success is not claimed when a named block rule still wins over the allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockingRuleFor } from './other_rules.ts';
/// ```
use crate::other_rules::blocking_rule_for;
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
///     `crate::saved::SavedLastChange` is the last change saved for undo.
/// Why:
///     A successful change becomes the one change `wfwc undo` can take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SavedLastChange } from './saved.ts';
/// ```
use crate::saved::SavedLastChange;
/// What:
///     This import brings the names below into this file.
/// Why:
///     The file uses those names directly.
use wfwc_rule_core::screen::UndoneChange;
/// What:
///     `wfwc_rule_core::screen::{ Screen, done_after_folder_change_screen, done_after_open_port_screen,
///     done_after_program_change_screen, done_after_rule_delete_screen, done_after_undo_screen,
///     change_failed_screen, not_as_seen_screen, permission_denied_screen, permission_window_screen,
///     service_not_answering_screen, allowed_but_refused_screen }` are the outcome screens.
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
    done_after_folder_change_screen,
    done_after_open_port_screen,
    done_after_program_change_screen,
    done_after_rule_delete_screen,
    done_after_undo_screen,
    not_as_seen_screen,
    permission_denied_screen,
    permission_window_screen,
    service_not_answering_screen,
};
/// What:
///     `wfwc_rule_core::{ Action, Rule, Target, UndoneChange }` are the stored answer and undo pieces.
/// Why:
///     The done screen depends on the action and target and the saved change carries the undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule, Target, UndoneChange } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::OtherRule` is a rule of Windows or another program.
/// Why:
///     An allowed program is checked against other rules that may still block it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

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
///     `save_change` stores one successful change for undo.
/// Why:
///     Only a successful change replaces the saved undo,
///     and the screen reading it comes from the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saveChange(env: Environment, change: ConfirmedChange, undo: UndoneChange): void
/// ```
pub fn save_change(
    env: &mut dyn Environment,
    change: &ConfirmedChange,
    undo: &UndoneChange,
) {
    let now: i64 = env.now_unix_seconds();
    let record: SavedLastChange = SavedLastChange {
        made_at_unix_seconds: now,
        undo: undo.clone(),
        resume: change.clone(),
        undo_confirmed: false,
    };
    env.save_last_change(&record);
}

/// What:
///     `allowed_program_still_blocked` finds a blocking rule after an allow on one program.
/// Why:
///     The person is told which named rule still refuses the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedProgramStillBlocked(env: Environment, rule: Rule): OtherRule | undefined
/// ```
fn allowed_program_still_blocked(
    env: &mut dyn Environment,
    rule: &Rule,
) -> Option<OtherRule> {
    if rule.action != Action::Allow {
        return None;
    }
    let program = match &rule.target {
        Target::Program {
            path,
            signer,
            ..
        } => wfwc_rule_core::ProgramMatch {
            path: path.clone(),
            product_name: None,
            signer: signer.clone(),
            source: wfwc_rule_core::ProgramSource::GivenPath,
            refused_count: 0,
            runs_many_services: false,
        },
        _ => return None,
    };
    let rules_result: Result<Vec<OtherRule>, String> = env.all_other_rules();
    let rules: Vec<OtherRule> = match rules_result {
        Ok(list) => list,
        Err(_) => return None,
    };
    return blocking_rule_for(rules.as_slice(), &program);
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
            if let Some(changed_rule) = rule
                && let Some(blocking) = allowed_program_still_blocked(env, changed_rule)
            {
                let program = match &changed_rule.target {
                    Target::Program {
                        path,
                        signer,
                        ..
                    } => wfwc_rule_core::ProgramMatch {
                        path: path.clone(),
                        product_name: None,
                        signer: signer.clone(),
                        source: wfwc_rule_core::ProgramSource::GivenPath,
                        refused_count: 0,
                        runs_many_services: false,
                    },
                    _ => return 0,
                };
                let screen: Screen = allowed_but_refused_screen(&program, blocking.name.as_str());
                show_screen(env, &screen);
                return 1;
            }
            let screen: Screen = match kind {
                ChangeKind::Program {
                    action,
                    program,
                } => done_after_program_change_screen(*action, program),
                ChangeKind::Folder | ChangeKind::OwnAnswerDelete | ChangeKind::RuleChange => {
                    done_after_folder_change_screen()
                }
                ChangeKind::OpenPort => done_after_open_port_screen(),
                ChangeKind::RuleDelete => done_after_rule_delete_screen(),
                ChangeKind::Undo => done_after_undo_screen(),
            };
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
///     performs the change,
///     saves it on success and shows its outcome.
/// Why:
///     No command repeats the permission window rule or the outcome handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performConfirmedChange(env: Environment, change: ConfirmedChange, kind: ChangeKind,
///   undo: UndoneChange, rule: Rule | undefined): i32
/// ```
pub fn perform_confirmed_change(
    env: &mut dyn Environment,
    change: &ConfirmedChange,
    kind: ChangeKind,
    undo: &UndoneChange,
    rule: Option<&Rule>,
) -> i32 {
    if !env.is_elevated() && !env.raised_change_ready() {
        let permission: Screen = permission_window_screen();
        show_screen(env, &permission);
    }
    let answer: ChangeAnswer = env.perform_change(change);
    if matches!(answer, ChangeAnswer::Changed { .. }) {
        save_change(env, change, undo);
    }
    return show_change_answer(env, &answer, &kind, rule);
}

/// What:
///     `undo_for_rule` describes one stored rule change for the undo screen.
/// Why:
///     Saving the last change needs the exact undo description beside the confirmed request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoForRule(rule: Rule): UndoneChange
/// ```
pub fn undo_for_answer(
    rule: &Rule,
    blocking_rule_name: Option<String>,
) -> UndoneChange {
    // `match` picks the answer kind and builds the screen description.
    match &rule.target {
        Target::Program {
            path,
            ..
        } => {
            if rule.action == Action::Allow {
                return UndoneChange::ProgramAllowed {
                    path: path.clone(),
                };
            }
            return UndoneChange::ProgramBlocked {
                path: path.clone(),
            };
        }
        Target::Folder {
            path,
        } => {
            if rule.action == Action::Allow {
                return UndoneChange::FolderAllowed {
                    path: path.clone(),
                };
            }
            return UndoneChange::FolderBlocked {
                path: path.clone(),
            };
        }
        Target::Port {
            port,
            ..
        } => {
            return UndoneChange::PortOpened {
                port: *port,
                restored_rule_name: blocking_rule_name,
            };
        }
    }
}

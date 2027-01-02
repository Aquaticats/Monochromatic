//! What:
//!     `wfwc undo`:
//!     asking the service what the last change was and taking it back for one minute.
//! Why:
//!     Only a person's own change can be undone,
//!     from a command or the pop-up,
//!     and the confirmation says what will return before asking `y`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runUndo(env: Environment, yes: boolean): number
//! ```

/// What:
///     `crate::deletion_facts::other_incoming_allow_on_port` and
///     `crate::other_rule_decisions::{ other_folder_decisions, other_program_decision }`
///     find rules of Windows or another program still deciding.
/// Why:
///     Undoing an opened port says when another rule still lets visitors in on that port,
///     and undoing a program or folder allow or block names a rule that decides afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherFolderDecisions, otherIncomingAllowOnPort, otherProgramDecision } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::other_incoming_allow_on_port;
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment, ReadAnswer }` are the undo change types.
/// Why:
///     Undo is sent as one structured change through the environment after the service says what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange, Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::other_rule_decisions::{ other_folder_decisions, other_program_decision }` find deciding rules.
/// Why:
///     Undoing a program or folder allow or block names a rule of Windows or another program that still decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherFolderDecisions, otherProgramDecision } from './other_rule_decisions.ts';
/// ```
use crate::other_rule_decisions::{
    other_folder_decisions,
    other_program_decision,
};
/// What:
///     `crate::output::{ confirm_screen, show_screen }` print and ask through the environment.
/// Why:
///     Undo confirms with `y` and shows its one outcome screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    confirm_screen,
    show_screen,
};
/// What:
///     `wfwc_rule_core::screen::{ Screen, UndoAfter, UndoConfirmation, UndoneChange, change_failed_screen,
///     done_after_undo_screen, not_as_seen_screen, nothing_to_undo_screen, permission_denied_screen,
///     permission_window_screen, service_not_answering_screen, service_not_running_screen,
///     undo_confirmation_screen, undo_too_late_screen }` are the Screen type,
///     the last-change values and every undo outcome and question screen.
/// Why:
///     Every word of undo comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, UndoAfter, UndoConfirmation, UndoneChange, changeFailedScreen, doneAfterUndoScreen, notAsSeenScreen, nothingToUndoScreen, permissionDeniedScreen, permissionWindowScreen, serviceNotAnsweringScreen, serviceNotRunningScreen, undoConfirmationScreen, undoTooLateScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OtherRuleProgramDecision,
    Screen,
    UndoAfter,
    UndoConfirmation,
    UndoneChange,
    change_failed_screen,
    change_outcome_unknown_screen,
    change_still_working_screen,
    done_after_undo_screen,
    not_as_seen_screen,
    nothing_to_undo_screen,
    permission_denied_screen,
    permission_window_screen,
    service_not_answering_screen,
    service_not_running_screen,
    service_still_working_screen,
    undo_confirmation_screen,
    undo_too_late_screen,
};
/// What:
///     `wfwc_service_messages::{ LastChangeView, ServiceStateView }` are the state reply values.
/// Why:
///     The service says what the last change was,
///     when it was made and whether it can still be undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LastChangeView, ServiceStateView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    LastChangeView,
    OtherRule,
    ServiceStateView,
};

/// What:
///     `show_undo_answer` renders one undo change answer and returns its exit code.
/// Why:
///     Undo outcomes have their own screens and never claim an undo in a success line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showUndoAnswer(env: Environment, answer: ChangeAnswer): number
/// ```
fn show_undo_answer(
    env: &mut dyn Environment,
    answer: ChangeAnswer,
) -> i32 {
    // `match` maps every change answer to the undo screen and exit code.
    match answer {
        ChangeAnswer::Undone
        | ChangeAnswer::Changed {
            ..
        } => {
            let screen: Screen = done_after_undo_screen();
            show_screen(env, &screen);
            return 0;
        }
        ChangeAnswer::NothingToUndo => {
            let screen: Screen = nothing_to_undo_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::UndoTooLate => {
            let screen: Screen = undo_too_late_screen();
            show_screen(env, &screen);
            return 1;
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
    }
}

/// What:
///     `read_last_change` reads the service state and its last change,
///     or shows the failure screen.
/// Why:
///     The service is the one truth about what undo takes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLastChange(env: Environment): { state: ServiceStateView } | { exit: number }
/// ```
fn read_last_change(env: &mut dyn Environment) -> Result<ServiceStateView, i32> {
    let answer: ReadAnswer<ServiceStateView> = env.service_state();
    // `match` maps the service state answer to a value or one shown failure.
    match answer {
        ReadAnswer::Value(value) => {
            // `Ok(...)` wraps the service state carrying the last change.
            return Ok(value);
        }
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            // `Err(...)` carries the failure exit code out of this helper.
            return Err(1);
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return Err(1);
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            // `Err(...)` carries the failure exit code out of this helper.
            return Err(1);
        }
    }
}

/// What:
///     `other_rule_blocking_restored_allow` names a blocking rule over a restored outgoing allow answer.
/// Why:
///     Undoing a deleted or changed own allow must not say the program can use the internet when Windows still blocks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleBlockingRestoredAllow(rule: RuleChoice,
///   rules: OtherRule[]): OtherRuleProgramDecision[]
/// ```
fn other_rule_blocking_restored_allow(
    rule: &wfwc_rule_core::screen::RuleChoice,
    rules: &[OtherRule],
) -> Vec<OtherRuleProgramDecision> {
    // Only an outgoing allow with a program path can be overridden by a blocking rule.
    if rule.direction != wfwc_rule_core::Direction::Outgoing
        || rule.action != wfwc_rule_core::Action::Allow
    {
        return Vec::new();
    }
    // A rule without a program path has no single program to compare with other rules.
    let Some(path) = &rule.program_path else {
        return Vec::new();
    };
    // `match` keeps only a blocking rule because Windows lets a block win over an allow.
    match other_program_decision(rules, path) {
        Some(decision) if decision.action == wfwc_rule_core::Action::Block => {
            // `Vec::from` wraps the blocking rule as one program decision.
            return Vec::from([OtherRuleProgramDecision {
                path: path.clone(),
                rule_name: decision.rule_name,
                action: decision.action,
            }]);
        }
        // No blocking rule leaves the restored allow outcome unchanged.
        _ => return Vec::new(),
    }
}

/// What:
///     `other_rule_decisions_after_undo` lists the rules of Windows or another program deciding after an undone allow or block.
/// Why:
///     Undo names the rule that still keeps a program off the internet or lets it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleDecisionsAfterUndo(change: UndoneChange, after: UndoAfter,
///   rules: OtherRule[]): OtherRuleProgramDecision[]
/// ```
fn other_rule_decisions_after_undo(
    change: &UndoneChange,
    after: &UndoAfter,
    rules: &[OtherRule],
) -> Vec<OtherRuleProgramDecision> {
    // `match` picks the changed program or folder and gets the rules deciding about it.
    let deciding: Vec<OtherRuleProgramDecision> = match change {
        UndoneChange::ProgramAllowed {
            path,
            ..
        }
        | UndoneChange::ProgramBlocked {
            path,
        } => match other_program_decision(rules, path) {
            // `Some(...)` wraps the deciding program rule as one folder-shaped decision.
            Some(decision) => Vec::from([OtherRuleProgramDecision {
                path: path.clone(),
                rule_name: decision.rule_name,
                action: decision.action,
            }]),
            // No deciding rule means an empty list.
            None => Vec::new(),
        },
        UndoneChange::FolderAllowed {
            path,
        }
        | UndoneChange::FolderBlocked {
            path,
        } => other_folder_decisions(&[], rules, path),
        // An own deleted or changed answer restores an allow only when Windows does not block it.
        UndoneChange::RuleDeleted {
            name: None,
            rule,
        }
        | UndoneChange::RuleChanged {
            name: None,
            rule,
        } => other_rule_blocking_restored_allow(rule, rules),
        _ => Vec::new(),
    };
    // An earlier block still decides over another allow or block;
    // an earlier allow is overridden only by a blocking rule of Windows.
    if let UndoAfter::EarlierDecision {
        action,
        ..
    } = after
    {
        // An earlier block decides by itself, so no other rule needs naming.
        if *action == wfwc_rule_core::Action::Block {
            return Vec::new();
        }
        // `Vec::new()` starts the blocking decisions list empty.
        let mut blocks: Vec<OtherRuleProgramDecision> = Vec::new();
        // Each decided program keeps only a blocking rule over the earlier allow.
        for decision in deciding {
            // A blocking rule overrides the earlier allowing answer.
            if decision.action == wfwc_rule_core::Action::Block {
                blocks.push(decision);
            }
        }
        return blocks;
    }
    return deciding;
}

/// What:
///     `run_undo` reads the last change from the service,
///     confirms it within its minute and takes it back.
/// Why:
///     Undo asks once,
///     refuses a change older than a minute,
///     and sends the moment `wfwc undo` was typed and the change it showed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runUndo(env: Environment, yes: boolean): number
/// ```
pub fn run_undo(
    env: &mut dyn Environment,
    yes: bool,
) -> i32 {
    let asked_at_unix_seconds: i64 = env.now_unix_seconds();
    let state: ServiceStateView = match read_last_change(env) {
        Ok(value) => value,
        Err(code) => return code,
    };
    let last_change: Option<LastChangeView> = state.last_change.clone();
    let Some(record) = last_change else {
        let screen: Screen = nothing_to_undo_screen();
        show_screen(env, &screen);
        return 1;
    };
    if !record.can_undo {
        let screen: Screen = undo_too_late_screen();
        show_screen(env, &screen);
        return 1;
    }
    let now: i64 = if state.now_unix_seconds != 0 {
        state.now_unix_seconds
    } else {
        asked_at_unix_seconds
    };
    let mut after: UndoAfter = record.after;
    if let UndoneChange::PortOpened {
        port,
        restored_rule_name: None,
    } = &record.change
    {
        after = match env.all_other_rules() {
            Ok(rules) => UndoAfter::PortVisitors {
                other_rule_name: other_incoming_allow_on_port(rules.as_slice(), *port, true),
                rules_read_failed: false,
            },
            Err(_) => UndoAfter::PortVisitors {
                other_rule_name: None,
                rules_read_failed: true,
            },
        };
    }
    // What: `restored_rules_return` is true when undo itself brings blocking rules back.
    // Why: The question then names those rules and the earlier decision,
    // not some other rule currently deciding.
    let restored_rules_return: bool = matches!(
        &record.change,
        UndoneChange::ProgramAllowed {
            restored_rule_names,
            ..
        } if !restored_rule_names.is_empty()
    );
    // A changed program or folder allow or block may leave a rule of Windows deciding afterwards,
    // and so may a restored own answer that Windows still blocks.
    if !restored_rules_return
        && matches!(
            &record.change,
            UndoneChange::ProgramAllowed { .. }
                | UndoneChange::ProgramBlocked { .. }
                | UndoneChange::FolderAllowed { .. }
                | UndoneChange::FolderBlocked { .. }
                | UndoneChange::RuleDeleted {
                    name: None,
                    ..
                }
                | UndoneChange::RuleChanged {
                    name: None,
                    ..
                }
        )
        && let Ok(rules) = env.all_other_rules()
    {
        // `other_rule_decisions_after_undo` keeps rules still deciding after the earlier answer.
        let decisions: Vec<OtherRuleProgramDecision> =
            other_rule_decisions_after_undo(&record.change, &after, rules.as_slice());
        // Only a non-empty list replaces the earlier-answer wording.
        if !decisions.is_empty() {
            after = UndoAfter::OtherRuleDecides {
                decisions,
            };
        }
    }
    let confirmation: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: record.made_at_unix_seconds,
        change: record.change.clone(),
        after,
    };
    let screen: Screen = undo_confirmation_screen(&confirmation, now);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    if !env.is_elevated() && !env.raised_change_ready() {
        let permission: Screen = permission_window_screen();
        show_screen(env, &permission);
    }
    let change: ConfirmedChange = ConfirmedChange::Undo {
        asked_at_unix_seconds,
        seen_made_at_unix_seconds: record.made_at_unix_seconds,
    };
    let answer: ChangeAnswer = env.perform_change(&change);
    return show_undo_answer(env, answer);
}

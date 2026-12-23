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
///     `crate::deletion_facts::other_incoming_allow_on_port` finds another rule letting visitors in.
/// Why:
///     Undoing an opened port says when another rule still lets visitors in on that port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherIncomingAllowOnPort } from './deletion_facts.ts';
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
    Screen,
    UndoAfter,
    UndoConfirmation,
    UndoneChange,
    change_failed_screen,
    done_after_undo_screen,
    not_as_seen_screen,
    nothing_to_undo_screen,
    permission_denied_screen,
    permission_window_screen,
    service_not_answering_screen,
    service_not_running_screen,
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
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            // `Err(...)` carries the failure exit code out of this helper.
            return Err(1);
        }
    }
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

//! What:
//!     `wfwc undo`:
//!     taking back the last change for one minute after it was made.
//! Why:
//!     Only a person's own change can be undone,
//!     and the confirmation says what will return before asking `y`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runUndo(env: Environment, yes: boolean): number
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment }` are the undo change types.
/// Why:
///     Undo is sent as one structured change through the environment.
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
///     `crate::saved::SavedLastChange` is the last change saved per person.
/// Why:
///     Undo reads the change and its time and clears it after success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SavedLastChange } from './saved.ts';
/// ```
use crate::saved::SavedLastChange;
/// What:
///     `wfwc_rule_core::screen::{ Screen, UndoConfirmation, change_failed_screen, done_after_undo_screen,
///     nothing_changed_screen, nothing_to_undo_screen, not_as_seen_screen, permission_denied_screen,
///     permission_window_screen, service_not_answering_screen, undo_confirmation_screen, undo_too_late_screen }`
///     are the undo screens.
/// Why:
///     Every word of undo comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    UndoConfirmation,
    change_failed_screen,
    done_after_undo_screen,
    not_as_seen_screen,
    nothing_to_undo_screen,
    permission_denied_screen,
    permission_window_screen,
    service_not_answering_screen,
    undo_confirmation_screen,
    undo_too_late_screen,
};

/// What:
///     `UNDO_WINDOW_SECONDS` is how long after a change `wfwc undo` accepts it.
/// Why:
///     The owner asked for one minute of undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDO_WINDOW_SECONDS = 60;
/// ```
const UNDO_WINDOW_SECONDS: i64 = 60;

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
            env.clear_last_change();
            let screen: Screen = done_after_undo_screen();
            show_screen(env, &screen);
            return 0;
        }
        ChangeAnswer::NothingToUndo => {
            env.clear_last_change();
            let screen: Screen = nothing_to_undo_screen();
            show_screen(env, &screen);
            return 1;
        }
        ChangeAnswer::UndoTooLate => {
            env.clear_last_change();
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
///     `run_undo` checks the saved last change,
///     confirms it within its minute and takes it back.
/// Why:
///     Undo asks once,
///     refuses a change older than a minute,
///     and clears the saved change after success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runUndo(env: Environment, yes: boolean): number
/// ```
pub fn run_undo(
    env: &mut dyn Environment,
    yes: bool,
) -> i32 {
    let saved: Option<SavedLastChange> = env.load_last_change();
    let Some(record) = saved else {
        let screen: Screen = nothing_to_undo_screen();
        show_screen(env, &screen);
        return 1;
    };
    let now: i64 = env.now_unix_seconds();
    if record.undo_confirmed {
        if !env.is_elevated() && !env.raised_change_ready() {
            let permission: Screen = permission_window_screen();
            show_screen(env, &permission);
        }
        let answer: ChangeAnswer = env.perform_change(&ConfirmedChange::Undo);
        return show_undo_answer(env, answer);
    }
    let elapsed: i64 = now.saturating_sub(record.made_at_unix_seconds);
    if elapsed > UNDO_WINDOW_SECONDS {
        let screen: Screen = undo_too_late_screen();
        show_screen(env, &screen);
        return 1;
    }
    let confirmation: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: record.made_at_unix_seconds,
        change: record.undo.clone(),
    };
    let screen: Screen = undo_confirmation_screen(&confirmation, now);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    let mut pending: SavedLastChange = record.clone();
    pending.undo_confirmed = true;
    pending.resume = ConfirmedChange::Undo;
    env.save_last_change(&pending);
    if !env.is_elevated() && !env.raised_change_ready() {
        let permission: Screen = permission_window_screen();
        show_screen(env, &permission);
    }
    let answer: ChangeAnswer = env.perform_change(&ConfirmedChange::Undo);
    if matches!(answer, ChangeAnswer::PermissionDenied) {
        let mut reset: SavedLastChange = record;
        reset.undo_confirmed = false;
        env.save_last_change(&reset);
    }
    return show_undo_answer(env, answer);
}

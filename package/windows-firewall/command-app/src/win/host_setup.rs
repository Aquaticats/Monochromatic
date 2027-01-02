//! What:
//!     The raised half of the Windows host:
//!     starting setup,
//!     handing the next confirmed change to the waiting raised part,
//!     and closing it.
//! Why:
//!     Keeping these calls in a sibling file leaves the host under the line limit
//!     and keeps one place for the raised session's lifetime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function performRaisedChange(change: ConfirmedChange, session: RaisedSetup | undefined): { answer: ChangeAnswer; session: RaisedSetup | undefined };
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, SetupOutcome }` are the host trait's answer kinds.
/// Why:
///     These functions speak the same outcome kinds as the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange, SetupOutcome } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    SetupOutcome,
};
/// What:
///     `crate::raised_copy_answer_wait::{ change_answer_from_raised_error, raised_copy_silent_message }`
///     map one raised ending to the command's change answer and write the silent-copy sentence.
/// Why:
///     Windows and the Linux tests share one mapping of raised endings to screens,
///     and removal shows the same plain sentence when its raised copy stays silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeAnswerFromRaisedError, raisedCopySilentMessage } from '../raised_copy_answer_wait.ts';
/// ```
use crate::raised_copy_answer_wait::{
    change_answer_from_raised_error,
    raised_copy_silent_message,
};
/// What:
///     `crate::setup_plan::{ has_takeover_step, takeover_putting_back_in_steps }` name take-over and put-back setups.
/// Why:
///     Only a take-over setup turns a missing raised answer into an interrupted take-over screen,
///     and a put-back setup names its own progress words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasTakeoverStep, takeoverPuttingBackInSteps } from './setup_plan.ts';
/// ```
use crate::setup_plan::{
    has_takeover_step,
    takeover_putting_back_in_steps,
};
/// What:
///     `crate::uninstall_types::UninstallOutcome` is the command-side removal outcome.
/// Why:
///     A non-raised removal reports the same outcome kinds as every other removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::UninstallOutcome;
/// What:
///     `crate::win::elevation::{ RaisedError, RaisedSetup, SetupSessionStart, launch_for_change, launch_setup_session, launch_uninstall, send_change, stop }`
///     start and use the raised part.
/// Why:
///     A session left waiting after setup takes the next confirmed change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RaisedError, RaisedSetup, SetupSessionStart, launchForChange, launchSetupSession, launchUninstall, sendChange, stop } from './elevation.ts';
/// ```
use crate::win::elevation::{
    RaisedError,
    RaisedSetup,
    SetupSessionStart,
    launch_for_change,
    launch_setup_session,
    launch_uninstall,
    send_change,
    stop,
};
/// What:
///     `wfwc_rule_core::screen::SetupStep` is one confirmed setup step.
/// Why:
///     Setup hands these steps to the raised part as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupStep } from 'wfwc_rule_core::screen';
/// ```
use wfwc_rule_core::screen::SetupStep;

/// What:
///     `perform_raised_change` sends one confirmed change through the waiting raised part or a new one.
/// Why:
///     The first command on a new PC uses the raised part setup already started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performRaisedChange(change: ConfirmedChange, session: RaisedSetup | undefined): { answer: ChangeAnswer; session: RaisedSetup | undefined }
/// ```
pub fn perform_raised_change(
    change: &ConfirmedChange,
    session: Option<RaisedSetup>,
) -> (ChangeAnswer, Option<RaisedSetup>) {
    let Some(waiting) = session else {
        return (launch_for_change(change), None);
    };
    // `match` turns a missing raised answer into the command's no-answer screen.
    let answer: ChangeAnswer = match send_change(waiting, change) {
        Ok(crate::confirmed_check::ElevatedResult::Change {
            answer,
        }) => answer,
        Ok(_) => ChangeAnswer::Refused {
            reason: "the raised part gave an answer for another action".to_string(),
        },
        Err(error) => change_answer_from_raised_error(error),
    };
    return (answer, None);
}

/// What:
///     `run_setup_in_place` runs setup and keeps any raised part in the caller's session slot.
/// Why:
///     The host method stays short while the raised or direct path lives in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSetupInPlace(elevated: boolean, steps: SetupStep[], session: RaisedSetup | undefined): SetupOutcome
/// ```
pub fn run_setup_in_place(
    elevated: bool,
    steps: &[SetupStep],
    session: &mut Option<RaisedSetup>,
) -> SetupOutcome {
    // `perform_environment_setup` returns the outcome and any waiting raised part.
    let (outcome, kept) = perform_environment_setup(elevated, steps, session.take());
    *session = kept;
    return outcome;
}

/// What:
///     `perform_environment_setup` runs setup directly when already raised or through the raised part otherwise.
/// Why:
///     The two paths share progress painting and outcome kinds in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performEnvironmentSetup(elevated: boolean, steps: SetupStep[], session: RaisedSetup | undefined): { outcome: SetupOutcome; session: RaisedSetup | undefined }
/// ```
pub fn perform_environment_setup(
    elevated: bool,
    steps: &[SetupStep],
    session: Option<RaisedSetup>,
) -> (SetupOutcome, Option<RaisedSetup>) {
    if elevated || steps.is_empty() {
        // `has_takeover_step` decides whether this direct run paints take-over progress.
        let has_takeover: bool = crate::setup_plan::has_takeover_step(steps);
        // `TakeoverProgressView::for_put_back` names putting the older version back from the start.
        let mut view: crate::takeover_progress_view::TakeoverProgressView =
            if takeover_putting_back_in_steps(steps) {
                crate::takeover_progress_view::TakeoverProgressView::for_put_back(
                    crate::win::console::is_terminal(),
                )
            } else if has_takeover {
                crate::takeover_progress_view::TakeoverProgressView::new(
                    crate::win::console::is_terminal(),
                )
            } else {
                crate::takeover_progress_view::TakeoverProgressView::for_setup(
                    crate::win::console::is_terminal(),
                )
            };
        if has_takeover {
            // `paint_start` shows the starting line before the first service progress line.
            crate::win::progress_console::paint_start(&view);
        }
        // `paint` forwards setup events or an idle heartbeat with the view's own words.
        let mut paint = |event: Option<crate::setup_run::SetupProgressEvent>| match event {
            Some(progress_event) => {
                crate::win::progress_console::paint_event(&mut view, &progress_event);
            }
            None => {
                crate::win::progress_console::paint_heartbeat(&mut view);
            }
        };
        // `match` maps the direct setup result into the outcome kinds.
        let outcome: SetupOutcome =
            match crate::win::setup_execution::run_setup_with_heartbeat(steps, &mut paint) {
                Ok(crate::setup_run::SetupRunResult::Holds {
                    holds,
                    done_plan,
                }) => match done_plan {
                    Some(plan) => SetupOutcome::TakeoverDone {
                        holds,
                        plan,
                    },
                    None => SetupOutcome::Done(holds),
                },
                Ok(crate::setup_run::SetupRunResult::PutBack {
                    older,
                }) => SetupOutcome::TakeoverPutBack {
                    older,
                },
                Err(failure) => crate::setup_run::setup_outcome_from_failure(failure),
            };
        return (outcome, session);
    }
    return perform_raised_setup(steps, session);
}

/// What:
///     `perform_raised_setup` starts the raised setup part and keeps it waiting for the next change.
/// Why:
///     One permission window covers setup and the change confirmed after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performRaisedSetup(steps: SetupStep[], session: RaisedSetup | undefined): { outcome: SetupOutcome; session: RaisedSetup | undefined }
/// ```
pub fn perform_raised_setup(
    steps: &[SetupStep],
    session: Option<RaisedSetup>,
) -> (SetupOutcome, Option<RaisedSetup>) {
    if let Some(old) = session {
        stop(old);
    }
    // `match` maps the raised setup start into the outcome kinds and session.
    return match launch_setup_session(steps) {
        SetupSessionStart::Started {
            session: started,
            result,
        } => match result {
            crate::confirmed_check::ElevatedResult::Setup {
                holds,
                error,
                done_plan,
                ..
            } => match holds {
                Some(value) => (
                    match done_plan {
                        Some(plan) => SetupOutcome::TakeoverDone {
                            holds: value,
                            plan,
                        },
                        None => SetupOutcome::Done(value),
                    },
                    Some(started),
                ),
                None => {
                    stop(started);
                    let message: String = error.unwrap_or_else(|| {
                        return "setup did not report what holds".to_string();
                    });
                    (SetupOutcome::Failed(message), None)
                }
            },
            _ => {
                stop(started);
                (
                    SetupOutcome::Failed(
                        "the raised part gave an answer for another action".to_string(),
                    ),
                    None,
                )
            }
        },
        SetupSessionStart::Ended {
            result,
        } => {
            // `match` turns a take-over ending frame into its console outcome.
            match result {
                crate::confirmed_check::ElevatedResult::Setup {
                    takeover: Some(takeover),
                    ..
                } => (
                    crate::setup_run::setup_outcome_from_takeover_result(takeover),
                    None,
                ),
                crate::confirmed_check::ElevatedResult::Setup {
                    error,
                    ..
                } => {
                    let message: String = error.unwrap_or_else(|| {
                        return "setup did not report what holds".to_string();
                    });
                    (SetupOutcome::Failed(message), None)
                }
                _ => (SetupOutcome::TakeoverInterrupted, None),
            }
        }
        SetupSessionStart::Cancelled => (SetupOutcome::PermissionDenied, None),
        SetupSessionStart::NoAnswer => {
            if has_takeover_step(steps) {
                // `TakeoverInterrupted` says the raised part died before saying how it ended.
                return (SetupOutcome::TakeoverInterrupted, None);
            }
            (
                SetupOutcome::Failed("the raised part did not answer".to_string()),
                None,
            )
        }
        SetupSessionStart::Failed(message) => (SetupOutcome::Failed(message), None),
    };
}

/// What:
///     `perform_raised_uninstall` starts one raised copy for removing wfwc and reads its outcome.
/// Why:
///     An ordinary person with an administrator's password removes wfwc through one permission window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performRaisedUninstall(keepDecisions: boolean): UninstallOutcome
/// ```
pub fn perform_raised_uninstall(keep_decisions: bool) -> UninstallOutcome {
    // `match` maps a cancelled or failed launch and a finished summary to the outcome kinds.
    match launch_uninstall(keep_decisions) {
        Ok(crate::confirmed_check::ElevatedResult::Uninstall {
            summary: Some(value),
            ..
        }) => return UninstallOutcome::Done(value),
        Ok(crate::confirmed_check::ElevatedResult::Uninstall {
            summary: None,
            error,
        }) => {
            return UninstallOutcome::Failed(
                error.unwrap_or_else(|| return "removal did not report an outcome".to_string()),
            );
        }
        Ok(_) => {
            return UninstallOutcome::Failed(
                "the raised part gave an answer for another action".to_string(),
            );
        }
        Err(RaisedError::Cancelled) => return UninstallOutcome::PermissionDenied,
        Err(RaisedError::NoAnswer) => {
            return UninstallOutcome::Failed("the raised part did not answer".to_string());
        }
        Err(RaisedError::Silent) => return UninstallOutcome::Failed(raised_copy_silent_message()),
        Err(RaisedError::Failed(message)) => return UninstallOutcome::Failed(message),
    }
}

/// What:
///     `finish_raised_setup` closes a raised part still waiting after setup.
/// Why:
///     A command that ends without a change leaves no raised process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishRaisedSetup(session: RaisedSetup | undefined): undefined
/// ```
pub fn finish_raised_setup(session: Option<RaisedSetup>) {
    if let Some(waiting) = session {
        stop(waiting);
    }
}

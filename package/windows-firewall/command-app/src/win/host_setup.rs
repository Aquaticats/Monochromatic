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
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    SetupOutcome,
};
/// What:
///     `crate::uninstall_types::UninstallOutcome` is the command-side removal outcome.
/// Why:
///     A non-raised removal reports the same outcome kinds as every other removal.
use crate::uninstall_types::UninstallOutcome;
/// What:
///     `crate::win::elevation::{ RaisedSetup, SetupSessionStart, launch_for_change, launch_setup_session, send_change, stop }`
///     start and use the raised part.
/// Why:
///     A session left waiting after setup takes the next confirmed change.
use crate::win::elevation::{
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
        Err(message) => {
            if message.contains("did not answer") {
                ChangeAnswer::NoAnswer
            } else {
                ChangeAnswer::Refused {
                    reason: message,
                }
            }
        }
    };
    return (answer, None);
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
            } => match holds {
                Some(value) => (SetupOutcome::Done(value), Some(started)),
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
        SetupSessionStart::Cancelled => (SetupOutcome::PermissionDenied, None),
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
        Err(message) => {
            if message == "cancelled" {
                return UninstallOutcome::PermissionDenied;
            }
            return UninstallOutcome::Failed(message);
        }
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

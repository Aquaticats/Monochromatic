//! What:
//!     Starting a raised setup session and reading its progress frames until the setup answer.
//! Why:
//!     The console draws the take-over progress and gets the ending while reusing the one private pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SetupSessionStart = ...;
//! export function launchSetupSession(steps: SetupStep[]): SetupSessionStart
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, SetupResource }` are the action and frame shapes.
/// Why:
///     The setup action carries the steps and take-over resources,
///     and frames carry progress or the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedAction, ElevatedResult, SetupResource } from '../confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    SetupResource,
};
/// What:
///     `crate::setup_plan::{ has_takeover_step, takeover_fingerprint_in_steps, takeover_putting_back_in_steps }`
///     read the take-over step and whether it puts the older version back.
/// Why:
///     Only a setup with a take-over sends plan and checked service resources,
///     and a put-back setup names its own progress words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasTakeoverStep, takeoverFingerprintInSteps, takeoverPuttingBackInSteps } from '../setup_plan.ts';
/// ```
use crate::setup_plan::{
    has_takeover_step,
    takeover_fingerprint_in_steps,
    takeover_putting_back_in_steps,
};
/// What:
///     `crate::setup_run::SetupProgressEvent` is one progress event painted on the console.
/// Why:
///     Each progress frame becomes the same event the direct host paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent } from '../setup_run.ts';
/// ```
use crate::setup_run::SetupProgressEvent;
/// What:
///     `crate::takeover_progress_view::TakeoverProgressView` picks in-place or plain progress lines.
/// Why:
///     The console needs one view across all progress frames of one setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressView } from '../takeover_progress_view.ts';
/// ```
use crate::takeover_progress_view::TakeoverProgressView;
/// What:
///     `crate::win::elevation::{ OpenStart, RaisedSetup, finish_session, open_raised, read_message }`
///     connect the raised part and read its frames.
/// Why:
///     The setup session uses the same opened private pipe as every other raised action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenStart, RaisedSetup, finishSession, openRaised, readMessage } from './elevation.ts';
/// ```
use crate::win::elevation::{
    OpenStart,
    RaisedError,
    RaisedSetup,
    finish_session,
    open_raised,
    read_message,
};
/// What:
///     `crate::raised_copy_answer_wait::raised_copy_silent_message` writes the plain sentence
///     for a raised copy that stayed silent past the bound.
/// Why:
///     Setup shows the same plain words as the other commands when its raised copy stops answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { raisedCopySilentMessage } from '../raised_copy_answer_wait.ts';
/// ```
use crate::raised_copy_answer_wait::raised_copy_silent_message;

/// What:
///     `SetupSessionStart` is what starting setup through the permission window produced:
///     the raised part waiting after setup,
///     a setup that ended without holds with its result,
///     the permission window answered No,
///     or a plain launch error.
/// Why:
///     Setup reports a refused window and a take-over ending separately from a step that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupSessionStart =
///   | { kind: 'started'; session: RaisedSetup; result: ElevatedResult }
///   | { kind: 'ended'; result: ElevatedResult }
///   | { kind: 'cancelled' }
///   | { kind: 'no_answer' }
///   | { kind: 'failed'; message: string };
/// ```
pub enum SetupSessionStart {
    /// The raised part ran setup and waits for the next confirmed change.
    Started {
        /// The raised part waiting after setup.
        session: RaisedSetup,
        /// What setup reported.
        result: ElevatedResult,
    },
    /// Setup ended without holds,
    /// for example a failed or refused take-over,
    /// and the raised part closed.
    Ended {
        /// What setup reported.
        result: ElevatedResult,
    },
    /// Windows' permission window was answered No.
    Cancelled,
    /// The raised part closed its pipe without sending its setup result.
    NoAnswer,
    /// Windows did not open the window or the raised part failed.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `launch_setup_session` opens the one window for the confirmed setup steps,
///     reads progress and what setup reported and keeps the raised part for the next change.
/// Why:
///     A first command on a new PC sets up and then changes in one raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchSetupSession(steps: SetupStep[]): SetupSessionStart
/// ```
pub fn launch_setup_session(steps: &[wfwc_rule_core::screen::SetupStep]) -> SetupSessionStart {
    // `has_takeover` says whether the take-over progress and its resources belong to this setup.
    let has_takeover: bool = has_takeover_step(steps);
    // `Vec::new()` starts the take-over resources empty.
    let mut resources: Vec<SetupResource> = Vec::new();
    if has_takeover {
        // `SetupResource::TakeoverPlan` permits reading the plan again in the raised part.
        resources.push(SetupResource::TakeoverPlan);
        if let Some(fingerprint) = takeover_fingerprint_in_steps(steps) {
            // `SetupResource::TakeoverService` carries only the checked service bytes, never a path.
            resources.push(SetupResource::TakeoverService {
                fingerprint: fingerprint.clone(),
            });
        }
    }
    // `ElevatedAction::Setup` sends the confirmed steps and resources as typed data.
    let action: ElevatedAction = ElevatedAction::Setup {
        steps: steps.to_vec(),
        resources,
    };
    // `TakeoverProgressView` chooses in-place terminal lines or plain script lines and names the put-back.
    let mut view: TakeoverProgressView = if takeover_putting_back_in_steps(steps) {
        TakeoverProgressView::for_put_back(crate::win::console::is_terminal())
    } else if has_takeover {
        TakeoverProgressView::new(crate::win::console::is_terminal())
    } else {
        TakeoverProgressView::for_setup(crate::win::console::is_terminal())
    };
    // `match` connects the raised part and reads its progress and final setup result.
    return match open_raised(&action) {
        OpenStart::Cancelled => SetupSessionStart::Cancelled,
        OpenStart::NoAnswer => SetupSessionStart::NoAnswer,
        OpenStart::Failed(message) => SetupSessionStart::Failed(message),
        OpenStart::Opened(mut session) => {
            if has_takeover {
                // `paint_start` shows the starting line while the raised part begins.
                crate::win::progress_console::paint_start(&view);
            }
            loop {
                // `read_message` waits for the next frame from the raised part.
                let received: Result<ElevatedResult, RaisedError> =
                    read_message(&mut session.stream);
                let frame: ElevatedResult = match received {
                    Ok(value) => value,
                    Err(RaisedError::NoAnswer) => {
                        finish_session(session);
                        return SetupSessionStart::NoAnswer;
                    }
                    Err(RaisedError::Cancelled) => {
                        finish_session(session);
                        return SetupSessionStart::Failed(
                            "the raised part cancelled its answer".to_string(),
                        );
                    }
                    Err(RaisedError::Silent) => {
                        finish_session(session);
                        return SetupSessionStart::Failed(raised_copy_silent_message());
                    }
                    Err(RaisedError::Failed(error)) => {
                        finish_session(session);
                        return SetupSessionStart::Failed(error);
                    }
                };
                // `match` paints progress frames and returns on the final setup frame.
                match frame {
                    ElevatedResult::Progress {
                        line,
                    } => {
                        // `paint_event` shows one service progress line through the view.
                        crate::win::progress_console::paint_event(
                            &mut view,
                            &SetupProgressEvent::TakeoverLine(line),
                        );
                    }
                    ElevatedResult::Heartbeat => {
                        // `paint_heartbeat` shows the still-working line when progress is quiet.
                        crate::win::progress_console::paint_heartbeat(&mut view);
                    }
                    ElevatedResult::SetupStepProgress {
                        step,
                        position,
                        total,
                    } => {
                        // `paint_event` shows the setup step running beside the take-over.
                        crate::win::progress_console::paint_event(
                            &mut view,
                            &SetupProgressEvent::SetupStep {
                                step,
                                position,
                                total,
                            },
                        );
                    }
                    ElevatedResult::Setup {
                        holds,
                        error,
                        takeover,
                        done_plan,
                    } => {
                        // `result` keeps the whole setup frame for the waiting session or ending.
                        let result: ElevatedResult = ElevatedResult::Setup {
                            holds,
                            error,
                            takeover,
                            done_plan,
                        };
                        if matches!(
                            result,
                            ElevatedResult::Setup {
                                holds: Some(_),
                                ..
                            }
                        ) {
                            // `Started` keeps the raised part waiting for the next confirmed change.
                            return SetupSessionStart::Started {
                                session,
                                result,
                            };
                        }
                        finish_session(session);
                        if matches!(
                            result,
                            ElevatedResult::Setup {
                                takeover: Some(_),
                                ..
                            }
                        ) {
                            // `Ended` carries the take-over ending to the console's end screens.
                            return SetupSessionStart::Ended {
                                result,
                            };
                        }
                        // `let ElevatedResult::Setup` extracts the plain error for a setup failure.
                        if let ElevatedResult::Setup {
                            error: Some(setup_message),
                            ..
                        } = result
                        {
                            return SetupSessionStart::Failed(setup_message);
                        }
                        return SetupSessionStart::Failed(
                            "setup did not report what holds".to_string(),
                        );
                    }
                    _ => {
                        finish_session(session);
                        return SetupSessionStart::Failed(
                            "the raised part gave an answer for another action".to_string(),
                        );
                    }
                }
            }
        }
    };
}

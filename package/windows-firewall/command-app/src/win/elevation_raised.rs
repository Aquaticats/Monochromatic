//! What:
//!     The raised copy of wfwc:
//!     it connects to the console's private pipe,
//!     reads one confirmed action at a time,
//!     checks each again,
//!     does that work,
//!     and after setup reads at most one more confirmed change or a stop.
//! Why:
//!     One permission window covers the first setup and the change the person confirms next,
//!     and the raised part acts on nothing that was not confirmed in the console.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runElevatedFile(pipeName: string, parentPid: number | undefined): number;
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_action, validate_elevated_action }`
///     are the action shapes and rechecks.
/// Why:
///     The raised part receives and validates only these structured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedAction, ElevatedResult, decodeElevatedAction, validateElevatedAction } from './confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_action,
    validate_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the command-side change answer
///     and the confirmed change request.
/// Why:
///     The raised part reads confirmed changes from the pipe and reports a refused change as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from '../environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::setup_run::{ SetupProgressEvent, SetupRunFailure, SetupRunResult, takeover_result_from_failure }`
///     are the worker's progress,
///     failure and success values and the mapper to a raised take-over result.
/// Why:
///     The setup worker forwards progress and maps failure endings and a put-back ending for the console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent, SetupRunFailure, SetupRunResult, takeoverResultFromFailure } from '../setup_run.ts';
/// ```
use crate::setup_run::{
    SetupProgressEvent,
    SetupRunFailure,
    SetupRunResult,
    takeover_result_from_failure,
};
/// What:
///     `crate::uninstall_types::UninstallOutcome` is what the Windows removal returned.
/// Why:
///     The raised copy reports the removal summary or failure as structured data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::UninstallOutcome;
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` sends one confirmed change to the service.
/// Why:
///     The raised part applies the change through the one sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyConfirmedChange } from './elevation_apply.ts';
/// ```
use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `crate::win::elevation_pipe::open_client_pipe` connects with identification-only security.
/// Why:
///     The raised copy checks its server is the console process that started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openClientPipe } from './elevation_pipe.ts';
/// ```
use crate::win::elevation_pipe::open_client_pipe;
/// What:
///     `crate::win::elevation_pipe_io::PipeStream` is the connected stream to the console.
/// Why:
///     Both sides exchange framed messages over this one stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PipeStream } from './elevation_pipe_io.ts';
/// ```
use crate::win::elevation_pipe_io::PipeStream;
/// What:
///     `crate::win::elevation_raised_work::{ run_work_with_heartbeats, write_result }`
///     run one blocking action while sending heartbeats and write one result frame.
/// Why:
///     The raised copy keeps saying it is alive through long rightful work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWorkWithHeartbeats, writeResult } from './elevation_raised_work.ts';
/// ```
use crate::win::elevation_raised_work::{
    WhenNobodyListens,
    run_work_with_heartbeats,
    write_result,
};
/// What:
///     `wfwc_rule_core::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Validation checks setup steps against the fixed install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::TakeoverResult` is the raised part's take-over ending value.
/// Why:
///     The worker sends an interrupted ending when it ends without a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverResult } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::TakeoverResult;
/// What:
///     `wfwc_service_messages::read_frame` is the shared frame reader for the action stream.
/// Why:
///     A half-written action waits for the rest and an oversized one is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFrame } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::read_frame;

/// What:
///     `run_elevated_file` connects to the console's pipe,
///     reads one action at a time,
///     checks each again and does that work.
///     After a setup that worked it reads one more confirmed change or a stop.
/// Why:
///     The raised copy has no command line built from text and checks every message itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runElevatedFile(pipeName: string, parentPid: number | undefined): number
/// ```
pub fn run_elevated_file(
    pipe_name: &str,
    parent_pid: Option<u32>,
) -> i32 {
    let Some(parent) = parent_pid else {
        return 1;
    };
    let mut stream: PipeStream = match open_client_pipe(pipe_name, parent) {
        Ok(value) => value,
        Err(_) => return 1,
    };
    let folder: WindowsPath = WindowsPath::new(crate::win::INSTALL_FOLDER);
    loop {
        let bytes: Vec<u8> = match read_frame(&mut stream) {
            Ok(value) => value,
            Err(_) => return 0,
        };
        let text: String = match String::from_utf8(bytes) {
            Ok(value) => value,
            Err(_) => return refuse(&mut stream, "the confirmed change could not be read"),
        };
        let parsed: ElevatedAction = match decode_elevated_action(text.as_str()) {
            Some(value) => value,
            None => return refuse(&mut stream, "the confirmed change could not be read"),
        };
        if let Some(reason) = validate_elevated_action(&parsed, &folder) {
            return refuse(&mut stream, reason.as_str());
        }
        // `match` runs one checked action and keeps reading only after a good setup.
        match parsed {
            ElevatedAction::Stop => return 0,
            ElevatedAction::Change {
                change,
            } => {
                // `cannot_start` says the change worker thread was refused.
                let cannot_start: ElevatedResult = ElevatedResult::Change {
                    answer: ChangeAnswer::Refused {
                        reason: "cannot start change work".to_string(),
                    },
                };
                // `disconnected` says the change worker ended without a result.
                let disconnected: ElevatedResult = ElevatedResult::Change {
                    answer: ChangeAnswer::Refused {
                        reason: "the raised part ended before the change finished".to_string(),
                    },
                };
                let _ = run_work_with_heartbeats(
                    &mut stream,
                    "wfwc-change",
                    &cannot_start,
                    &disconnected,
                    WhenNobodyListens::FinishTheWork,
                    move |_progress: &mut dyn FnMut(SetupProgressEvent)| {
                        return apply_change_result(change.as_ref());
                    },
                );
                return 0;
            }
            ElevatedAction::Setup {
                steps,
                ..
            } => {
                // `run_setup_worker` starts the worker and drives its progress and heartbeat frames.
                let keep_open: bool = run_setup_worker(&mut stream, steps.as_slice());
                if !keep_open {
                    return 0;
                }
            }
            ElevatedAction::Uninstall {
                keep_decisions,
            } => {
                // `cannot_start` says the removal worker thread was refused.
                let cannot_start: ElevatedResult = ElevatedResult::Uninstall {
                    summary: None,
                    error: Some("cannot start removal work".to_string()),
                };
                // `disconnected` says the removal worker ended without a result.
                let disconnected: ElevatedResult = ElevatedResult::Uninstall {
                    summary: None,
                    error: Some("removal ended before it reported an outcome".to_string()),
                };
                let _ = run_work_with_heartbeats(
                    &mut stream,
                    "wfwc-uninstall",
                    &cannot_start,
                    &disconnected,
                    WhenNobodyListens::FinishTheWork,
                    move |_progress: &mut dyn FnMut(SetupProgressEvent)| {
                        return uninstall_result(keep_decisions);
                    },
                );
                return 0;
            }
        }
    }
}

/// What:
///     `run_setup_worker` runs one setup in a worker thread while forwarding progress and heartbeats.
/// Why:
///     The main loop must stay able to write heartbeats and notice a closed console while the service works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSetupWorker(stream: PipeStream, steps: SetupStep[]): boolean {
///   const channel = new MessageChannel();
///   startWorker(() => post(done(send(toSetupResult(steps)))));
///   let succeeded = false;
///   while (true) {
///     const msg = receiveTimeout(2s);
///     if (!msg) { if (!write(stream, heartbeat)) return false; continue; }
///     if (msg.kind === 'event') { if (!write(stream, frame(msg.event))) return false; continue; }
///     succeeded = msg.result.kind === 'setup' && msg.result.holds !== null;
///     write(stream, msg.result); break;
///   }
///   return succeeded;
/// }
/// ```
fn run_setup_worker(
    stream: &mut PipeStream,
    steps: &[wfwc_rule_core::screen::SetupStep],
) -> bool {
    // `owned_steps` gives the worker its own steps that outlive this call.
    let owned_steps: Vec<wfwc_rule_core::screen::SetupStep> = steps.to_vec();
    // `cannot_start` says setup could not start a worker thread.
    let cannot_start: ElevatedResult = ElevatedResult::Setup {
        holds: None,
        error: Some("cannot start setup work".to_string()),
        takeover: None,
        done_plan: None,
    };
    // `disconnected` says the worker ended without sending its final result.
    let disconnected: ElevatedResult = ElevatedResult::Setup {
        holds: None,
        error: None,
        takeover: Some(TakeoverResult::Interrupted),
        done_plan: None,
    };
    // `result` is the worker's final frame, or nothing when the console closed.
    let Some(result) = run_work_with_heartbeats(
        stream,
        "wfwc-setup",
        &cannot_start,
        &disconnected,
        WhenNobodyListens::End,
        move |progress: &mut dyn FnMut(SetupProgressEvent)| {
            return setup_result(&owned_steps, progress);
        },
    ) else {
        return false;
    };
    // `matches!` keeps the session open only when setup reported holds.
    return matches!(
        result,
        ElevatedResult::Setup {
            holds: Some(_),
            ..
        }
    );
}

/// What:
///     `setup_result` performs the confirmed setup steps and wraps what they reported.
/// Why:
///     The console reads what holds,
///     a setup error,
///     or how the take-over ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupResult(steps: SetupStep[], progress: (event: SetupProgressEvent) => void): ElevatedResult
/// ```
fn setup_result(
    steps: &[wfwc_rule_core::screen::SetupStep],
    progress: &mut dyn FnMut(SetupProgressEvent),
) -> ElevatedResult {
    // `perform_setup_steps` runs the steps and reports progress through the callback.
    let outcome = crate::win::setup::perform_setup_steps(steps, progress);
    // `match` wraps the setup holds, put-back ending, error or take-over ending as a setup result.
    return match outcome {
        Ok(SetupRunResult::Holds {
            holds,
            done_plan,
        }) => ElevatedResult::Setup {
            holds: Some(holds),
            error: None,
            takeover: None,
            done_plan,
        },
        Ok(SetupRunResult::PutBack {
            older,
        }) => ElevatedResult::Setup {
            holds: None,
            error: None,
            takeover: Some(TakeoverResult::PutBack {
                older,
            }),
            done_plan: None,
        },
        Err(SetupRunFailure::Message(message)) => ElevatedResult::Setup {
            holds: None,
            error: Some(message),
            takeover: None,
            done_plan: None,
        },
        Err(SetupRunFailure::Takeover(failure)) => ElevatedResult::Setup {
            holds: None,
            error: None,
            takeover: Some(takeover_result_from_failure(failure)),
            done_plan: None,
        },
    };
}

/// What:
///     `apply_change_result` sends one confirmed change and wraps its answer.
/// Why:
///     The change result shape carries the service answer unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyChangeResult(change: ConfirmedChange): ElevatedResult
/// ```
fn apply_change_result(change: &ConfirmedChange) -> ElevatedResult {
    return ElevatedResult::Change {
        answer: apply_confirmed_change(change, &mut |found| {
            if crate::win::console::is_terminal() {
                crate::win::console::write_progress(found);
            }
        }),
    };
}

/// What:
///     `uninstall_result` performs the removal and wraps its outcome as an elevated result.
/// Why:
///     The console reads what stayed and went from the waiting raised copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallResult(keepDecisions: boolean): ElevatedResult
/// ```
fn uninstall_result(keep_decisions: bool) -> ElevatedResult {
    // `match` wraps a done summary or the failure text as the uninstall result.
    match crate::win::uninstall::perform_uninstall(keep_decisions) {
        UninstallOutcome::Done(summary) => {
            return ElevatedResult::Uninstall {
                summary: Some(summary),
                error: None,
            };
        }
        UninstallOutcome::Failed(message) => {
            return ElevatedResult::Uninstall {
                summary: None,
                error: Some(message),
            };
        }
        UninstallOutcome::PermissionDenied => {
            return ElevatedResult::Uninstall {
                summary: None,
                error: Some("Windows did not give permission".to_string()),
            };
        }
    }
}

/// What:
///     `refuse` sends one refused change answer and ends the raised copy.
/// Why:
///     The console shows the same failure screen as any refused change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(stream: PipeStream, reason: string): number
/// ```
fn refuse(
    stream: &mut PipeStream,
    reason: &str,
) -> i32 {
    let result: ElevatedResult = ElevatedResult::Change {
        answer: ChangeAnswer::Refused {
            reason: reason.to_string(),
        },
    };
    let _ = write_result(stream, &result);
    return 0;
}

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
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_action, encode_elevated_result, validate_elevated_action }`
///     are the action shapes and rechecks.
/// Why:
///     The raised part receives and validates only these structured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedAction, ElevatedResult, decodeElevatedAction, encodeElevatedResult, validateElevatedAction } from './confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_action,
    encode_elevated_result,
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
///     `std::sync::mpsc::{ Receiver, RecvTimeoutError, channel }` carries worker progress and results.
/// Why:
///     The raised main loop must keep sending heartbeats while the worker waits on the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel / queues.
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    channel,
};
/// What:
///     `std::time::Duration` sets how long the raised part waits before a heartbeat.
/// Why:
///     The progress line must never stand still for more than a few seconds without saying what is being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() differences in milliseconds.
/// ```
use std::time::Duration;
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
///     `wfwc_service_messages::{ read_frame, write_frame }` are the shared framed message helpers.
/// Why:
///     A half-written message waits for the rest and an oversized one is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFrame, writeFrame } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    read_frame,
    write_frame,
};

/// What:
///     `HEARTBEAT_SECONDS` is how long the raised part waits without a progress event before sending one.
/// Why:
///     The owner asked the line never to stand still for more than a few seconds without saying what is being done,
///     and every measured service phase between rule events takes well under this wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEARTBEAT_SECONDS = 2;
/// ```
const HEARTBEAT_SECONDS: u64 = 2;

/// What:
///     `WorkerMessage` is what the setup worker sends back to the raised main loop.
///     Its sibling is a direct `ElevatedResult`,
///     which would leave the main loop blocked while the worker runs.
/// Why:
///     The main loop can then send a heartbeat every `HEARTBEAT_SECONDS` while waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerMessage = { kind: 'event'; event: SetupProgressEvent } | { kind: 'done'; result: ElevatedResult };
/// ```
enum WorkerMessage {
    /// One progress event to forward to the console.
    Event(
        /// The event the worker reported.
        SetupProgressEvent,
    ),
    /// The final setup result the worker produced.
    Done(
        /// The result frame to send to the console.
        ElevatedResult,
    ),
}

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
                let result: ElevatedResult = apply_change_result(change.as_ref());
                write_result(&mut stream, &result);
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
                let result: ElevatedResult = uninstall_result(keep_decisions);
                write_result(&mut stream, &result);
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
    // `channel()` makes the queue from the worker thread to this main loop.
    let (sender, receiver): (
        std::sync::mpsc::Sender<WorkerMessage>,
        Receiver<WorkerMessage>,
    ) = channel();
    // `steps.to_vec()` gives the worker its own steps that outlive this call.
    let owned_steps: Vec<wfwc_rule_core::screen::SetupStep> = steps.to_vec();
    // `spawn` starts the worker thread without panicking on failure.
    let spawned = std::thread::Builder::new()
        .name("wfwc-setup".to_string())
        .spawn(move || {
            // `progress` sends each setup event to the waiting main loop.
            let mut progress = |event: SetupProgressEvent| {
                let _ = sender.send(WorkerMessage::Event(event));
            };
            // `setup_result` runs the steps and wraps their ending.
            let result: ElevatedResult = setup_result(&owned_steps, &mut progress);
            let _ = sender.send(WorkerMessage::Done(result));
        });
    if spawned.is_err() {
        // `Setup` with a plain error says setup could not start a worker thread.
        let result: ElevatedResult = ElevatedResult::Setup {
            holds: None,
            error: Some("cannot start setup work".to_string()),
            takeover: None,
            done_plan: None,
        };
        let _ = write_result(stream, &result);
        return false;
    }
    // `Heartbeat` as the first frame shows the starting line in the console at once.
    if !write_result(stream, &ElevatedResult::Heartbeat) {
        return false;
    }
    // `succeeded` says whether the raised part stays waiting for the next confirmed change.
    let succeeded: bool = loop {
        // `recv_timeout` waits for one worker message or the heartbeat interval.
        match receiver.recv_timeout(Duration::from_secs(HEARTBEAT_SECONDS)) {
            Ok(WorkerMessage::Event(event)) => {
                // `progress_frame` turns the event into the pipe frame the console reads.
                let frame: ElevatedResult = progress_frame(event);
                if !write_result(stream, &frame) {
                    return false;
                }
            }
            Ok(WorkerMessage::Done(result)) => {
                // `matches!` keeps the session open only when setup reported holds.
                let keep_open: bool = matches!(
                    result,
                    ElevatedResult::Setup {
                        holds: Some(_),
                        ..
                    }
                );
                let _ = write_result(stream, &result);
                break keep_open;
            }
            Err(RecvTimeoutError::Timeout) => {
                // `Heartbeat` says the progress line is still working after a quiet wait.
                if !write_result(stream, &ElevatedResult::Heartbeat) {
                    return false;
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                // `Interrupted` says the worker ended without sending its final result.
                let result: ElevatedResult = ElevatedResult::Setup {
                    holds: None,
                    error: None,
                    takeover: Some(TakeoverResult::Interrupted),
                    done_plan: None,
                };
                let _ = write_result(stream, &result);
                return false;
            }
        }
    };
    return succeeded;
}

/// What:
///     `progress_frame` turns one setup progress event into its pipe frame value.
/// Why:
///     The console reads one typed frame kind per event and paints it through the same view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function progressFrame(event: SetupProgressEvent): ElevatedResult { ... }
/// ```
fn progress_frame(event: SetupProgressEvent) -> ElevatedResult {
    // `match` maps the two event kinds to their matching raised result frames.
    return match event {
        SetupProgressEvent::TakeoverLine(line) => ElevatedResult::Progress {
            line,
        },
        SetupProgressEvent::SetupStep {
            step,
            position,
            total,
        } => ElevatedResult::SetupStepProgress {
            step,
            position,
            total,
        },
    };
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
///     `write_result` sends one framed result message to the console and says whether it went.
/// Why:
///     A closed console pipe tells the raised part to stop the child and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeResult(stream: PipeStream, result: ElevatedResult): boolean
/// ```
fn write_result(
    stream: &mut PipeStream,
    result: &ElevatedResult,
) -> bool {
    // `match` encodes the frame or reports failure without panicking.
    let text: String = match encode_elevated_result(result) {
        Ok(value) => value,
        Err(_) => return false,
    };
    // `write_frame` sends the frame and reports whether the console pipe still works.
    return write_frame(stream, text.as_bytes()).is_ok();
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

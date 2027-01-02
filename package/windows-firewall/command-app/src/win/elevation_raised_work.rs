//! What:
//!     Running one raised action's blocking work on a worker thread
//!     while the main thread sends heartbeats and progress frames to the console.
//! Why:
//!     A long rule change or removal may rightly take longer than the answer bound,
//!     so the raised copy keeps saying it is alive instead of falling silent.

/// What:
///     `crate::confirmed_check::{ ElevatedResult, encode_elevated_result }` are one frame sent back
///     to the console and its JSON encoder.
/// Why:
///     The worker loop writes progress,
///     heartbeats and the final result as this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedResult, encodeElevatedResult } from '../confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedResult,
    encode_elevated_result,
};
/// What:
///     `crate::setup_run::SetupProgressEvent` is one progress event the setup worker reports.
/// Why:
///     The same worker channel carries setup progress and the final action result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent } from '../setup_run.ts';
/// ```
use crate::setup_run::SetupProgressEvent;
/// What:
///     `crate::win::elevation_pipe_io::PipeStream` is the console pipe both sides exchange frames on.
/// Why:
///     Only the main thread writes frames so heartbeats and results never interleave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PipeStream } from './elevation_pipe_io.ts';
/// ```
use crate::win::elevation_pipe_io::PipeStream;
/// What:
///     `std::sync::mpsc::{ Receiver, RecvTimeoutError, Sender, channel }` carry worker progress and results.
/// Why:
///     The main loop wakes on a message or the heartbeat interval without blocking on the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel / queues.
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
    channel,
};
/// What:
///     `std::time::Duration` sets how long the main loop waits before a heartbeat.
/// Why:
///     The console line must never stand still for more than a few seconds without saying work continues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() differences in milliseconds.
/// ```
use std::time::Duration;
/// What:
///     `wfwc_service_messages::write_frame` sends one encoded result frame.
/// Why:
///     Every raised result reaches the console in the shared length-prefixed frame format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFrame } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::write_frame;

/// What:
///     `HEARTBEAT_SECONDS` is the longest quiet wait before the raised part sends a heartbeat.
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
///     `WorkerMessage` is what a worker thread sends back to the raised main loop.
///     Its sibling is a direct `ElevatedResult`,
///     which would leave the main loop blocked while the worker runs.
/// Why:
///     The main loop can send heartbeats while waiting for progress or the final result.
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
    /// The final action result.
    Done(
        /// The result frame to send to the console.
        ElevatedResult,
    ),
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
pub(super) fn write_result(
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
///     `WhenNobodyListens` says what raised work does once its console is gone.
/// Why:
///     A person can close the window while the work runs.
///     A change or a removal that stops in the middle leaves the firewall half changed,
///     so it runs to its end;
///     a setup ends with its console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhenNobodyListens = 'finishTheWork' | 'end';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WhenNobodyListens {
    /// The work runs to its end,
    /// and its result is told to nobody.
    FinishTheWork,
    /// The caller ends at once.
    End,
}

/// What:
///     `run_work_with_heartbeats` runs `work` on a worker thread and sends heartbeats while it runs.
/// Why:
///     Long rightful work keeps the raised copy talking to the console,
///     so the console's silence bound catches only a copy that stopped answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWorkWithHeartbeats(stream, threadName, cannotStart, disconnected, whenNobodyListens, work): ElevatedResult | undefined
/// ```
pub(super) fn run_work_with_heartbeats<F>(
    stream: &mut PipeStream,
    thread_name: &str,
    cannot_start: &ElevatedResult,
    disconnected: &ElevatedResult,
    when_nobody_listens: WhenNobodyListens,
    work: F,
) -> Option<ElevatedResult>
where
    F: FnOnce(&mut dyn FnMut(SetupProgressEvent)) -> ElevatedResult + Send + 'static,
{
    // `channel()` makes the queue from the worker thread to this main loop.
    let (sender, receiver): (Sender<WorkerMessage>, Receiver<WorkerMessage>) = channel();
    // `spawned` starts the worker thread without panicking on refusal.
    let spawned = std::thread::Builder::new()
        .name(thread_name.to_string())
        .spawn(move || {
            // `progress` sends each progress event to the waiting main loop.
            let mut progress = |event: SetupProgressEvent| {
                let _ = sender.send(WorkerMessage::Event(event));
            };
            // `result` runs the blocking work with that progress callback.
            let result: ElevatedResult = work(&mut progress);
            let _ = sender.send(WorkerMessage::Done(result));
        });
    if spawned.is_err() {
        let _ = write_result(stream, cannot_start);
        // `Some(...)` hands the cannot-start result back to the caller's ending.
        return Some(cannot_start.clone());
    }
    // `Heartbeat` as the first frame shows the starting line in the console at once.
    // `listening` turns false with the first frame the console no longer takes.
    let mut listening: bool = write_result(stream, &ElevatedResult::Heartbeat);
    loop {
        if !listening && when_nobody_listens == WhenNobodyListens::End {
            return None;
        }
        // `recv_timeout` waits for one worker message or the heartbeat interval.
        match receiver.recv_timeout(Duration::from_secs(HEARTBEAT_SECONDS)) {
            Ok(WorkerMessage::Event(event)) => {
                let frame: ElevatedResult = progress_frame(event);
                listening = listening && write_result(stream, &frame);
            }
            Ok(WorkerMessage::Done(result)) => {
                let _ = write_result(stream, &result);
                // `Some(result)` hands the final result to the caller.
                return Some(result);
            }
            Err(RecvTimeoutError::Timeout) => {
                listening = listening && write_result(stream, &ElevatedResult::Heartbeat);
            }
            Err(RecvTimeoutError::Disconnected) => {
                let _ = write_result(stream, disconnected);
                // `Some(...)` hands the disconnected ending to the caller.
                return Some(disconnected.clone());
            }
        }
    }
}

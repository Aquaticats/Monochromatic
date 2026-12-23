//! What:
//!     Running the confirmed setup steps in a worker thread while the main thread paints heartbeats.
//! Why:
//!     An already elevated console also must not stand still for more than a few seconds while the service works.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runSetupWithHeartbeat(steps: SetupStep[], paint: (event?: SetupProgressEvent) => void): Result<SetupRunResult, SetupRunFailure>
//! ```

/// What:
///     `crate::setup_run::{ SetupProgressEvent, SetupRunFailure, SetupRunResult }` are the worker's progress,
///     failure and success values.
/// Why:
///     The painting loop receives progress events and returns the result unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent, SetupRunFailure, SetupRunResult } from '../setup_run.ts';
/// ```
use crate::setup_run::{
    SetupProgressEvent,
    SetupRunFailure,
    SetupRunResult,
};
/// What:
///     `std::sync::mpsc::{ Receiver, RecvTimeoutError, channel }` carries worker events to the painting loop.
/// Why:
///     The main thread wakes on each progress event or after the heartbeat wait.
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
///     `std::time::Duration` sets the heartbeat wait.
/// Why:
///     A quiet step up to two seconds still keeps the progress line moving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() differences in milliseconds.
/// ```
use std::time::Duration;
/// What:
///     `wfwc_rule_core::screen::{ SetupHolds, SetupStep }` are the setup values the worker returns and runs.
/// Why:
///     The worker performs exactly the confirmed steps and reports holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::SetupStep;

/// What:
///     `HEARTBEAT_SECONDS` is the longest quiet wait before a heartbeat paints the still-working line.
/// Why:
///     The owner asked the line never to stand still for more than a few seconds without saying what is being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEARTBEAT_SECONDS = 2;
/// ```
const HEARTBEAT_SECONDS: u64 = 2;

/// What:
///     `WorkerMessage` is what the setup worker sends its painting loop.
/// Why:
///     One channel carries progress events and the final result without blocking the loop on heartbeats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerMessage = { kind: 'event'; event: SetupProgressEvent } | { kind: 'done'; result: Result<SetupRunResult, SetupRunFailure> };
/// ```
enum WorkerMessage {
    /// One progress event the worker reported.
    Event(
        /// The progress event to paint.
        SetupProgressEvent,
    ),
    /// The worker finished with holds or a failure.
    Done(
        /// The setup result from the worker.
        Result<SetupRunResult, SetupRunFailure>,
    ),
}

/// What:
///     `run_setup_with_heartbeat` runs the confirmed setup steps and paints progress and idle heartbeats.
/// Why:
///     The main thread stays free to keep the progress line saying what is being done while the steps run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSetupWithHeartbeat(steps: SetupStep[], paint: (event?: SetupProgressEvent) => void): Result<SetupRunResult, SetupRunFailure>
/// ```
pub fn run_setup_with_heartbeat(
    steps: &[SetupStep],
    paint: &mut dyn FnMut(Option<SetupProgressEvent>),
) -> Result<SetupRunResult, SetupRunFailure> {
    // `channel()` makes the queue from the worker thread to this painting loop.
    let (sender, receiver): (
        std::sync::mpsc::Sender<WorkerMessage>,
        Receiver<WorkerMessage>,
    ) = channel();
    // `steps.to_vec()` gives the worker its own steps for the thread.
    let owned_steps: Vec<SetupStep> = steps.to_vec();
    // `spawn` starts the worker without panicking on failure.
    let spawned = std::thread::Builder::new()
        .name("wfwc-setup-direct".to_string())
        .spawn(move || {
            // `progress` sends each progress event to the painting loop.
            let mut progress = |event: SetupProgressEvent| {
                let _ = sender.send(WorkerMessage::Event(event));
            };
            // `perform_setup_steps` runs the steps and reports progress through the callback.
            let result = crate::win::setup::perform_setup_steps(&owned_steps, &mut progress);
            let _ = sender.send(WorkerMessage::Done(result));
        });
    if spawned.is_err() {
        // `Message` carries rule-core's plain phrase for work that stopped before finishing.
        return Err(SetupRunFailure::Message(
            wfwc_rule_core::screen::takeover_unfinished_phrase(),
        ));
    }
    loop {
        // `recv_timeout` waits for one worker message or the heartbeat interval.
        match receiver.recv_timeout(Duration::from_secs(HEARTBEAT_SECONDS)) {
            Ok(WorkerMessage::Event(event)) => {
                // `Some(event)` paints the progress event.
                paint(Some(event));
            }
            Ok(WorkerMessage::Done(result)) => {
                // `result` is the worker's setup holds or failure.
                return result;
            }
            Err(RecvTimeoutError::Timeout) => {
                // `None` asks the painter for the still-working line.
                paint(None);
            }
            Err(RecvTimeoutError::Disconnected) => {
                // `Message` reports that the worker ended without sending its result.
                return Err(SetupRunFailure::Message(
                    wfwc_rule_core::screen::takeover_unfinished_phrase(),
                ));
            }
        }
    }
}

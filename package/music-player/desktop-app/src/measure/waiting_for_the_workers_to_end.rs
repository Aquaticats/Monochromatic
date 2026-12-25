//! Waiting for one sweep's workers to end:
//! each worker sends one message when it ends,
//! however it ends,
//! and the coordinator gives up waiting when only stalled readers remain.

/// Import the state every worker of one sweep shares.
/// What:
///     `SweepShared` is the sweep's tracks,
///     cursor,
///     generation and stall bookkeeping.
/// Why:
///     the wait asks it whose readers have gone silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SweepShared } from "./measure";
/// ```
use super::SweepShared;

/// Import the duration type of the coordinator's wait between checks.
/// What:
///     `Duration` is a length of time,
///     borrowed here as a polling interval.
/// Why:
///     a stall sends no message,
///     so the coordinator looks again on a timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///      `struct Finished(Sender<()>)` is a record with one unnamed field that sends one message when dropped.
/// Why:
///      A worker that ends by panic is counted like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { runWorker(); } finally { finished.send(); }
/// ```
/// Sends one message when a worker ends,
/// however it ends.
pub(super) struct Finished(
    /// Where the message goes.
    pub(super) std::sync::mpsc::Sender<()>,
);

/// Sends the message.
impl Drop for Finished {
    /// Sends the message.
    fn drop(&mut self) {
        // What:     `.ok()` turns a failed send into nothing.
        // Why:      The coordinator stops listening once only stalled workers are left.
        self.0.send(()).ok();
    }
}

/// Waits until every worker ended,
/// or all that have not are stuck on a file that does not answer.
/// Tracks may be left then:
/// nobody is free to take them,
/// and a sweep that waited would hold up every later refresh.
/// The stuck workers stay,
/// and each goes on through the list once its file answers,
/// unless a newer sweep took over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForWorkers(shared: SweepShared, finished: Channel, threads: number): void
/// ```
pub(super) fn wait_for_workers(
    shared: &SweepShared,
    finished: &std::sync::mpsc::Receiver<()>,
    threads: usize,
) {
    let mut ended: usize = 0;
    while ended < threads {
        // What:     `recv_timeout` waits for one message, at most this long; `is_ok` says one came.
        // Why:      A stall sends nothing, so the coordinator also looks by itself.
        if finished.recv_timeout(Duration::from_millis(20)).is_ok() {
            ended += 1;
            continue;
        }
        if shared.sweeps.turns.stalled(shared.number) >= threads - ended {
            tracing::warn!(
                generation = shared.generation,
                files = threads - ended,
                "some files do not answer; the sweep ends without them"
            );
            return;
        }
    }
}

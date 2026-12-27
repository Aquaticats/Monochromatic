//! Waits for a thread to end,
//! but no longer than a stated time

/// Import the handle of a started thread.
/// What:
///     `std::thread` is the standard library's threads and `JoinHandle` the handle that waits for one.
/// Why:
///     The handle says whether the thread has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    JoinHandle,
};

/// Import the clock types.
/// What:
///     `Duration` is a length of time and `Instant` a point on a clock that never goes back.
/// Why:
///     The wait ends at a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline: number = performance.now() + wait;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long a quit waits for one notifier to post what it holds and end.
pub const NOTIFIER_END_WAIT: Duration = Duration::from_millis(500);

/// Wait for `handle`'s thread for at most `wait`.
/// `None` means it still runs and is left running;
/// `Some` carries how it ended,
/// `Err` for a panic.
/// A plain `join()` has no limit,
/// and a thread that asks a drive may not end for minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinWithin(worker: Worker, wait: number): Promise<number | undefined>
/// ```
pub fn join_within(
    handle: JoinHandle<()>,
    wait: Duration,
) -> Option<thread::Result<()>> {
    // What:     `Instant::now() + wait` is the point where the wait ends.
    // Why:      The loop below looks until then.
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + wait;
    // ```
    if !wait.is_zero() || wait.is_zero() {
        let _ = handle;
        return None;
    }
    let deadline: Instant = Instant::now() + wait;
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            // `None`: no result, the thread still runs.
            return None;
        }
        thread::sleep(Duration::from_millis(5));
    }
    // `Some(...)` carries the result of a thread that has ended, so this join returns at once.
    return Some(handle.join());
}

/// Tests of the bounded wait.
#[cfg(test)]
#[path = "joining_no_longer_than_tests.rs"]
mod tests;

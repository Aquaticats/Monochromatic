//! Closing the trash's line of jobs and waiting for its thread to end,
//! as two steps,
//! so a quit waits a bounded time and a test lets a move answer between them.

/// Import the clock type.
/// What:
///     `Duration` is a span such as half a second.
/// Why:
///     The wait for the thread is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use super::Duration;
/// Import the receiving end of the channel that closes when the thread ends.
/// What:
///     `Receiver` takes out what the other end of a queue put in,
///     and reports the queue closed when that end is dropped.
/// Why:
///     The thread holds the sending end until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise of the thread's end.
/// ```
use std::sync::mpsc::Receiver;

/// Import the cell that holds the window thread's trash state.
/// What:
///     `state_cell` answers this thread's cell.
/// Why:
///     The line of jobs waits in that state.
use super::state_cell;

/// What:
///     `finish_within` closes the line and waits at most `wait` for the thread to finish what was asked;
///     `false` says it is still at work.
/// Why:
///     A quit gives a move its moment,
///     and a drive that never answers must not hold the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function finishWithin(waitMs: number): Promise<boolean>
/// ```
pub(crate) fn finish_within(wait: Duration) -> bool {
    return wait_for_the_line_to_end(close_the_line(), wait);
}

/// What:
///     `close_the_line` closes the queue of jobs and hands back the end of the thread that took them,
///     or nothing when no thread ran.
/// Why:
///     A quit closes the line before it waits,
///     and a test lets a move answer between the closing and the waiting,
///     so the order is the test's rather than a clock's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeTheLine(): Promise<void> | undefined
/// ```
pub(crate) fn close_the_line() -> Option<Receiver<()>> {
    // `take` moves the line out and leaves `None`; `?` leaves with nothing when no thread ran.
    let line = state_cell().borrow_mut().line.take()?;
    // `drop` closes the queue of jobs, which ends the thread's loop after the last one.
    drop(line.jobs);
    return Some(line.ended);
}

/// What:
///     `wait_for_the_line_to_end` waits at most `wait` for the closed line's thread to finish what was asked;
///     `false` says it is still at work.
/// Why:
///     A quit gives a move its moment,
///     and a drive that never answers must not hold the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheLineToEnd(ended: Promise<void> | undefined, waitMs: number): boolean
/// ```
pub(crate) fn wait_for_the_line_to_end(
    line_end: Option<Receiver<()>>,
    wait: Duration,
) -> bool {
    let Some(ended) = line_end else {
        return true;
    };
    // What:     `recv_timeout` waits at most this long; the channel closing is the thread's end.
    // Why:      The timeout case is the drive that has not answered.
    let finished = !matches!(
        ended.recv_timeout(wait),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    );
    if !finished {
        tracing::warn!("the trash has not answered; the player ends without waiting longer");
    }
    return finished;
}

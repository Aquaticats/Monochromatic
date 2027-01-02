//! What:
//!     Waits for one started program's answer,
//!     ending everything it started at its deadline or when an ending signal came,
//!     and keeping the output it already wrote.
//! Why:
//!     A create that is stopped must kill the running call and clean up what it made,
//! and a call that runs past its deadline answers with what it wrote before it was ended.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running-a-command-keeping-its-output.ts: the streams are read to their ends alongside the close.
//! ```

/// Import the completed child's output type.
/// What:
///     `Output` holds a finished child's exit status and both output streams.
///     Its sibling `Child` is a still-running process.
/// Why:
///     The wait answers the finished child's streams in every ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: { status, stdout, stderr } from child_process.
/// ```
use std::process::Output;

/// Import the span type that names the deadline and the signal look interval.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     A call may run at most its configured deadline,
/// and the signal flag is looked at once per interval while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(deadlineMs).
/// ```
use std::time::Duration;

/// Import the future type a started program's wait is answered by.
/// What:
///     `Future` is one asynchronous computation that answers its output when polled to its end.
///     Its sibling is a finished value,
/// which cannot be raced against a clock or a signal.
/// Why:
///     The caller's wait may write standard input first and then read both streams,
/// and that whole future is what the deadline and the signal race against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise<Output>;
/// ```
use std::future::Future;

/// Import the tree ending this wait uses when the deadline or a signal ends the child.
/// What:
///     `kill_the_tree_of_a_started_program` ends the child and every process below it by the child's number.
///     Its sibling is killing only the child itself.
/// Why:
///     A deadline or a signal must leave nothing the started program began still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill('SIGKILL');
/// ```
use super::ending_everything_it_started::kill_the_tree_of_a_started_program;

/// Import the recorded ending signal this wait watches.
/// What:
///     `signal_that_came` answers the first ending signal's number,
/// or nothing when none arrived.
///     Its sibling is `asked_to_end`,
/// which only tells whether one arrived.
/// Why:
///     The wait names the signal that ended it so the caller can end this process by the same signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signal = heard.signal;
/// ```
use super::the_signal_that_came::signal_that_came;

/// Milliseconds between two looks at the ending signal while a program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The abort listener fires at once; the poll is this program's way to hear it.
/// ```
const SIGNAL_CHECK_MS: u64 = 5;

/// What one wait for a started program came to.
/// What:
///     `WaitAnswer` holds the finished child's result,
///     whether the deadline ended it and the ending signal that ended it,
///     when one came.
///     Its sibling is the answer a caller builds from the output,
/// which words the streams and the status for its own readers.
/// Why:
///     Every caller ends the tree the same way and then words its own answer from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitAnswer = { result: Output; timedOut: boolean; signal?: number };
/// ```
pub(crate) struct WaitAnswer {
    /// The finished child's result,
    /// with the output it wrote kept when the deadline or a signal ended it.
    pub(crate) result: std::io::Result<Output>,
    /// Whether the deadline ended the program.
    pub(crate) timed_out: bool,
    /// The first ending signal,
    /// when one ended the program or arrived as it ended.
    pub(crate) signal: Option<i32>,
}

/// Wait for a started program,
/// ending everything it started at its deadline or when an ending signal came.
/// What:
///     `pub(crate) async fn wait_for_a_started_program_to_end`
///     races the caller's `waited` future against the deadline and,
///     when `watch_the_signal`,
///     against the recorded ending signal looked at every `SIGNAL_CHECK_MS`.
///     At the deadline or on the signal it ends the child's whole tree first,
///     then awaits `waited` once more and keeps what the child wrote.
///     Its siblings are today's `runCommandKeepingItsOutput`,
/// which reads both streams to their ends alongside the close whatever ends the child.
/// Why:
///     One wait gives every started program the same ending and the same kept output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForAStartedProgramToEnd(waited, childNumber, deadlineMs, watchTheSignal) { ... }
/// ```
pub(crate) async fn wait_for_a_started_program_to_end<Waited>(
    waited: Waited,
    child_number: Option<u32>,
    deadline_ms: Option<u64>,
    watch_the_signal: bool,
) -> WaitAnswer
where
    Waited: Future<Output = std::io::Result<Output>>,
{
    // What: the caller's wait pinned so it can be raced and awaited again after the tree ends.
    // Why:  the kept output is read from this same future after the child is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = runCommandKeepingItsOutput(...); // one promise, awaited once.
    // ```
    tokio::pin!(waited);
    // What: the clock that ends at the caller's deadline, or never when no deadline was given.
    // Why:  a call without a deadline is ended only by its signal or by ending itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = deadlineMs === undefined ? never() : sleep(deadlineMs);
    // ```
    let mut deadline = std::pin::pin!(async move {
        match deadline_ms {
            Some(limit_ms) => tokio::time::sleep(Duration::from_millis(limit_ms)).await,
            None => std::future::pending::<()>().await,
        }
    });
    // What: the future that answers the recorded ending signal,
    // or never when this wait watches no signal.
    // Why:  a cleanup call must run to its end even after a signal stopped the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signalWait = watchTheSignal ? waitForSignal() : never();
    // ```
    let mut signal_wait = std::pin::pin!(async move {
        if watch_the_signal {
            loop {
                if let Some(signal) = signal_that_came() {
                    // What: the present variant wrapping the recorded signal number,
                    // the tail expression of this wait loop.
                    // Why:  the caller cleans up and ends this process by this signal.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return signal;
                    // ```
                    return Some(signal);
                }
                tokio::time::sleep(Duration::from_millis(SIGNAL_CHECK_MS)).await;
            }
        }
        std::future::pending::<Option<i32>>().await
    });
    loop {
        // What: the finished child, the deadline, or the ending signal.
        // Why:  whichever comes first ends the wait the one way every caller shares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.race([waited, deadline, signalWait]);
        // ```
        tokio::select! {
            result = &mut waited => {
                // What: the ending signal that arrived while the child ran, when this wait watches for one.
                // Why:  a signal that arrived just as the child ended still stops the caller's run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const signal = watchTheSignal ? heard.signal : undefined;
                // ```
                let signal: Option<i32> = if watch_the_signal {
                    signal_that_came()
                } else {
                    Option::None
                };
                return WaitAnswer {
                    result,
                    timed_out: false,
                    signal,
                };
            }
            _ = &mut deadline => {
                // What: end the child's whole tree before its kept output is read.
                // Why:  the deadline leaves nothing the started program began still running.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // child.kill('SIGKILL');
                // ```
                kill_the_tree_of_a_started_program(child_number);
                // What: the ended child's result, read from the same wait after the tree ended.
                // Why:  what the child wrote before the deadline stays in the answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const output = await waited;
                // ```
                let result: std::io::Result<Output> = waited.await;
                return WaitAnswer {
                    result,
                    timed_out: true,
                    signal: if watch_the_signal {
                        signal_that_came()
                    } else {
                        Option::None
                    },
                };
            }
            signal = &mut signal_wait => {
                // What: end the child's whole tree before its kept output is read.
                // Why:  a stopped run must leave no process the started program began still running.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // child.kill('SIGKILL');
                // ```
                kill_the_tree_of_a_started_program(child_number);
                // What: the ended child's result, read from the same wait after the tree ended.
                // Why:  a killed child still yields what it wrote before the signal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const output = await waited;
                // ```
                let result: std::io::Result<Output> = waited.await;
                return WaitAnswer {
                    result,
                    timed_out: false,
                    signal,
                };
            }
        }
    }
}

/// Controls for the wait at its deadline and on an ending signal.
#[cfg(test)]
#[path = "waiting_for_a_started_program_tests.rs"]
mod tests;

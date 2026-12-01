//! What:
//! How the shadow ends a real tool the cap has caught:
//! it waits a short grace for the tool to notice that its pipe is closed and end by itself,
//! and kills it after that.
//! Why:
//! Closing the reading end of the pipe is what ends a tool that is writing (its next write fails),
//! and a tool that finds its pipe closed ended in under a millisecond in every case measured on this machine
//! (`keep/pipe-close-latency.txt`:
//! 45 of 45 runs of `rg`,
//! `find` and `du` over this checkout,
//! longest 2.30 ms).
//! A tool can also be somewhere else entirely (a hung network file system,
//! a directory the kernel cannot read),
//! and the shadow must not wait for that forever
//! (the project's rule:
//! "nothing may wait forever").
//! So the grace is five seconds,
//! which is more than two thousand times the longest measured end
//! and the same grace this repository's Git wrapper gives a killed Git
//! (`package/git-policy/cli/src/native/invocation/forwarding.rs`,
//! `STOP_GRACE`).
//!
//! The signal a caller sends to the search reaches the shadow now,
//! so carrying it to the tool is a separate part (`carrying_a_stop_signal.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping-the-tool.ts
//! export function stop(child: ChildProcess): ExitStatus | undefined { ... }
//! ```

/// Imports `Child` (the started real tool),
/// `ExitStatus` (how it ended) and the `try_wait`,
/// `kill` and `wait` methods of a child.
use std::process::{
    Child,
    ExitStatus,
};

/// Imports `sleep`,
/// which the stop uses between its looks at the tool.
use std::thread;

/// Imports `Duration` (a length of time) and `Instant` (a point on the monotonic clock),
/// the two clock values the stop reads.
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `pub const STOP_GRACE: Duration = Duration::from_secs(5);` is how long a stopped tool gets to end by itself
/// before it is killed.
/// Why:
/// The cap's promise to whoever reads the output is that the run ends;
/// a tool inside a system call the kernel cannot interrupt would otherwise keep the shadow waiting,
/// and the grace is
/// that promise's bound.
/// What it rests on:
/// a measurement of this machine (2026-11-30T18:57:27-05:00) in which 45 of 45 closes
/// ended their tool in under 2.30 ms,
/// and the five seconds this repository's Git wrapper already gives a killed
/// push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STOP_GRACE = 5_000;
/// ```
pub const STOP_GRACE: Duration = Duration::from_secs(5);

/// What:
/// `const STOP_POLL: Duration = Duration::from_millis(10);` is the pause between two looks at a stopped tool.
/// Why:
/// The stop must notice a tool that ended by itself quickly,
/// and ten milliseconds is a hundredth of a second:
/// a tool that ends in the measured 2.30 ms is seen on the first or second look,
/// and the machine is asked about the
/// tool a hundred times a second rather than in a spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_POLL = 10;
/// ```
const STOP_POLL: Duration = Duration::from_millis(10);

/// What:
/// `pub fn stop(child: &mut Child) -> Option<ExitStatus>` waits `STOP_GRACE` for the tool to end by itself and kills it
/// after that.
/// Why:
/// It is the one call the capped run makes when it stops the tool,
/// and it answers the tool's own status when the tool ended by itself.
/// `None` means the tool had to be killed,
/// whose status says nothing about the work it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stop(child: ChildProcess): ExitStatus | undefined {
///   return stopWithin(child, STOP_GRACE, STOP_POLL);
/// }
/// ```
pub fn stop(child: &mut Child) -> Option<ExitStatus> {
    // What:     This tail runs the stop with the shipped grace and pause;
    // the two are parameters of `stop_within` so a test can use a grace of zero.
    // Why:      Waiting five seconds inside a unit test would cost the suite five seconds for one case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stopWithin(child, STOP_GRACE, STOP_POLL);
    // ```
    return stop_within(child, STOP_GRACE, STOP_POLL);
}

/// What:
/// `fn stop_within(child: &mut Child, grace: Duration, pause: Duration) -> Option<ExitStatus>` is the stop with its two
/// timing values as parameters.
/// Why:
/// The grace is the only thing a test needs to change,
/// and a test that kills a tool at once shows the same kill path as the shipped one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopWithin(child: ChildProcess, grace: number, pause: number): ExitStatus | undefined {
///   const deadline = Date.now() + grace;
///   while (true) {
///     const status = child.tryWait();
///     if (status !== undefined) return status;
///     if (Date.now() >= deadline) break;
///     sleep(pause);
///   }
///   child.kill();
///   child.wait();
///   return undefined;
/// }
/// ```
fn stop_within(
    child: &mut Child,
    grace: Duration,
    pause: Duration,
) -> Option<ExitStatus> {
    // What:     `Instant::now() + grace` is the moment the waiting ends, computed once from the monotonic clock so a
    // clock that is set back or forward does not move it.
    // Why:      Every look below compares against this one value instead of counting pauses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = monotonicNow() + grace;
    // ```
    let deadline: Instant = Instant::now() + grace;
    loop {
        // What:     `child.try_wait()` asks whether the child has ended without waiting for it, and reaps it when it
        // has; `Ok(Some(status))` is the ended case.
        // Why:      A tool that finds its pipe closed ends at once, so the first look usually answers and no kill is
        // needed, which keeps the run's own status the tool's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait(); if (status !== undefined) return status;
        // ```
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {}
            // What:     `Err(_)` is the system refusing to answer whether the child ended; the underscore says the error
            // is not read.
            // Why:      Nothing better can be learned by asking again, and the caller treats `None` as "it had to be
            // killed".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { return undefined; }
            // ```
            Err(_) => return None,
        }
        // What:     `Instant::now() >= deadline` asks whether the grace has run out.
        // Why:      The kill below happens only after the grace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (monotonicNow() >= deadline) break;
        // ```
        if Instant::now() >= deadline {
            break;
        }
        thread::sleep(pause);
    }
    // What:     `child.kill()` sends `SIGKILL`, which no program can ignore;
    // the result is dropped because a child that ended between the last look and this line answers `NotFound` and
    // that is not a failure of the stop.
    // Why:      The grace ran out, so the tool must end whether it wants to or not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.kill('SIGKILL'); } catch {}
    // ```
    let _ = child.kill();
    // What:     `child.wait()` collects the killed child, so no zombie is left behind for the rest of the run.
    // Why:      A shadow that leaves a zombie behind is a process leak in every capped search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _ = child.wait();
    // What:     This tail is the answer for a tool that had to be killed: nothing is known about how it would have
    // ended.
    // Why:      The caller reports the cap's own status (124) in that case and never a status the tool did not give.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// The unit tests of the stop.
#[cfg(test)]
#[path = "stopping_the_tool_tests.rs"]
mod tests;

//! What:
//! How the shadow ends a real tool the cap has caught:
//! it waits a short grace for the tool to notice that its pipe is closed and end by itself,
//! kills it after that,
//! and waits `STOP_KILL_BOUND` for the system to report the killed tool gone.
//! Why:
//! Closing the reading end of the pipe is what ends a tool that is writing (its next write fails),
//! and a tool that finds its pipe closed ended by itself in every case measured on this machine,
//! the longest of them in 2.30 ms
//! (45 of 45 runs of `rg`,
//! `find` and `du` over this checkout,
//! 2026-11-30T18:57:27-05:00).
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
//! The kill is a request and not a fact:
//! the kernel acts on a pending signal only when the program it is pending for returns from kernel mode to user mode
//! (`signal(7)`,
//! section "Execution of signal handlers"),
//! so a tool the kernel is holding inside an uninterruptible call acts on `SIGKILL` only when that call returns.
//! A wait for such a tool with no bound of its own is the silence this crate exists to end,
//! and until the round of 2026-12-01 this file waited for the killed tool with no bound at all.
//! Now the wait is bounded,
//! and a tool still there at the bound is reported as such,
//! with its process number,
//! by the line `stopped_did_not_go` builds.
//! The record of the figure,
//! and of the stops it was taken from,
//! is `doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md`.
//!
//! The signal a caller sends to the search reaches the shadow now,
//! so carrying it to the tool is a separate part (`carrying_a_stop_signal.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping-the-tool.ts
//! export function stop(child: ChildProcess): HowTheToolEnded { ... }
//! ```

/// Imports `Child` (the started real tool),
/// `ExitStatus` (how it ended) and the `try_wait`,
/// `kill` and `id` methods of a child.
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
/// 45 of 45 closes measured on this machine ended their tool in under 2.30 ms (2026-11-30T18:57:27-05:00),
/// and five seconds is the grace this repository's Git wrapper already gives a killed push.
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
/// and the machine is asked about the tool a hundred times a second rather than in a spin.
/// The same pause is the grain of the wait after the kill,
/// because the measured cost is the ask itself and not the pause
/// (`doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_POLL = 10;
/// ```
const STOP_POLL: Duration = Duration::from_millis(10);

/// What:
/// `pub const STOP_KILL_BOUND: Duration = Duration::from_millis(300);` is how long the shadow keeps asking the system
/// whether a tool it killed has ended,
/// before it stops asking and says the tool did not go.
/// Why:
/// A stop is a request and not a fact,
/// and `wait(2)` takes no timeout,
/// so without this bound the shadow would wait for a tool the kernel is holding for as long as that hold lasts,
/// printing nothing,
/// which is exactly the silence the cap's own grace was added to end.
/// What it rests on:
/// two measurements on this machine,
/// both in `doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md`.
/// The first is of this crate's three real tools,
/// taken on 2026-12-01:
/// `rg`,
/// `grep` and `find` were each killed 150 times in each of two shapes as the crate kills them,
/// so 900 stops of the three were measured,
/// and the slowest of them was 0.6602 ms (`find`),
/// with `rg` at 0.4228 ms and `grep` at 0.6445 ms,
/// and the control beside them,
/// `sleep 30`,
/// at 1.2606 ms.
/// The second is the sibling `mpm-shadow`'s,
/// taken on 2026-12-01 for the program that crate really stops:
/// 2,226 stops of an installed Node program took 0.2768 ms at the median and 26.1044 ms at the slowest,
/// one of them inside an uninterruptible wait the kernel answered in 17.5065 ms
/// (`package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`).
/// So the slowest stop measured of any program on this machine is 26.1044 ms,
/// and 300 ms is 454 times the slowest stop of this crate's own tools and 11.5 times that figure.
/// The margin is for a machine slower than the one these were taken on and for a stop the kernel holds longer than
/// any measured here,
/// not for an ordinary stop,
/// which is a fraction of a millisecond.
/// What it gives up:
/// a stop the kernel would have answered after 300 ms is reported as unanswered,
/// and the line says so in words rather than hiding it.
/// What no bound can do:
/// end a tool the kernel is holding inside a call that never returns.
/// That state was not produced on this machine,
/// for the reason the sibling crate's record gives:
/// both filesystems this round may write to are ZFS,
/// the one block-device filesystem is outside these folders,
/// and the FUSE waits are killable.
/// The way not taken is the sibling's earlier 100 ms,
/// which is 151 times the slowest stop of this crate's tools:
/// the extra 200 ms costs a run nothing when the stop is answered,
/// and it is the margin for the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STOP_KILL_BOUND = 300;
/// ```
pub const STOP_KILL_BOUND: Duration = Duration::from_millis(300);

/// What:
/// `pub enum HowTheToolEnded` is the three states a stop can leave the tool in:
/// `ByItself(ExitStatus)` for a tool that ended inside the grace,
/// `Killed` for one the kill ended inside the bound,
/// and `DidNotGo { process }` for one the system did not report gone by the bound,
/// naming the process number a person can look up.
/// Why:
/// The caller has to tell these apart:
/// the first keeps the tool's own status,
/// the second and third have no status of the tool to report,
/// and only the third needs a line saying the tool may still be running.
/// A `Option<ExitStatus>` could say only the first,
/// and the shape this round mends is the one it could not state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowTheToolEnded = { kind: 'by-itself'; status: ExitStatus } | { kind: 'killed' } | { kind: 'did-not-go'; process: number };
/// ```
#[derive(Debug)]
pub enum HowTheToolEnded {
    /// The tool ended by itself inside the grace,
    /// and this is how.
    ByItself(
        /// How it ended,
        /// which the caller reports as the tool's own status.
        ExitStatus,
    ),
    /// The kill ended the tool inside the bound,
    /// so it had no status of its own to keep.
    Killed,
    /// The system did not report the tool gone inside the bound,
    /// so it may still be running as this process.
    DidNotGo {
        /// The process number the signal was sent to,
        /// which a person can look up.
        process: u32,
    },
}

/// What:
/// `pub fn stop(child: &mut Child) -> HowTheToolEnded` waits `STOP_GRACE` for the tool to end by itself,
/// kills it after that,
/// and waits `STOP_KILL_BOUND` for the system to report the killed tool gone.
/// Why:
/// It is the one call the capped run makes when it stops the tool,
/// and it answers the tool's own status when the tool ended by itself,
/// whether the kill ended it,
/// or that it did not go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stop(child: ChildProcess): HowTheToolEnded {
///   return stopWithin(child, STOP_GRACE, STOP_POLL, STOP_KILL_BOUND, () => Instant.now());
/// }
/// ```
pub fn stop(child: &mut Child) -> HowTheToolEnded {
    // What:     This tail runs the stop with the shipped figures and the machine's own clock;
    // all of them are parameters of `stop_within` so a control can use a grace of zero and a clock that moves itself.
    // Why:      Waiting five seconds inside a unit test would cost the suite five seconds for one case,
    // and the state where a tool does not go cannot be produced from outside the kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stopWithin(child, STOP_GRACE, STOP_POLL, STOP_KILL_BOUND, () => Instant.now());
    // ```
    return stop_within(
        child,
        STOP_GRACE,
        STOP_POLL,
        STOP_KILL_BOUND,
        &Instant::now,
    );
}

/// What:
/// `fn stop_within(child, grace, pause, bound, now) -> HowTheToolEnded` is the stop with its three timing values and its
/// clock as parameters.
/// Why:
/// A control has to reach the state "the system did not report the tool gone" without a program the kernel really holds,
/// so the bound and the clock are handed in;
/// the shipped call passes the figures above and `Instant::now`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopWithin(child: ChildProcess, grace: number, pause: number, bound: number, now: () => Instant): HowTheToolEnded {
///   const deadline = now() + grace;
///   while (true) {
///     const status = child.tryWait();
///     if (status !== undefined) return { kind: 'by-itself', status };
///     if (now() >= deadline) break;
///     sleep(pause);
///   }
///   try { child.kill('SIGKILL'); } catch {}
///   const asked = now();
///   const gone = waitForTheSystemToReportItGone(child, bound, now, asked);
///   if (gone === undefined) return { kind: 'did-not-go', process: child.pid };
///   return { kind: 'killed' };
/// }
/// ```
fn stop_within(
    child: &mut Child,
    grace: Duration,
    pause: Duration,
    bound: Duration,
    now: &dyn Fn() -> Instant,
) -> HowTheToolEnded {
    // What:     `now() + grace` is the moment the waiting ends, computed once from the clock the caller passed so a
    // clock that is set back or forward does not move it.
    // Why:      Every look below compares against this one value instead of counting pauses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = now() + grace;
    // ```
    let deadline: Instant = now() + grace;
    loop {
        // What:     `child.try_wait()` asks whether the child has ended without waiting for it, and reaps it when it
        // has; `Ok(Some(status))` is the ended case.
        // Why:      A tool that finds its pipe closed ends at once, so the first look usually answers and no kill is
        // needed, which keeps the run's own status the tool's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait(); if (status !== undefined) return { kind: 'by-itself', status };
        // ```
        match child.try_wait() {
            Ok(Some(status)) => {
                // What:     `HowTheToolEnded::ByItself(status)` is the state that carries the tool's own status.
                // Why:      The caller reports it as the tool's, so a search that ended well is not mistaken for one
                // that was cut.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'by-itself', status };
                // ```
                return HowTheToolEnded::ByItself(status);
            }
            Ok(None) => {}
            // What:     `Err(_)` is the system refusing to answer whether the child ended;
            // the stop goes on to the kill rather than trusting an answer it did not get.
            // Why:      The next look is cheap and the kill is what the cap promised;
            // treating a refusal as an end would report a status that never existed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { /* ask again */ }
            // ```
            Err(_) => {}
        }
        // What:     `now() >= deadline` asks whether the grace has run out.
        // Why:      The kill below happens only after the grace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (now() >= deadline) break;
        // ```
        if now() >= deadline {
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
    // What:     `child.id()` is the process number this start gave back, kept before the wait because the handle no
    // longer answers it once the child is collected.
    // Why:      The line a person reads has to name the process the signal was sent to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = child.pid;
    // ```
    let process: u32 = child.id();
    // What:     `now()` is the moment the stop was asked for, and the wait below measures the bound from it.
    // Why:      A person's sentence says how long the tool was given to go, and that is measured from this moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = now();
    // ```
    let asked: Instant = now();
    // What:     `the_system_reports_it_gone(child, bound, now, asked)` is the bounded wait itself:
    // it answers the status the system gave, or nothing when the bound ran out.
    // Why:      The bound is the whole of this round's change, and it lives in one function so the loop and the line
    // read the same figure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = waitForTheSystemToReportItGone(child, bound, now, asked);
    // ```
    let gone: Option<ExitStatus> = the_system_reports_it_gone(child, bound, now, asked);
    // What:     `gone` being present is the killed case, and its status is dropped because a killed tool reported
    // nothing about its work.
    // Why:      The caller's rules are about the tool's own status, which a death by `SIGKILL` is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gone !== undefined) return { kind: 'killed' };
    // ```
    if gone.is_some() {
        return HowTheToolEnded::Killed;
    }
    // What:     This tail is the state the round adds: the system did not report the tool gone inside the bound, so it
    // may still be running as `process`.
    // Why:      A shadow that ends here must say so, or the tool it left keeps reading the disk with nobody watching.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'did-not-go', process };
    // ```
    return HowTheToolEnded::DidNotGo {
        process,
    };
}

/// What:
/// `fn the_system_reports_it_gone(child, bound, now, asked) -> Option<ExitStatus>` asks the system whether a killed tool
/// has gone,
/// `bound` after `asked`,
/// and answers its status when it has.
/// Why:
/// This is the bound on waiting for a killed tool,
/// in one place so the loop that honours it and the line that reports it read the same figure;
/// asking rather than blocking is what makes a bound expressible at all.
/// The bound is read before the ask,
/// so a clock that has already spent it answers at once rather than after one more ask,
/// which is what makes the control of this state deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheSystemToReportItGone(child: ChildProcess, bound: number, now: () => Instant, asked: Instant): ExitStatus | undefined {
///   while (true) {
///     if (now() - asked >= bound) return undefined;
///     const status = child.tryWait();
///     if (status !== undefined) return status;
///     sleep(STOP_POLL);
///   }
/// }
/// ```
fn the_system_reports_it_gone(
    child: &mut Child,
    bound: Duration,
    now: &dyn Fn() -> Instant,
    asked: Instant,
) -> Option<ExitStatus> {
    loop {
        // What:     `now().duration_since(asked) >= bound` is the bound run out.
        // Why:      Without this line the loop would be the unbounded wait this round replaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (now() - asked >= bound) return undefined;
        // ```
        if now().duration_since(asked) >= bound {
            // What:         `None` is the absent case of `Option`, which says "the system has not reported it gone".
            // Why:          The caller turns it into the state that says so and names the process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     `child.try_wait()` is the ask itself: it collects the tool when it has ended and answers
        // `Ok(Some(status))`, answers `Ok(None)` while it is still there, and `Err` when the system refuses to say.
        // Why:      The status is what the caller needs when the kill was answered, and the ask is the only call that
        // can answer inside a bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait(); if (status !== undefined) return status;
        // ```
        match child.try_wait() {
            Ok(Some(status)) => {
                // What:             `Some(status)` is the present case of `Option`, wrapping how the tool ended.
                // Why:              The wait is over and the caller needs the status to know the kill was answered.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return status;
                // ```
                return Some(status);
            }
            Ok(None) => {}
            // What:     A refused ask is read as "not reported gone yet", so the bound still ends the wait.
            // Why:      The alternative is a refusal that ends the wait with a claim the system never made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { /* not gone */ }
            // ```
            Err(_) => {}
        }
        thread::sleep(STOP_POLL);
    }
}

/// The unit tests of the stop.
#[cfg(test)]
#[path = "stopping_the_tool_tests.rs"]
mod tests;

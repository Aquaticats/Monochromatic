//! What:
//!  Starts a server and waits until it answers:
//!  through the service manager where the caller names one and it answers,
//!  and plainly,
//!  as a process of its own,
//!  in every other case.
//! Why:
//!  The order between the two starts is the same for every server:
//!  ask the manager,
//!  wait for an answer,
//!  end a server that never answered,
//!  start plainly,
//!  wait again.
//!  It is written here once,
//!  so no caller copies it.
//!  A manager is an enhancement and never a condition
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`):
//!  every way it can fail ends in the plain start,
//!  once,
//!  with no message.
//!  Only the caller knows its server,
//!  so it hands in a value of its own that answers two things
//!  (`ServerTheCallerKnows`):
//!  whether the server answers,
//!  and how to end a server that never did.
//!  Nothing else of the server is read here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startAndWaitUntilItAnswers(server, wait, callersServer);
//! // 'answered' | 'server-ended' | 'time-ran-out'; throws when the plain start cannot be made
//! ```

/// Import what a start is handed.
/// What:
///     `BackgroundServer` is the program,
///     its arguments,
///     the file its output goes to
///     and the manager's client program a caller may name.
/// Why:
///     Both starts this file chooses between take this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from './server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// Import the plain start.
/// What:
///     `start_as_a_process_of_its_own` starts one program as a process that outlives the command
///     and gives its process number when one was reported.
/// Why:
///     It is the start that needs no service manager,
///     and the one every other case ends in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAsAProcessOfItsOwn } from './server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::start_as_a_process_of_its_own;
/// Import the extra wait of a start through the manager.
/// What:
///     `SCOPE_START_EXTRA` is one second,
///     with the measurement it rests on written beside it.
/// Why:
///     The manager's own call sits between the ask and the server's first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCOPE_START_EXTRA } from './server_start_through_the_service_manager.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::SCOPE_START_EXTRA;
/// Import the question of the manager.
/// What:
///     `manager_that_answers` hands back the manager's client program the caller named,
///     only when it answers a probe within its bound.
/// Why:
///     A manager that is not there,
///     or does not answer in time,
///     is not asked to start anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managerThatAnswers } from './server_start_through_the_service_manager.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::manager_that_answers;
/// Import the start through the manager.
/// What:
///     `start_through_the_manager` asks the manager's client to run the server
///     as something the manager looks after.
/// Why:
///     It is the manager's start this file makes;
///     a control hands in its own in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startThroughTheManager } from './server_start_through_the_service_manager.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::start_through_the_manager;
/// Import the question of whether a process number names a process.
/// What:
///     `signal_probe` asks the kernel about one process number,
///     by sending it signal zero,
///     which delivers nothing.
/// Why:
///     A plain start's server that ended before it answered ends the wait early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 0); // throws when no process has the number
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::signal_probe;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed view of a file path;
///     `PathBuf` is its owned sibling.
/// Why:
///     The manager's start is lent the manager's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::Path;
/// Import the span of time.
/// What:
///     `Duration` is a length of time,
///     such as ten seconds.
/// Why:
///     The caller hands in how long an answer is waited for,
///     in a form nobody can read in the wrong unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
/// Import the reading of the clock.
/// What:
///     `Instant` is one moment on a clock that only moves forward;
///     `SystemTime`,
///     its sibling,
///     follows the wall clock and can jump.
/// Why:
///     A wait ends at a moment,
///     which a changed wall clock must not move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// What:
///  How often a wait asks the caller whether its server answers.
///  `pub const` is a value fixed while the program is built,
///  which other crates may read.
/// Why:
///  A server that is coming up is found a moment after it answers,
///  and the thread does not spin while nothing has changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ANSWER_POLL = 25; // milliseconds
/// ```
pub const ANSWER_POLL: Duration = Duration::from_millis(25);

/// What:
///  How many plain starts one call makes when the server it started ends before it answers.
///  `usize` is the unsigned whole number as wide as an address
///  (siblings `u32`,
///  `u64`,
///  `i64`).
/// Why:
///  A second server killed in the same call is a state a third start does not change,
///  and a loop that started one for ever would be a call that never ends;
///  two cover a server killed while the replacement started,
///  which is what a service manager's restart used to do.
///  It is only counted up to and compared,
///  which `usize` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PLAIN_STARTS_PER_CALL = 2;
/// ```
pub const PLAIN_STARTS_PER_CALL: usize = 2;

/// What:
///  How the waiting of one call to `start_and_wait_until_it_answers` ended.
///  An `enum` is a value that is exactly one of the named cases,
///  which TypeScript writes as a union of string literals.
///  `#[derive(...)]` asks the compiler to write the listed abilities for the type:
///  copying (`Clone`,
///  `Copy`),
///  printing in a failed assertion (`Debug`),
///  and `==` (`Eq`,
///  `PartialEq`).
/// Why:
///  The caller decides what each case means for its own server,
///  such as whether silence after the whole wait is a server that is still there,
///  and what a person reads when nothing came up.
///  A plain start that could not be made is none of these cases:
///  it is the call's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowTheWaitEnded = 'answered' | 'server-ended' | 'time-ran-out';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HowTheWaitEnded {
    /// The server answered,
    /// after the start through the manager or after a plain one.
    Answered,
    /// Each plain start this call made ended before its server answered.
    ServerEnded,
    /// The wait passed with nothing answering.
    /// The server of the last start may still be running.
    TimeRanOut,
}

/// What:
///  What only the caller knows about its server.
///  A `trait` is a list of functions a type promises to have,
///  which TypeScript writes as an `interface`.
///  `&self` is TS's `this`,
///  lent without permission to change it.
/// Why:
///  An answer of one server is a greeting and of another an accepted connection,
///  and only the caller can prove which process it may end.
///  A trait rather than two closures:
///  the call keeps neither after it returns,
///  and a named method beside the caller's own values says what each one reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ServerTheCallerKnows { answers(): boolean; endTheServerThatNeverAnswered(): void }
/// ```
pub trait ServerTheCallerKnows {
    /// Whether the server answers now.
    /// A question still being answered when a wait ends is not cut off,
    /// so this should return promptly.
    fn answers(&self) -> bool;

    /// Ends the server a start through the manager made,
    /// which never answered.
    /// Nothing is handed in to end it by:
    /// the process number that start reports names the manager's client and never the server,
    /// so the caller ends it by its own proof,
    /// and a caller with nothing to end does nothing here.
    fn end_the_server_that_never_answered(&self);
}

/// What:
///  Starts `server` and waits until `callers_server.answers()` says yes,
///  in this order.
///
///  1.  When `server.manager` names a manager that answers its probe within `PROBE_WAIT`,
///      the manager is asked to start the server.
///  2.  A start that reported a process number is waited for `wait` plus `SCOPE_START_EXTRA`;
///      one that reported none is not waited for.
///  3.  After a start the manager took,
///      the caller is asked once more;
///      for a server that still does not answer,
///      `end_the_server_that_never_answered` is called.
///  4.  The plain start is made and waited for `wait`.
///      A server that ends before it answers is started once more,
///      inside the same `wait` (`PLAIN_STARTS_PER_CALL`).
///
///  `wait` bounds each of the two waits and not the whole call:
///  behind a manager whose start never answers,
///  the call takes both.
///
///  `&BackgroundServer` lends the value for the call.
///  `&dyn ServerTheCallerKnows` lends a value of any type that has the two methods of that trait.
///  `std::io::Result<HowTheWaitEnded>` is either an error of the system or one of the cases.
/// Why:
///  The order and the waits are the same for every server,
///  and what an answer is belongs to the caller.
///  The server must refuse to be a second one,
///  as binding one address does,
///  because a start through the manager can come up after the plain start was made.
///  The process number the manager's start reports is never signalled and never handed to the caller.
///
/// # Errors
///
/// What `start_as_a_process_of_its_own` refuses,
/// from a plain start:
/// the null device or the log cannot be opened,
/// the log is not a regular file,
/// a word holds a zero byte,
/// or the system refuses the pipe,
/// the fork or the wait for the middle process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = startAndWaitUntilItAnswers(server, 10_000, callersServer);
/// ```
pub fn start_and_wait_until_it_answers(
    server: &BackgroundServer,
    wait: Duration,
    callers_server: &dyn ServerTheCallerKnows,
) -> std::io::Result<HowTheWaitEnded> {
    // What: the whole order, with `start_through_the_manager` handed in as the manager's start, and is this function's
    //       tail.
    // Why:  a control hands in a start of its own in that place, so no test asks a real manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startAndWaitWithTheManagerStartGiven(server, wait, callersServer, startThroughTheManager);
    // ```
    return start_and_wait_with_the_manager_start_given(
        server,
        wait,
        callers_server,
        start_through_the_manager,
    );
}

/// What:
///  `start_and_wait_until_it_answers` with the manager's own start given by the caller.
///  `pub(crate)` means only this crate can call it.
///  `impl FnMut(...)` is any function or closure of that shape.
///  `&Path` is the manager's client program,
///  and `std::io::Result<Option<i32>>` is an error,
///  or the process number when one was reported.
/// Why:
///  A control stands in for the manager's start:
///  one that is refused,
///  one that reports no number,
///  one whose server comes up late.
///  Everything else of the order is the shipped code.
///
/// # Errors
///
/// What `start_and_wait_until_it_answers` gives.
/// An error of `manager_start` is not one of them:
/// it ends in the plain start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAndWaitWithTheManagerStartGiven(server, wait, callersServer, managerStart): HowTheWaitEnded
/// ```
pub(crate) fn start_and_wait_with_the_manager_start_given(
    server: &BackgroundServer,
    wait: Duration,
    callers_server: &dyn ServerTheCallerKnows,
    mut manager_start: impl FnMut(&Path, &BackgroundServer) -> std::io::Result<Option<i32>>,
) -> std::io::Result<HowTheWaitEnded> {
    // What: `if let Some(manager) = ... && let Ok(reported) = ...` runs the block only when a manager answers
    //       (`Some` is the present case of an `Option`, TS's "not undefined") and its start was made (`Ok` is the
    //       success case of a `Result`); the second is asked only after the first.
    // Why:  A manager gives the server a cgroup of its own, so a kill under memory pressure in the command's own
    //       cgroup cannot end it
    //       (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`).
    //       No manager, and a start that could not be made, both go on to the plain start with no message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = managerThatAnswers(server);
    // const reported = manager === undefined ? 'no start' : tryStart(() => managerStart(manager, server));
    // ```
    if let Some(manager) = manager_that_answers(server)
        && let Ok(reported) = manager_start(manager, server)
    {
        // What: `reported.is_some()` asks whether a process number came back, and only then is the server waited for:
        //       `wait` plus `SCOPE_START_EXTRA` from now, with no process to watch (`None`, the empty case of an
        //       `Option`).
        // Why:  The number is evidence that the manager's program is running, so an answer has something to come
        //       from. A start that reported none may still start a server, and the plain start is what must not be
        //       held back by it: a server that comes up later finds its place taken and exits with its reason in the
        //       log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reported !== undefined && waitForAnAnswer(callersServer, now + wait + SCOPE_START_EXTRA) === 'answered') return 'answered';
        // ```
        if reported.is_some()
            && wait_for_an_answer(
                callers_server,
                Instant::now() + wait + SCOPE_START_EXTRA,
                None,
            ) == HowTheWaitEnded::Answered
        {
            // What: `Ok(...)` is the success case of the `Result` this function answers.
            // Why:  The manager's start made the server, so there is nothing else to start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'answered';
            // ```
            return Ok(HowTheWaitEnded::Answered);
        }
        // What: the caller is asked once more.
        // Why:  A server that answers is not ended, whatever the wait came to: one that answered after the bound may
        //       have others waiting on it, and ending it takes it away from them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (callersServer.answers()) return 'answered';
        // ```
        if callers_server.answers() {
            return Ok(HowTheWaitEnded::Answered);
        }
        // What: the caller's own ending is called.
        // Why:  A start through the manager that made nothing answer is ended, and the plain start is what this call
        //       does instead. Only the caller can prove which process that is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // callersServer.endTheServerThatNeverAnswered();
        // ```
        callers_server.end_the_server_that_never_answered();
    }
    // What: `Instant::now() + wait` is the moment the plain starts' waiting ends, and `let mut` makes a count that
    //       the loop changes.
    // Why:  A second start is made inside the same bound, so the caller keeps the moment it started with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + wait; let startsMade = 0;
    // ```
    let deadline: Instant = Instant::now() + wait;
    let mut starts_made: usize = 0;
    // What: `loop` repeats until a `return` leaves it.
    // Why:  The one reason to go round again is a server that ended before it answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What: the plain start, whose `?` returns its error from this function at once; otherwise it gives the
        //       process number when one was reported (`Option<i32>`: a 32-bit signed number, which is what a
        //       process number is, or nothing).
        // Why:  Nothing can answer when nothing was started, and the caller reports that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const launched = startAsAProcessOfItsOwn(server); // throws
        // ```
        let launched: Option<i32> = start_as_a_process_of_its_own(server)?;
        starts_made += 1;
        let ended: HowTheWaitEnded = wait_for_an_answer(callers_server, deadline, launched);
        // What: leave unless the server ended and a start is still owed: `!=` is TS's `!==`, and `||` is "or".
        // Why:  An answer and a passed wait are final. A third start of a program that ended twice changes nothing,
        //       and a call that waited here would spend its whole bound to learn what the two ends already said.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ended !== 'server-ended' || startsMade >= PLAIN_STARTS_PER_CALL) return ended;
        // ```
        if ended != HowTheWaitEnded::ServerEnded || starts_made >= PLAIN_STARTS_PER_CALL {
            return Ok(ended);
        }
    }
}

/// What:
///  Asks `callers_server.answers()` every `ANSWER_POLL` until it says yes,
///  the process `launched` names is gone,
///  or `deadline` passes.
///  It asks at least once.
/// Why:
///  A wait has a moment it ends at and never a count of tries,
///  and watching the started process only makes it shorter:
///  a number the kernel has since given to another process makes it longer,
///  which the moment bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForAnAnswer(callersServer: ServerTheCallerKnows, deadline: number, launched?: number): HowTheWaitEnded
/// ```
fn wait_for_an_answer(
    callers_server: &dyn ServerTheCallerKnows,
    deadline: Instant,
    launched: Option<i32>,
) -> HowTheWaitEnded {
    loop {
        if callers_server.answers() {
            return HowTheWaitEnded::Answered;
        }
        // What: `if let Some(number) = launched && ...` opens the number when there is one. `i64::from` widens the
        //       32-bit number to the 64 bits the probe takes. `signal_probe` answers `Ok(false)` when no process has
        //       that number, `.unwrap_or(true)` reads a refused question as "still there", and `!` turns the whole
        //       into "gone".
        // Why:  A refusal means some process has the number, so the wait goes on to its bound rather than calling a
        //       live server ended.
        // Gotcha: `.unwrap_or(true)` drops the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (launched !== undefined && !isAlive(launched)) return 'server-ended';
        // ```
        if let Some(number) = launched
            && !signal_probe(i64::from(number)).unwrap_or(true)
        {
            return HowTheWaitEnded::ServerEnded;
        }
        if Instant::now() >= deadline {
            return HowTheWaitEnded::TimeRanOut;
        }
        // What: `std::thread::sleep` pauses the thread this call runs on.
        // Why:  This call is no task of an asynchronous runtime: a caller that has one hands the whole call to its
        //       pool of blocking jobs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ANSWER_POLL);
        // ```
        std::thread::sleep(ANSWER_POLL);
    }
}

/// Controls of the order of the two starts stay out of the release executable.
#[cfg(test)]
#[path = "server_start_that_waits_until_the_server_answers_tests.rs"]
mod tests;

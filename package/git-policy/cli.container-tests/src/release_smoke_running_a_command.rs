//! What:
//!  The answer of one release smoke route and the text a refusal quotes,
//!  plus the bounded one-shot start the archive check uses to unpack with `tar`.
//! Why:
//!  The TypeScript release smoke command runs each route without a shell and records a status,
//!  both output streams,
//!  a timeout flag and a start problem;
//!  its checks and archive diagnostics read that same record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
//! function answerTextOf(input: { outcome: GateCommandOutcome }): string
//! function runReleaseSmokeCommand(input: { program: string; args: readonly string[]; deadlineMilliseconds: number }): Promise<GateCommandOutcome>
//! ```

/// What:
///  Imports the one-shot watched run so release smoke children stop at their
///  ceiling and have their pipes read through the shared process library.
///  The sibling shape is calling `std::process::Command::output` directly,
///  which has no ceiling and no output bound.
/// Why:
///  The repository requires program control to use `starting-and-watching-programs/core-rust`,
///  and this is that library's bounded one-shot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnWatched } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;

/// What:
///  Imports `WatchTerms`,
///  the library's bundle of quiet window,
///  notice cadence,
///  notice sink and the variable and prefix its notices use.
///  The sibling types are `StepBound` and `Cadence`,
///  which do not carry the whole watch configuration.
/// Why:
///  `output_watched_within` needs these terms even when notices go to a sink
///  and the only active bound is the step's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WatchTerms } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;

/// What:
///  Imports the step bound choices and the ceiling predicate.
///  `StepBound::EndAt` is the one variant this runner uses;
///  the siblings `LeaveRunning` and `Unbounded` describe a write that cannot be ended.
/// Why:
///  Every release smoke route has a deadline,
///  and `is_ceiling` distinguishes a step the ceiling ended from a child the kernel refused to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StepBound, isCeiling } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    StepBound,
    is_ceiling,
};

/// What:
///  Imports the standard process builder and base time type used to start a route and state its deadline.
///  `Command` is the input the library starts;
///  `Duration` is the unit of the step bound,
///  where `u64` milliseconds would be a bare number.
/// Why:
///  The library takes a prepared `std::process::Command` and a `Duration` ceiling,
///  and this runner builds both from the program,
///  arguments and deadline it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// // Constraint: `execFile(program, args, { timeout: deadlineMilliseconds })`.
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import the duration type the runner converts the caller's millisecond deadline into for the watch library.
use std::time::Duration;

/// What:
///  The directory the release smoke step names in notices,
///  which is not a user variable in the TypeScript but is required by the watch library.
/// Why:
///  `WatchTerms` asks every caller for the variable its timeout notice names;
///  this constant keeps that spelling in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEADLINE_VARIABLE = 'NATIVE_RELEASE_SMOKE_DEADLINE';
/// ```
const DEADLINE_VARIABLE: &str = "NATIVE_RELEASE_SMOKE_DEADLINE";

/// What:
///  The text prefix the shared watcher would print before a notice.
///  Its sibling choice would be the program path,
///  which is not stable across machines.
/// Why:
///  Notices are sent to `std::io::sink` here,
///  yet `WatchTerms` still requires a prefix so the library names no program of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MESSAGE_PREFIX = 'native-release-smoke';
/// ```
const MESSAGE_PREFIX: &str = "native-release-smoke";

/// What:
///  `CommandOutcome` is the status,
///  both captured streams,
///  whether a deadline stopped the route,
///  and a failed-start sentence.
///  `String` owns the captured bytes decoded as text instead of borrowing a temporary `&str`,
///  and `i32` is Node's exit code width rather than a smaller `u8` that cannot hold `-1`.
/// Why:
///  The captured TypeScript checks read these fields to decide pass or refusal,
///  and their refusal text quotes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = {
///   status: number;
///   stdout: string;
///   stderr: string;
///   timedOut: boolean;
///   problem?: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutcome {
    /// The exit code,
    /// or `-1` when the process was signaled or never started.
    pub status: i32,
    /// Standard output decoded as lossy UTF-8.
    pub stdout: String,
    /// Standard error decoded as lossy UTF-8.
    pub stderr: String,
    /// Whether a deadline or quiet-window stop ended the route.
    pub timed_out: bool,
    /// Why a start failed or a route could not run,
    /// when there is such a sentence.
    pub problem: Option<String>,
}

/// What:
///  `answer_text_of` quotes one route's answer:
///  a start problem first,
///  then the trimmed standard output,
///  then the trimmed standard error joined with `" | "`.
///  Its sibling shape would print the raw fields separately,
///  which would lose the empty-answer sentence the checks assert.
/// Why:
///  Every refusal reason and archive unpacking message includes this exact summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTextOf({ outcome }) {
///   const parts = [outcome.problem ?? '', outcome.stdout.trim(), outcome.stderr.trim()].filter(Boolean);
///   return parts.length === 0 ? 'it printed nothing' : parts.join(' | ');
/// }
/// ```
pub fn answer_text_of(outcome: &CommandOutcome) -> String {
    // `Vec<String>` collects owned non-empty parts so joining can borrow them
    // without copying again later.
    let mut parts: Vec<String> = Vec::new();
    // `as_deref` views the optional owned problem as a borrowed `Option<&str>`.
    if let Some(problem) = outcome.problem.as_deref()
        && !problem.is_empty()
    {
        // `.to_owned()` copies the borrowed sentence into the owned part.
        parts.push(problem.to_owned());
    }
    // `trim()` removes leading and trailing whitespace from the borrowed stream.
    let trimmed_stdout: &str = outcome.stdout.trim();
    if !trimmed_stdout.is_empty() {
        // `.to_owned()` owns the trimmed text for joining.
        parts.push(trimmed_stdout.to_owned());
    }
    let trimmed_stderr: &str = outcome.stderr.trim();
    if !trimmed_stderr.is_empty() {
        // `.to_owned()` owns the trimmed text for joining.
        parts.push(trimmed_stderr.to_owned());
    }
    if parts.is_empty() {
        // `String::from` makes the fixed sentence an owned `String` return value.
        return String::from("it printed nothing");
    }
    // `.join` places the fixed separator between the owned parts.
    return parts.join(" | ");
}

/// What:
///  `run_command` starts one program directly,
///  without a shell,
///  waits up to `deadline`,
///  and turns every ending into a `CommandOutcome`.
///  The sibling alternative is `Command::output`,
///  which waits forever and keeps no bounded output files.
/// Why:
///  Archive extraction uses the runner's own `tar`,
///  and every route has a deadline instead of an unbounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runReleaseSmokeCommand({ program, args, deadlineMilliseconds }) {
///   try {
///     const done = await execFileAsync(program, [...args], { timeout: deadlineMilliseconds, killSignal: 'SIGKILL' });
///     return { status: 0, stdout: done.stdout, stderr: done.stderr, timedOut: false };
///   } catch (caught) {
///     return failureOf(caught);
///   }
/// }
/// ```
pub fn run_command(
    program: &str,
    args: &[String],
    deadline: Duration,
) -> CommandOutcome {
    // `Command::new` builds a process without passing any argument through a shell.
    let mut command: Command = Command::new(program);
    // `args` is an iterator of borrowed strings; `arg` keeps each element whole.
    command.args(args);
    // Standard input is the null device so no route can wait on the caller's terminal.
    command.stdin(Stdio::null());
    // `WatchTerms` is the library's configuration for the wait and its notices.
    let terms: WatchTerms = WatchTerms {
        // The quiet window matches the total deadline so a silent route ends by the same bound.
        limit: deadline,
        // `Cadence::standard()` gives the library's usual notice timing.
        cadence: monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence::standard(),
        // `Box::new` owns a sink writer so the library's notices are discarded.
        notices: Box::new(std::io::sink()),
        // This runner is never the commit service's landing thread.
        on_a_landing: false,
        // A connected transfer keeps the same ceiling as an ordinary route here.
        connected_window: deadline,
        // The window variable name is the constant documented above.
        window_variable: DEADLINE_VARIABLE,
        // The message prefix names this command in any library notice.
        message_prefix: MESSAGE_PREFIX,
    };
    // `output_watched_within` starts the command, reads both pipes and ends it at the ceiling.
    let watched: std::io::Result<std::process::Output> = output_watched_within(
        &mut command,
        "the release smoke route",
        "the release smoke route",
        terms,
        true,
        StepBound::EndAt(deadline),
        None,
    );
    // `match` turns the library's result into either an answer or a failure record.
    return match watched {
        Ok(done) => {
            // `status.code()` is `None` when a signal ended the child; Node reports `-1` there.
            let status: i32 = done.status.code().unwrap_or(-1);
            // `from_utf8_lossy` replaces invalid sequences the way Node's utf8 decoding does.
            let stdout: String = String::from_utf8_lossy(&done.stdout).to_string();
            let stderr: String = String::from_utf8_lossy(&done.stderr).to_string();
            // `None` marks a route that ran rather than one that failed to start or timed out.
            CommandOutcome {
                status,
                stdout,
                stderr,
                timed_out: false,
                problem: None,
            }
        }
        Err(error) => {
            // A ceiling or a timeout is the deadline ending the route, not a refused start.
            let timed_out: bool =
                is_ceiling(&error) || error.kind() == std::io::ErrorKind::TimedOut;
            // `error.to_string()` is the Display sentence for a failed start or stopped wait.
            let message: String = error.to_string();
            // `Some(...)` carries the failure sentence where the outcome type allows one.
            let problem: Option<String> = if timed_out {
                // A timed-out route has no separate start problem in the TypeScript shape.
                None
            } else {
                // `Some` marks a sentence a refusal quotes.
                Some(message)
            };
            // `-1` is the TypeScript's unknown-status value for a route that produced no exit code.
            CommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out,
                problem,
            }
        }
    };
}

/// What:
///  Declares the sibling tests for `answerTextOf` and the outcome record.
/// Why:
///  The captured diagnostics quote this summary and its empty-answer branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-smoke-running-a-command.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_running_a_command_tests.rs"]
mod release_smoke_running_a_command_tests;

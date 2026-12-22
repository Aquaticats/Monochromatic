//! What:
//!  Runs one release smoke route or fixture command without a shell,
//!  with an optional complete environment,
//!  a deadline and the 16 MiB capture limit.
//! Why:
//!  The TypeScript `runReleaseSmokeCommand` starts the wrapper routes with an
//!  explicit environment,
//!  a deadline and a maximum captured output,
//!  and reports status,
//!  both streams,
//!  timeout flag and start problem.
//!  The shared supervisor supplies the bounded start and ending;
//!  this module applies the Node-compatible outcome and capture limit around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function runReleaseSmokeCommand({ program, args, deadlineMilliseconds, environment = process.env }) { ... }
//! ```

/// What:
///  Imports the shared `CommandOutcome` record and `answer_text_of` is not used
///  here.
///  The sibling `GateCommandOutcome` is the TypeScript name for the same shape;
///  `CommandOutcome` is already the Rust owner of those fields.
/// Why:
///  Checks and archive diagnostics read the outcome this runner returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandOutcome } from './native-gate-run.ts';
/// ```
use crate::release_smoke_running_a_command::CommandOutcome;
/// What:
///  Imports the shared one-shot watcher entry and its terms.
///  The sibling `run_command` in the older release smoke module has no
///  environment override and no capture limit;
///  this module uses the same supervisor entry with both rules around it.
/// Why:
///  Program control must use `starting-and-watching-programs`,
///  and every route has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnWatched } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;
/// What:
///  Imports the watch configuration record.
///  Its sibling `StepBound` carries only the ceiling,
///  not the quiet window and notice sink.
/// Why:
///  `output_watched_within` asks for the whole watch configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WatchTerms } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// What:
///  Imports the ceiling bound and its predicate.
///  `is_ceiling` distinguishes a deadline stop from a start failure;
///  the sibling `StepBound::Unbounded` describes a step with no ceiling.
/// Why:
///  A deadline stop becomes `timedOut: true` with no start problem.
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
///  Imports the standard process builder and standard stream choices.
///  `Command` borrows the caller's words without a shell;
///  `Stdio::null` for standard input keeps a route from waiting on a terminal.
/// Why:
///  The runner builds and starts one direct child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFile } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// What:
///  Imports `Duration` for the deadline and watch window.
///  Its sibling `u64` milliseconds would be a bare number with no unit;
///  `Duration` keeps the unit and matches the supervisor signature.
/// Why:
///  Every route receives a typed deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 120_000;
/// ```
use std::time::Duration;

/// What:
///  `CAPTURE_LIMIT_BYTES` is the largest output one stream may hold:
///  16 MiB,
///  the bound the TypeScript runner passes as `maxBuffer`.
///  `usize` matches slice and buffer lengths;
///  the sibling `u64` would need a cast before comparing a `Vec` length.
/// Why:
///  Output past this limit becomes the Node maxBuffer failure sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 16_777_216;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 16_777_216;

/// What:
///  `STOP_SIGNAL` names the signal the TypeScript timeout uses.
///  `&'static str` holds the fixed word without allocation;
///  the sibling `String` would own one constant copy.
/// Why:
///  The supervisor kills a ceiling child,
///  and the name is documented beside the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopSignal = 'SIGKILL';
/// ```
pub const STOP_SIGNAL: &str = "SIGKILL";

/// What:
///  `DEADLINE_VARIABLE` is the variable name the watch notices would mention.
///  `&'static str` is required by `WatchTerms`;
///  the sibling `String` could not be stored in that field.
/// Why:
///  Notices go to a sink here yet the watch library asks for the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineVariable = 'NATIVE_RELEASE_SMOKE_DEADLINE';
/// ```
const DEADLINE_VARIABLE: &str = "NATIVE_RELEASE_SMOKE_DEADLINE";

/// What:
///  `MESSAGE_PREFIX` is the prefix the watch library would print before a
///  notice.
///  `&'static str` matches the terms field;
///  the sibling `String` would need allocation for a constant.
/// Why:
///  `WatchTerms` requires a prefix even when notices are discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const messagePrefix = 'native-release-smoke';
/// ```
const MESSAGE_PREFIX: &str = "native-release-smoke";

/// What:
///  `spawn_problem_text` maps a failed child start to the Node `execFile`
///  sentence `spawn <program> <code>`.
///  `&std::io::Error` is borrowed because the caller may still print it;
///  the sibling owned error would move it out of the supervisor result.
/// Why:
///  The captured start refusal cases compare this exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureOf(caught) { return { status: -1, problem: `spawn ${program} ${code}` } }
/// ```
fn spawn_problem_text(
    program: &str,
    error: &std::io::Error,
) -> String {
    // `raw_os_error` reads the operating system code Node prints as a word.
    let code_number: Option<i32> = error.raw_os_error();
    // `match` maps the common start refusals to Node's `ENOENT` style names.
    let code_word: Option<&'static str> = match code_number {
        Some(2) => Some("ENOENT"),
        Some(8) => Some("ENOEXEC"),
        Some(11) => Some("EAGAIN"),
        Some(13) => Some("EACCES"),
        Some(20) => Some("ENOTDIR"),
        Some(40) => Some("ELOOP"),
        _ => None,
    };
    match code_word {
        Some(word) => {
            // `format!` builds Node's spawn refusal sentence.
            return format!("spawn {program} {word}");
        }
        None => {
            // `to_string()` keeps the supervisor's own sentence for other failures.
            return error.to_string();
        }
    }
}

/// What:
///  `outcome_for_exited_output` turns a completed run's bytes into the outcome,
///  applying the 16 MiB capture limit to each stream.
///  `std::process::Output` is owned because its byte vectors become the
///  decoded strings;
///  the sibling borrowed output would need copies for both streams.
/// Why:
///  A stream longer than the limit yields Node's maxBuffer failure,
///  while output at or under the limit is a normal exit outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (stdout.length > captureLimitBytes) return { status: -1, stdout: stdout.slice(0, limit), ..., problem: 'stdout maxBuffer length exceeded' };
/// ```
fn outcome_for_exited_output(output: std::process::Output) -> CommandOutcome {
    // `stdout_bytes` owns the child's standard output bytes.
    let stdout_bytes: Vec<u8> = output.stdout;
    // `stderr_bytes` owns the child's standard error bytes.
    let stderr_bytes: Vec<u8> = output.stderr;
    if stdout_bytes.len() > CAPTURE_LIMIT_BYTES {
        // `truncated` keeps the first limit bytes Node kept before it stopped the child.
        let mut truncated: Vec<u8> = stdout_bytes;
        truncated.truncate(CAPTURE_LIMIT_BYTES);
        // `from_utf8_lossy` decodes the bytes the way Node's utf8 buffer does.
        let stdout: String = String::from_utf8_lossy(truncated.as_slice()).into_owned();
        // `from_utf8_lossy` keeps the other stream as received.
        let stderr: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
        // `Some` carries the exact Node maxBuffer sentence.
        let problem: Option<String> = Some(String::from("stdout maxBuffer length exceeded"));
        return CommandOutcome {
            status: -1,
            stdout,
            stderr,
            timed_out: false,
            problem,
        };
    }
    if stderr_bytes.len() > CAPTURE_LIMIT_BYTES {
        // `from_utf8_lossy` keeps standard output as received.
        let stdout: String = String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned();
        // `truncated` keeps the first limit bytes of standard error.
        let mut truncated: Vec<u8> = stderr_bytes;
        truncated.truncate(CAPTURE_LIMIT_BYTES);
        // `from_utf8_lossy` decodes the truncated standard error.
        let stderr: String = String::from_utf8_lossy(truncated.as_slice()).into_owned();
        // `Some` carries the exact Node maxBuffer sentence.
        let problem: Option<String> = Some(String::from("stderr maxBuffer length exceeded"));
        return CommandOutcome {
            status: -1,
            stdout,
            stderr,
            timed_out: false,
            problem,
        };
    }
    // `status.code` reads the exit status, with `-1` when a signal ended the child.
    let status: i32 = output.status.code().unwrap_or(-1);
    // `from_utf8_lossy` decodes complete standard output.
    let stdout: String = String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned();
    // `from_utf8_lossy` decodes complete standard error.
    let stderr: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
    return CommandOutcome {
        status,
        stdout,
        stderr,
        timed_out: false,
        problem: None,
    };
}

/// What:
///  `run_release_smoke_command` starts one program directly with an optional
///  complete environment,
///  waits up to the deadline and returns the Node-compatible outcome.
///  `Option<&[(String, String)]>` distinguishes inheriting the process
///  environment from replacing it with an explicit empty map;
///  the sibling `&[(String, String)]` empty slice could not tell those apart.
/// Why:
///  The release prompt and fixture cases both call this runner,
///  and the explicit environment case must fully replace inherited variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runReleaseSmokeCommand({ program, args, deadlineMilliseconds, environment = process.env }) {
///   try {
///     const done = await execFileAsync(program, [...args], { encoding: 'utf8', env: environment, maxBuffer: 16_777_216, timeout: deadlineMilliseconds, killSignal: 'SIGKILL' });
///     return { status: 0, stdout: done.stdout, stderr: done.stderr, timedOut: false };
///   } catch (caught) { return failureOf(caught); }
/// }
/// ```
pub fn run_release_smoke_command(
    program: &str,
    args: &[String],
    deadline: Duration,
    environment: Option<&[(String, String)]>,
) -> CommandOutcome {
    // `Command::new` builds a direct start without any shell.
    let mut command: Command = Command::new(program);
    // `args` keeps each argument whole through the process boundary.
    command.args(args);
    // `Stdio::null` closes standard input so a route cannot wait on a terminal.
    command.stdin(Stdio::null());
    if let Some(pairs) = environment {
        // `env_clear` makes the supplied map the child's complete environment.
        command.env_clear();
        for (name, value) in pairs {
            // `env` adds one explicit inherited value.
            command.env(name, value);
        }
    }
    // `WatchTerms` configures the wait notices and the quiet window.
    let terms: WatchTerms = WatchTerms {
        limit: deadline,
        cadence: monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence::standard(),
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: deadline,
        window_variable: DEADLINE_VARIABLE,
        message_prefix: MESSAGE_PREFIX,
    };
    // `output_watched_within` starts the child and ends it at the ceiling.
    let watched: std::io::Result<std::process::Output> = output_watched_within(
        &mut command,
        "the release smoke route",
        "the release smoke route",
        terms,
        true,
        StepBound::EndAt(deadline),
        None,
    );
    // `match` maps the supervisor's result into the TypeScript outcome.
    match watched {
        Ok(output) => {
            // `outcome_for_exited_output` applies the capture limit and decodes streams.
            return outcome_for_exited_output(output);
        }
        Err(error) => {
            // `is_ceiling` and `TimedOut` both mean the deadline ended the route.
            let timed_out: bool =
                is_ceiling(&error) || error.kind() == std::io::ErrorKind::TimedOut;
            if timed_out {
                return CommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: true,
                    problem: None,
                };
            }
            // `spawn_problem_text` builds Node's failed-start sentence.
            let problem: String = spawn_problem_text(program, &error);
            return CommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(problem),
            };
        }
    }
}

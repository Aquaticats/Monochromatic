//! Bounded,
//! shell-free program starts for the gate commands.
//!
//! What:
//!  Runs one complete argument array with the shared starting-and-watching-programs capture and wait,
//!  returns its status and output,
//!  and formats the refusal a failed or overdue step earns.
//! Why:
//!  No gate command may wait forever or pass an argument through a shell,
//!  and the captured fixtures freeze every outcome and refusal sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runGateCommand, runGateCommandOrThrow, stepNameOf } from './native-gate-run.ts';
//! ```

/// Import the ordered environment map a child can be given.
///
/// What:
///     `BTreeMap` is Rust's ordered map;
///     its `HashMap` sibling has no stable order.
/// Why:
///     tests and Git steps pass a complete environment explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;
/// Import the captured anonymous output files of the shared program library.
///
/// What:
///     `Capture` backs a child's two streams with anonymous files and snapshots their tail.
/// Why:
///     a descendant holding a pipe cannot hold the step open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFile } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// Import the start retry for a refused process start.
///
/// What:
///     `RetryStart` retries a start the kernel refused for lack of processes within its budget.
/// Why:
///     gate commands use the same start path as the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn() retries nothing.
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Import the bounded child wait.
///
/// What:
///     `wait_within` waits for a child up to a ceiling,
///     kills and reaps it at the ceiling,
///     and returns `TimedOut`.
/// Why:
///     a gate step still running at its deadline must be stopped rather than waited on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile timeout with SIGKILL.
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// Import the refusal type the gate commands return.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     failed and overdue commands are refusals a coordinator reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the existing last-lines helper.
///
/// What:
///     `last_lines` returns the last ten non-blank lines trimmed with JavaScript rules.
/// Why:
///     a refusal quotes the same last lines the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lastLines } from './native-release-host-control-requirements.ts';
/// ```
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// Import process types for shell-free starts.
///
/// What:
///     `Command` builds an argument array and `Stdio` sets the stdin and output ends.
/// Why:
///     every argument reaches the program whole and no shell interprets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import path types for the optional working directory.
///
/// What:
///     `Path` is Rust's borrowed filesystem path.
/// Why:
///     a caller can run the command in a worktree of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;
/// Import duration for the wait ceiling.
///
/// What:
///     `Duration` is a span of time.
/// Why:
///     the shared wait takes its ceiling as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout: deadlineMilliseconds
/// ```
use std::time::Duration;

/// Largest output a gate command may print before it is cut off.
///
/// What:
///     `CAPTURE_LIMIT_BYTES` is 16 MiB.
/// Why:
///     this is the bound the TypeScript runner gives `git status --short` and captured commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 16_777_216;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 16_777_216;

/// One command the gate runner starts.
///
/// What:
///     `GateCommandInput` borrows the program,
///     its complete arguments,
///     the deadline and optional environment and working directory;
///     its sibling a positional list would let a caller swap deadline and directory.
/// Why:
///     every call site names what each value is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = {
///   program: string;
///   args: readonly string[];
///   deadlineMilliseconds: number;
///   environment?: NodeJS.ProcessEnv;
///   workingDirectory?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GateCommandInput<'a> {
    /// The program found on `PATH` or named by absolute path.
    pub program: &'a str,
    /// Complete argument array passed whole.
    pub args: &'a [String],
    /// How long the program may run before it is stopped.
    pub deadline_milliseconds: u64,
    /// Complete environment,
    /// or inherited when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// Working directory,
    /// or this process's directory when absent.
    pub working_directory: Option<&'a Path>,
}

/// What one gate command printed and how it ended.
///
/// What:
///     `GateCommandOutcome` holds the exit status,
///     both streams,
///     whether the deadline stopped it,
///     and the start or capture problem;
///     its sibling a `Result` would turn an inspected failure into control flow.
/// Why:
///     `localImageNames` and `runGateCommand` inspect a failure instead of throwing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = {
///   status: number;
///   stdout: string;
///   stderr: string;
///   timedOut: boolean;
///   problem?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateCommandOutcome {
    /// Exit status,
    /// or minus one when no exit status exists.
    pub status: i32,
    /// What the command printed on standard output.
    pub stdout: String,
    /// What the command printed on standard error.
    pub stderr: String,
    /// Whether the deadline stopped the command.
    pub timed_out: bool,
    /// Why the command never ran to an exit,
    /// absent when it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// Decode captured bytes as UTF-8 with replacement.
///
/// What:
///     uses lossy conversion like Node's `Buffer.toString('utf8')`.
/// Why:
///     captured output is text and invalid sequences must not panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes).toString('utf8')
/// ```
fn captured_text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).into_owned();
}

/// Detect a capture limit overflow from the snapshot's notes.
///
/// What:
///     returns the TypeScript maxBuffer problem sentence for a truncated standard output or standard error,
///     or none when no bytes were left out.
/// Why:
///     Node's execFile reports one stream's maxBuffer error as a problem,
///     not as a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'stdout maxBuffer length exceeded'
/// ```
fn overflow_problem(notes: &[String]) -> Option<String> {
    for note in notes {
        if note.contains("standard output") {
            return Some(String::from("stdout maxBuffer length exceeded"));
        }
        if note.contains("standard error") {
            return Some(String::from("stderr maxBuffer length exceeded"));
        }
    }
    return None;
}

/// Build the outcome of a command that never ran to an exit.
///
/// What:
///     sets status minus one and the given problem sentence.
/// Why:
///     a start refusal and an output-read failure share this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: -1, stdout: '', stderr: '', timedOut: false, problem }
/// ```
fn failed_start(problem: String) -> GateCommandOutcome {
    return GateCommandOutcome {
        status: -1,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: false,
        problem: Some(problem),
    };
}

/// Run one gate command and report how it ended.
///
/// What:
///     starts the program shell-free with captured stdin and output,
///     waits at the deadline with the shared bounded wait,
///     and maps status,
///     timeout and capture overflow into one outcome.
/// Why:
///     every gate step is bounded and readable through one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runGateCommand({ program, args, deadlineMilliseconds, environment, workingDirectory }): Promise<GateCommandOutcome>
/// ```
pub fn run_gate_command(input: GateCommandInput<'_>) -> GateCommandOutcome {
    let capture: Capture = match Capture::new() {
        Ok(files) => files,
        Err(error) => {
            return failed_start(error.to_string());
        }
    };
    let (standard_output, standard_error) = match capture.stdio() {
        Ok(streams) => streams,
        Err(error) => {
            return failed_start(error.to_string());
        }
    };
    let mut command: Command = Command::new(input.program);
    command.args(input.args);
    command.stdin(Stdio::null());
    command.stdout(standard_output);
    command.stderr(standard_error);
    if let Some(environment) = input.environment {
        command.env_clear();
        command.envs(environment);
    }
    if let Some(directory) = input.working_directory {
        command.current_dir(directory);
    }
    let child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(error) => {
            return failed_start(error.to_string());
        }
    };
    let waited = wait_within(child, Duration::from_millis(input.deadline_milliseconds));
    let captured = capture.snapshot(CAPTURE_LIMIT_BYTES);
    let stdout: String = captured_text(captured.stdout.as_slice());
    let stderr: String = captured_text(captured.stderr.as_slice());
    match waited {
        Ok(status) => {
            if let Some(problem) = overflow_problem(captured.notes.as_slice()) {
                return GateCommandOutcome {
                    status: -1,
                    stdout,
                    stderr,
                    timed_out: false,
                    problem: Some(problem),
                };
            }
            return GateCommandOutcome {
                status: status.code().unwrap_or(-1),
                stdout,
                stderr,
                timed_out: false,
                problem: None,
            };
        }
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            return GateCommandOutcome {
                status: -1,
                stdout,
                stderr,
                timed_out: true,
                problem: None,
            };
        }
        Err(error) => {
            return GateCommandOutcome {
                status: -1,
                stdout,
                stderr,
                timed_out: false,
                problem: Some(error.to_string()),
            };
        }
    }
}

/// How a gate command is named in a refusal.
///
/// What:
///     returns the program and its first argument when there is one,
///     or the program alone.
/// Why:
///     a refusal tells steps apart without echoing every argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stepNameOf({ program, args }): string
/// ```
pub fn step_name_of(
    program: &str,
    args: &[String],
) -> String {
    match args.first() {
        Some(first) => {
            return format!("{program} {first}");
        }
        None => {
            return program.to_string();
        }
    }
}

/// Run one gate command and refuse unless it exited zero within its deadline.
///
/// What:
///     calls `run_gate_command`,
///     turns a timeout,
///     a start problem or a nonzero status into one `NativeGateError` with the captured sentences.
/// Why:
///     a gate step that failed must stop the command with one sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runGateCommandOrThrow(input): Promise<GateCommandOutcome>
/// ```
pub fn run_gate_command_or_throw(
    input: GateCommandInput<'_>
) -> Result<GateCommandOutcome, NativeGateError> {
    let step: String = step_name_of(input.program, input.args);
    let outcome: GateCommandOutcome = run_gate_command(input);
    if outcome.timed_out {
        return Err(NativeGateError::new(format!(
            "{step} was still running after {} ms, the bound it is given, so it was stopped and told nothing.",
            input.deadline_milliseconds
        )));
    }
    if let Some(problem) = outcome.problem.as_deref() {
        return Err(NativeGateError::new(format!(
            "{step} could not be run: {problem}"
        )));
    }
    if outcome.status != 0 {
        let combined: String = format!("{}\n{}", outcome.stderr, outcome.stdout);
        let quoted: String = last_lines(combined.as_str()).join(" | ");
        return Err(NativeGateError::new(format!(
            "{step} failed with status {} and said: {quoted}",
            outcome.status
        )));
    }
    return Ok(outcome);
}

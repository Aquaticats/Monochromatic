//! What:
//!  Shell-free child commands,
//!  bounded capture,
//!  container creation and forced removal for the fuzz command.
//! Why:
//!  The TypeScript runner starts every program directly and removes each
//!  created container even when a later step fails;
//!  the Rust port uses the shared process supervisor for starts,
//!  waits and captured output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { createContainer, runCommand } from '../../cli/bin/native-verification-process.ts';
//! ```

/// Import the typed refusal and its constructors.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import the anonymous output capture of the shared process library.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// Import the start retry the shared library supplies for every command.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Import the bounded child wait the shared library owns.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// Import the shared signal name table.
/// What:
///     `signal_name` turns a terminating signal number into Node's `SIGTERM`-style name.
/// Why:
///     Captured exit records store `null` or a signal name such as `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;

/// What:
///  Spells one signal number for a captured exit record,
///  falling back to `SIG<number>` for a number the shared table does not name.
/// Why:
///  Captured exit records store a signal name such as `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalWordOf = (number: number) => signalName(number) ?? `SIG${number}`;
/// ```
fn signal_word_of(number: i32) -> String {
    // What: `match` lifts the shared optional name to a printable word.
    // Why:  An unknown number still prints as itself.
    return match signal_name(number) {
        Some(name) => String::from(name),
        None => format!("SIG{number}"),
    };
}
/// Import filesystem file creation for fuzzer log streams.
use std::fs::File;
/// Import Unix signal extraction for exit-state reporting.
use std::os::unix::process::ExitStatusExt;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process construction and standard stream choices.
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};
/// Import durations for command ceilings.
use std::time::Duration;

/// What:
///  Largest stdout or stderr a captured command may produce,
///  64 MiB.
/// Why:
///  The TypeScript verification runner stops a captured command past this bound;
///  the port keeps the same limit and error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 67_108_864;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 67_108_864;

/// What:
///  Ceiling used where the TypeScript runner gives a command no deadline.
/// Why:
///  The shared wait still needs a duration;
///  `Duration::MAX` keeps every real command alive while remaining a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// undefined; // no deadlineMilliseconds passed to runCommand
/// ```
pub const NO_DEADLINE: Duration = Duration::MAX;

/// What:
///  Whether a command's output is captured for the caller or forwarded.
/// Why:
///  Captured commands return stdout and stderr;
///  forwarded commands print their output through the runner sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CaptureMode = 'capture' | 'inherit';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureMode {
    /// Return stdout and stderr in the outcome.
    Capture,
    /// Forward stdout and stderr to the runner's output sink.
    Forward,
}

/// What:
///  `CommandOutcome` is a finished command's exit code or signal and streams.
/// Why:
///  Container creation reads stdout,
///  a failed build reads status,
///  and allow-failure steps inspect both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutcome {
    /// Exit code when the command exited by itself.
    pub status: Option<i32>,
    /// Signal name when a signal ended the command.
    pub signal: Option<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
}

/// What:
///  `AttachedOutcome` is the exit state of an attached container start.
/// Why:
///  The fuzzer's streams go directly to evidence files,
///  so only its exit code and signal return to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode: child.exitCode, signalCode: child.signalCode };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachedOutcome {
    /// Exit code when the attached start exited by itself.
    pub status: Option<i32>,
    /// Signal name when a signal ended the attached start.
    pub signal: Option<String>,
}

/// What:
///  Name one command step by its program and first argument.
/// Why:
///  Every refusal names the command and its first argument,
///  never its full argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args[0] === undefined ? command : `${command} ${args[0]}`;
/// ```
fn step_of(
    program: &str,
    args: &[String],
) -> String {
    return match args.first() {
        Some(first) => format!("{program} {first}"),
        None => String::from(program),
    };
}

/// What:
///  Convert a deadline duration to whole milliseconds for a refusal.
/// Why:
///  The TypeScript message prints the millisecond bound it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(deadlineMilliseconds);
/// ```
fn deadline_milliseconds(deadline: Duration) -> u64 {
    return u64::try_from(deadline.as_millis()).unwrap_or(u64::MAX);
}

/// What:
///  Turn a finished exit status into the optional code and signal pair.
/// Why:
///  Command outcomes and attached outcomes keep both possibilities apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: status.code ?? undefined, signal: status.signal ?? undefined };
/// ```
fn outcome_parts(status: &ExitStatus) -> (Option<i32>, Option<String>) {
    let code: Option<i32> = status.code();
    let signal: Option<String> = status.signal().map(signal_word_of);
    return (code, signal);
}

/// What:
///  Print one failed command's step line as a captured refusal.
/// Why:
///  A nonzero exit without allow-failure names status,
///  signal and captured standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(`${step} failed (status ${status ?? 'none'}, signal ${signal ?? 'none'}). ${stderr}`);
/// ```
fn failed_step_error(
    step: &str,
    outcome: &CommandOutcome,
) -> FuzzCommandError {
    let status_text: String = match outcome.status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    let signal_text: String = match outcome.signal.as_deref() {
        Some(name) => String::from(name),
        None => String::from("none"),
    };
    return FuzzCommandError::native(format!(
        "{step} failed (status {status_text}, signal {signal_text}). {}",
        outcome.stderr
    ));
}

/// What:
///  Report whether either captured stream passed the capture limit.
/// Why:
///  The boundary is tested without writing a 64 MiB stand-in stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// capturedStdout.overflowed || capturedStderr.overflowed;
/// ```
pub fn capture_exceeds_limit(
    stdout_length: usize,
    stderr_length: usize,
) -> bool {
    return stdout_length > CAPTURE_LIMIT_BYTES || stderr_length > CAPTURE_LIMIT_BYTES;
}

/// What:
///  Start one command through the shared supervisor and wait for it.
/// Why:
///  Every step needs the same environment,
///  working folder and bounded wait,
///  and the caller decides whether output is captured or forwarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand({ command, args, capture, allowFailure, deadlineMilliseconds }): Promise<CommandOutcome>
/// ```
pub fn run_command(
    runtime: &mut FuzzCommandRuntime<'_>,
    program: &str,
    args: &[String],
    mode: CaptureMode,
    allow_failure: bool,
    deadline: Duration,
) -> Result<CommandOutcome, FuzzCommandError> {
    let step: String = step_of(program, args);
    let capture: Capture = match Capture::new() {
        Ok(files) => files,
        Err(_error) => {
            return Err(FuzzCommandError::native(format!(
                "{step} could not start or its output could not be read."
            )));
        }
    };
    let (standard_output, standard_error) = match capture.stdio() {
        Ok(streams) => streams,
        Err(_error) => {
            return Err(FuzzCommandError::native(format!(
                "{step} could not start or its output could not be read."
            )));
        }
    };
    let mut command: Command = Command::new(program);
    command.args(args);
    command.env_clear();
    command.envs(runtime.environment);
    command.current_dir(runtime.working_directory);
    command.stdin(Stdio::null());
    command.stdout(standard_output);
    command.stderr(standard_error);
    let child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(_error) => {
            return Err(FuzzCommandError::native(format!(
                "{step} could not start or its output could not be read."
            )));
        }
    };
    let waited = match wait_within(child, deadline) {
        Ok(finished) => finished,
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            return Err(FuzzCommandError::TimedOut {
                step,
                milliseconds: deadline_milliseconds(deadline),
            });
        }
        Err(_error) => {
            return Err(FuzzCommandError::native(format!(
                "{step} could not start or its output could not be read."
            )));
        }
    };
    let snapshot_limit: usize = CAPTURE_LIMIT_BYTES.saturating_add(1);
    let captured = capture.snapshot(snapshot_limit);
    let stdout: String = String::from_utf8_lossy(captured.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(captured.stderr.as_slice()).into_owned();
    if mode == CaptureMode::Capture
        && capture_exceeds_limit(captured.stdout.len(), captured.stderr.len())
    {
        return Err(FuzzCommandError::native(format!(
            "{step} produced more than {CAPTURE_LIMIT_BYTES} bytes on one output stream."
        )));
    }
    if mode == CaptureMode::Forward {
        runtime.output.stdout_text(stdout.as_str());
        runtime.output.stderr_text(stderr.as_str());
    }
    let (status, signal) = outcome_parts(&waited);
    let outcome: CommandOutcome = CommandOutcome {
        status,
        signal,
        stdout,
        stderr,
    };
    if !allow_failure && outcome.status != Some(0) {
        return Err(failed_step_error(step.as_str(), &outcome));
    }
    return Ok(outcome);
}

/// What:
///  Create one container and return its trimmed ID.
/// Why:
///  Every created container gets removed by the caller on both success and failure paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const created = await runCommand({ command: 'podman', args, capture: true });
/// return created.stdout.trim();
/// ```
pub fn create_container(
    runtime: &mut FuzzCommandRuntime<'_>,
    args: &[String],
) -> Result<String, FuzzCommandError> {
    let created = run_command(
        runtime,
        "podman",
        args,
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    return Ok(String::from(created.stdout.trim()));
}

/// What:
///  Force-remove one created container.
/// Why:
///  The TypeScript `await using` disposal always runs `podman rm --force <id>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'podman', args: ['rm', '--force', id], capture: true });
/// ```
pub fn remove_container(
    runtime: &mut FuzzCommandRuntime<'_>,
    id: &str,
) -> Result<(), FuzzCommandError> {
    let arguments: Vec<String> = vec![
        String::from("rm"),
        String::from("--force"),
        String::from(id),
    ];
    let _removed = run_command(
        runtime,
        "podman",
        arguments.as_slice(),
        CaptureMode::Capture,
        false,
        NO_DEADLINE,
    )?;
    return Ok(());
}

/// What:
///  Start one created container with its streams written straight to files.
/// Why:
///  A fuzzer may print on every execution,
///  so its stdout and stderr go to evidence files instead of a captured buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn('podman', ['start', '--attach', id], { stdio: ['ignore', stdoutFile.fd, stderrFile.fd] });
/// await once(child, 'close');
/// ```
pub fn start_attached_to_files(
    runtime: &mut FuzzCommandRuntime<'_>,
    id: &str,
    stdout_path: &Path,
    stderr_path: &Path,
    deadline: Duration,
) -> Result<AttachedOutcome, FuzzCommandError> {
    let stdout_file = match File::create(stdout_path) {
        Ok(file) => file,
        Err(error) => {
            return Err(FuzzCommandError::Named {
                name: String::from("Error"),
                message: error.to_string(),
            });
        }
    };
    let stderr_file = match File::create(stderr_path) {
        Ok(file) => file,
        Err(error) => {
            return Err(FuzzCommandError::Named {
                name: String::from("Error"),
                message: error.to_string(),
            });
        }
    };
    let arguments: Vec<String> = vec![
        String::from("start"),
        String::from("--attach"),
        String::from(id),
    ];
    let mut command: Command = Command::new("podman");
    command.args(arguments.as_slice());
    command.env_clear();
    command.envs(runtime.environment);
    command.current_dir(runtime.working_directory);
    command.stdin(Stdio::null());
    command.stdout(Stdio::from(stdout_file));
    command.stderr(Stdio::from(stderr_file));
    let child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(_error) => {
            return Err(FuzzCommandError::native(String::from(
                "podman could not start.",
            )));
        }
    };
    let finished = match wait_within(child, deadline) {
        Ok(status) => status,
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            return Err(FuzzCommandError::TimedOut {
                step: String::from("podman start"),
                milliseconds: deadline_milliseconds(deadline),
            });
        }
        Err(error) => {
            return Err(FuzzCommandError::native(error.to_string()));
        }
    };
    let (status, signal) = outcome_parts(&finished);
    return Ok(AttachedOutcome {
        status,
        signal,
    });
}

/// What:
///  Path type used by the attached-start helper's callers.
/// Why:
///  Keeping the path alias here makes the exported signature readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePath = string;
/// ```
pub type LogFilePath = PathBuf;

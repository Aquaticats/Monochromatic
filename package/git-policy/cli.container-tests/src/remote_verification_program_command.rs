//! Shell-free host commands for the rented gate program.
//! Each request selects one program directly through the shared supervisor,
//! captures or forwards its streams and turns the Node-compatible exit or refusal into a typed result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await runCommand({ command, args, capture, allowFailure, deadlineMilliseconds });
//! ```

/// What:
///  `Command`,
///  `Stdio` and `ExitStatusExt` build the direct child and read its exit code or signal.
/// Why:
///  the gate program starts no shell and names the signal a failed command died from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
///  `Command` builds a child process from a program path and its arguments,
///  and `Stdio` says where the child's three standard streams point.
///  Their siblings `Child` (a started process this module never keeps) and `exit` (ends this process) are not wanted.
/// Why:
///  the shared supervisor needs a prepared child with its stdin closed to a null device,
///  and the outcome's own exit status is what the caller reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// What:
///  `Duration` carries the command's deadline as a span.
/// Why:
///  the shared supervisor takes a duration rather than bare milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = new Date(Date.now() + milliseconds);
/// ```
use std::time::Duration;

/// What:
///  `output_watched_within`,
///  `WatchTerms`,
///  `Cadence`,
///  `StepBound` and `is_ceiling` are the shared supervisor's bounded one-shot run and its stop reason.
/// Why:
///  program control uses the repository's supervisor only and tells a deadline stop from a failed start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnWatched, StepBound, isCeiling } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;
/// What:
///  `Cadence` is how often the watch wakes to look at the child it started.
///  Its sibling a fixed millisecond number would repeat every caller's choice here.
/// Why:
///  the standard cadence is the one every watched program in this workspace uses,
///  so a host command wakes at the same rate as the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cadence = { first: 10, then: 100 };
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// What:
///  `WatchTerms` is the record of one watch's limits and notices:
///  its total bound,
///  cadence,
///  notice sink,
///  connected window and message text.
///  Its sibling a bare duration would lose the notice and window fields the supervisor reads.
/// Why:
///  this module fills every field of one watch in a single value,
///  sending notices to a sink so a watched host command prints none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terms = { limit, cadence, notices, onALanding: false, connectedWindow, windowVariable, messagePrefix };
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// What:
///  `StepBound` is the kind of stop a watch uses,
///  and `is_ceiling` tells a stop the bound reached from a failed start.
///  Their siblings the error kinds alone would not say whether the child ran too long.
/// Why:
///  the caller turns a ceiling stop into a deadline refusal and any other error into a start refusal,
///  two different sentences the gate prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StepBound } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    StepBound,
    is_ceiling,
};

/// What:
///  `CAPTURE_LIMIT_BYTES` and `HOST_COMMAND_TIMEOUT_MS` are the captured stream ceiling and the
///  gate's default host command bound.
/// Why:
///  the TypeScript runner refuses an oversized captured stream and the gate gives commands without
///  an explicit deadline the same default bound the production operations already carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 67_108_864;
/// const defaultDeadline = 120_000;
/// ```
use crate::gate_profile_constants::CAPTURE_LIMIT_BYTES;
/// What:
///  `HOST_COMMAND_TIMEOUT_MS` is the gate's default bound in milliseconds for one host command.
///  Its sibling a local constant would drift from the bound the production operations use.
/// Why:
///  a request that names no deadline gets the same default bound as the operations built from this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './guest-options-bounds.ts';
/// ```
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// What:
///  `RemoteVerdictError` is the refusal type of the gate program's operations.
/// Why:
///  failed starts,
///  nonzero refusals and deadline stops surface as the same typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::remote_verdict_error::RemoteVerdictError;
/// What:
///  `ProgramCommandRequest` is the gate program's typed command request.
/// Why:
///  the production operations pass the same record through the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramCommandRequest = { program: string; args: string[]; capture: boolean; allowFailure: boolean; deadlineMilliseconds?: number };
/// ```
use crate::remote_verdict_program_operations::ProgramCommandRequest;
/// What:
///  `signal_name` maps a Unix signal number to the Node signal name such as `SIGTERM`.
///  Its sibling formatting the bare number would disagree with the TypeScript refusal text.
/// Why:
///  a failed command's refusal quotes the same signal word the gate's TypeScript runner printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;

/// What:
///  `ProgramCommandOutcome` holds the Node-compatible exit code or signal and captured streams.
/// Why:
///  tests and the production adapter distinguish a normal exit,
///  a signal and an empty streamed capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramCommandOutcome {
    /// Exit code,
    /// or absent when a signal ended the child.
    pub status: Option<i32>,
    /// Unix signal number,
    /// or absent when the child exited by itself.
    pub signal: Option<i32>,
    /// Captured standard output,
    /// empty when the request did not capture streams.
    pub stdout: String,
    /// Captured standard error,
    /// empty when the request did not capture streams.
    pub stderr: String,
}

/// What:
///  `ProgramCommandOutput` receives streams the request did not capture.
/// Why:
///  production forwards them to the process streams while tests record them without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ProgramCommandOutput { streamed(standardOutput: boolean, bytes: Uint8Array): void }
/// ```
pub trait ProgramCommandOutput {
    /// Write one stream's bytes to the caller's destination.
    fn streamed(
        &mut self,
        standard_output: bool,
        bytes: &[u8],
    );
}

/// What:
///  `ProcessProgramOutput` writes streamed bytes to this process's standard output or error.
/// Why:
///  the production gate program lets an uncaptured child's output reach the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(bytes); process.stderr.write(bytes);
/// ```
#[derive(Debug, Default)]
pub struct ProcessProgramOutput;

/// What:
///  `impl ProgramCommandOutput for ProcessProgramOutput` makes the terminal sink usable wherever the trait is asked for.
///  Its sibling a free function would not fit the trait object the run function takes.
/// Why:
///  the production entry point passes this value as the `dyn ProgramCommandOutput` the shared runner writes uncaptured bytes to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProcessProgramOutput implements ProgramCommandOutput { ... }
/// ```
impl ProgramCommandOutput for ProcessProgramOutput {
    /// Forward one stream to the matching process stream.
    fn streamed(
        &mut self,
        standard_output: bool,
        bytes: &[u8],
    ) {
        /// What:
        ///  `Write` is the trait that gives a stream its `write_all` method.
        /// Why:
        ///  the child's uncaptured bytes are handed to this process's streams whole.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// process.stdout.write(bytes);
        /// ```
        use std::io::Write;
        if standard_output {
            let _written = std::io::stdout().write_all(bytes);
            return;
        }
        let _written = std::io::stderr().write_all(bytes);
    }
}

/// The output of one command,
/// held until the stage that ran it is printed.
#[derive(Debug, Default)]
pub struct KeptProgramOutput {
    /// Everything written to standard output.
    pub stdout: Vec<u8>,
    /// Everything written to standard error.
    pub stderr: Vec<u8>,
}

/// Keeping each stream apart,
/// in the order its bytes came.
impl ProgramCommandOutput for KeptProgramOutput {
    /// Add these bytes to the stream they were written to.
    fn streamed(
        &mut self,
        standard_output: bool,
        bytes: &[u8],
    ) {
        if standard_output {
            self.stdout.extend_from_slice(bytes);
            return;
        }
        self.stderr.extend_from_slice(bytes);
    }
}

/// What:
///  `step_name_of` names a command and its first argument as the TypeScript refusal names it.
/// Why:
///  a refusal must say which program and operation failed without echoing every argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args.length === 0 ? program : `${program} ${args[0]}`;
/// ```
fn step_name_of(request: &ProgramCommandRequest) -> String {
    match request.args.first() {
        Some(first) => return format!("{} {first}", request.program),
        None => return request.program.clone(),
    }
}

/// What:
///  `signal_word` renders the signal as Node does for a failure sentence.
/// Why:
///  a refused nonzero command quotes `none` or the signal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signal ?? 'none';
/// ```
fn signal_word(signal: Option<i32>) -> String {
    match signal {
        Some(number) => match signal_name(number) {
            Some(name) => return String::from(name),
            None => return format!("SIG{number}"),
        },
        None => return String::from("none"),
    }
}

/// What:
///  `run_verification_program_command` runs one request with this process's environment and streams.
/// Why:
///  the production gate program's operations call this direct entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await runCommand(request);
/// ```
pub fn run_verification_program_command(
    request: &ProgramCommandRequest
) -> Result<i32, RemoteVerdictError> {
    let mut output: ProcessProgramOutput = ProcessProgramOutput;
    let outcome: ProgramCommandOutcome =
        run_verification_program_command_with(request, None, &mut output)?;
    return Ok(outcome.status.unwrap_or(-1));
}

/// What:
///  `run_verification_program_command_with` runs one request under an optional complete environment
///  and forwards uncaptured streams to the supplied sink.
/// Why:
///  the gate's probe and container calls need Node-compatible status,
///  capture and refusal rules,
///  while tests point the same path at a disposable native stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runCommand({ ...request, env });
/// ```
pub fn run_verification_program_command_with(
    request: &ProgramCommandRequest,
    environment: Option<&[(String, String)]>,
    output: &mut dyn ProgramCommandOutput,
) -> Result<ProgramCommandOutcome, RemoteVerdictError> {
    let step: String = step_name_of(request);
    let deadline_milliseconds: i64 = request
        .deadline_milliseconds
        .unwrap_or(HOST_COMMAND_TIMEOUT_MS);
    let deadline: Duration =
        Duration::from_millis(u64::try_from(deadline_milliseconds.max(1)).unwrap_or(u64::MAX));
    let mut command: Command = Command::new(request.program.as_str());
    command.args(request.args.as_slice());
    command.stdin(Stdio::null());
    if let Some(pairs) = environment {
        command.env_clear();
        for (name, value) in pairs {
            command.env(name, value);
        }
    }
    let terms: WatchTerms = WatchTerms {
        limit: deadline,
        cadence: Cadence::standard(),
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: deadline,
        window_variable: "REMOTE_GATE_HOST_DEADLINE",
        message_prefix: "run_remote_verification_program",
    };
    let watched = output_watched_within(
        &mut command,
        "the rented gate host command",
        "the rented gate host command",
        terms,
        true,
        StepBound::EndAt(deadline),
        None,
    );
    let child_output = match watched {
        Ok(found) => found,
        Err(error) => {
            if is_ceiling(&error) || error.kind() == std::io::ErrorKind::TimedOut {
                return Err(RemoteVerdictError::verification(format!(
                    "{step} was still running after {deadline_milliseconds} ms, the bound it is given, so it and everything it started were stopped."
                )));
            }
            return Err(RemoteVerdictError::verification(format!(
                "{step} could not start or its output could not be read."
            )));
        }
    };
    if request.capture
        && (child_output.stdout.len() > CAPTURE_LIMIT_BYTES
            || child_output.stderr.len() > CAPTURE_LIMIT_BYTES)
    {
        return Err(RemoteVerdictError::verification(format!(
            "{step} produced more than {CAPTURE_LIMIT_BYTES} bytes on one output stream."
        )));
    }
    let status_code: Option<i32> = child_output.status.code();
    let signal_number: Option<i32> = child_output.status.signal();
    let standard_output: String =
        String::from_utf8_lossy(child_output.stdout.as_slice()).into_owned();
    let standard_error: String =
        String::from_utf8_lossy(child_output.stderr.as_slice()).into_owned();
    let captured_stdout: String;
    let captured_stderr: String;
    if request.capture {
        captured_stdout = standard_output;
        captured_stderr = standard_error;
    } else {
        output.streamed(true, child_output.stdout.as_slice());
        output.streamed(false, child_output.stderr.as_slice());
        captured_stdout = String::new();
        captured_stderr = String::new();
    }
    if !request.allow_failure && status_code != Some(0) {
        let status_text: String = match status_code {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        return Err(RemoteVerdictError::verification(format!(
            "{step} failed (status {status_text}, signal {}). {captured_stderr}",
            signal_word(signal_number)
        )));
    }
    return Ok(ProgramCommandOutcome {
        status: status_code,
        signal: signal_number,
        stdout: captured_stdout,
        stderr: captured_stderr,
    });
}

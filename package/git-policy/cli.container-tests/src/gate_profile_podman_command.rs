//! What:
//!  Running one bounded `podman info` security query through the shared program supervisor.
//! Why:
//!  The gate asks podman which seccomp profile it applies,
//!  and a hanging podman or a broken output stream must end with the TypeScript's
//!  own refusal names and sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommand({ command: 'podman', args: ['info', '--format', '{{json .Host.Security}}'], capture: true, deadlineMilliseconds: 60_000, env: environment })
//! ```

/// Import the shared anonymous output capture.
///
/// What:
///     `Capture` keeps child output in anonymous files and snapshots their tail with notes.
///     Its sibling a pipe would block a child that writes more than a pipe holds.
/// Why:
///     Program control comes from the shared program library and its capture never blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Capture } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// Import the start retry helper.
///
/// What:
///     `RetryStart` adds `spawn_retrying` to a `Command`,
///     retrying a refused `EAGAIN` start.
///     Its sibling `Command::spawn` tries once.
/// Why:
///     The repository's program starts retry a transient process-table refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(command, args, ...)
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Import the bounded child wait.
///
/// What:
///     `wait_within` waits for the child's exit and kills and reaps it at its ceiling.
///     Its sibling `Child::wait` has no bound.
/// Why:
///     A podman query that never answers must end at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await withDeadline(child, deadlineMilliseconds)
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// Import the signal-extraction trait for the child's exit status.
///
/// What:
///     `ExitStatusExt::signal` reads the ending signal number on Unix.
///     Its sibling `ExitStatus::code` answers only exit codes.
/// Why:
///     A signal-ended podman names its Node signal word in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // outcome.signal // 'SIGTERM' | null
/// ```
use std::os::unix::process::ExitStatusExt;
/// Import the command builder and null standard input.
///
/// What:
///     `Command` owns the program name and complete argument array;
///     `Stdio::null` connects standard input to the null device.
///     Its sibling `Command::output` would wait with no ceiling.
/// Why:
///     The query takes no shell and no terminal input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn('podman', args, { stdio: ['ignore', 'pipe', 'pipe'], env })
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import the wait duration type.
///
/// What:
///     `Duration` holds the query's ceiling span;
///     its sibling `Instant` holds a clock reading.
/// Why:
///     the shared wait takes a span,
///     not a timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const deadline = Duration.fromMillis(podmanQueryDeadlineMilliseconds);
/// ```
use std::time::Duration;

/// Import the podman query constants.
///
/// What:
///     `PODMAN_SECURITY_ARGUMENTS` and `PODMAN_INFO_STEP` are the query's words and refusal step.
///     Its sibling duplicating them in each function would let them drift.
/// Why:
///     The production runner and its tests name one query shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const args = ['info', '--format', '{{json .Host.Security}}'];
/// ```
use crate::gate_profile_constants::{
    PODMAN_INFO_STEP,
    PODMAN_SECURITY_ARGUMENTS,
};
/// Import the refusal type with one variant per failure branch.
///
/// What:
///     `GateProfileError` carries the step name and captured streams each branch names.
///     Its sibling returning a message alone would lose the TypeScript class name.
/// Why:
///     A start refusal,
///     deadline,
///     overflow and nonzero exit print distinct sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(...)
/// ```
use crate::gate_profile_error::GateProfileError;

/// Run one bounded podman security query and return its standard output.
///
/// What:
///     starts the program directly with the complete argument array,
///     applies the caller's environment when given,
///     waits at the ceiling,
///     refuses an output stream past the capture limit,
///     and refuses a nonzero or signaled exit with the TypeScript sentence;
///     its sibling `output_of_within_bound` has no overflow flag and a different timeout sentence.
/// Why:
///     The gate reads podman's JSON report and every failure path keeps its TypeScript outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPodmanSecurityCommand({ program, environment, ceiling, captureLimitBytes }) {
///   const outcome = await runCommand({ command: program, args: ['info', '--format', '{{json .Host.Security}}'], capture: true, deadlineMilliseconds: ceiling, env: environment });
///   return outcome.stdout;
/// }
/// ```
pub(crate) fn run_podman_security_command(
    program: &str,
    environment: Option<&[(String, String)]>,
    ceiling: Duration,
    capture_limit_bytes: usize,
) -> Result<String, GateProfileError> {
    let capture: Capture = match Capture::new() {
        Ok(files) => files,
        Err(_error) => {
            // What: `Err` returns the start-or-read refusal named by the query step.
            // Why:  a capture that cannot be made is a query that cannot run.
            return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            });
        }
    };
    let (standard_output, standard_error) = match capture.stdio() {
        Ok(streams) => streams,
        Err(_error) => {
            // What: `Err` returns the start-or-read refusal named by the query step.
            // Why:  a stream that cannot be attached is a query that cannot run.
            return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            });
        }
    };
    let mut command: Command = Command::new(program);
    command.args(PODMAN_SECURITY_ARGUMENTS);
    command.stdin(Stdio::null());
    command.stdout(standard_output);
    command.stderr(standard_error);
    if let Some(provided) = environment {
        command.env_clear();
        for (name, value) in provided {
            // What: `env` sets one child-only variable after clearing the inherited environment.
            // Why:  the TypeScript passes its environment object in place of the process's own.
            command.env(name.as_str(), value.as_str());
        }
    }
    let child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(_error) => {
            // What: `Err` returns the start-or-read refusal named by the query step.
            // Why:  the TypeScript maps every start failure to this sentence.
            return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            });
        }
    };
    let status = match wait_within(child, ceiling) {
        Ok(finished) => finished,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::TimedOut {
                let deadline_milliseconds: u64 = match u64::try_from(ceiling.as_millis()) {
                    Ok(value) => value,
                    Err(_error) => u64::MAX,
                };
                // What: `Err` returns the deadline refusal named by the query step.
                // Why:  the TypeScript throw is the deadline error class.
                return Err(GateProfileError::PodmanCommandStoppedAtDeadline {
                    step: PODMAN_INFO_STEP.to_string(),
                    deadline_milliseconds,
                });
            }
            // What: `Err` returns the start-or-read refusal named by the query step.
            // Why:  a wait that could not read the child is reported as a failed start or read.
            return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            });
        }
    };
    let captured = capture.snapshot(capture_limit_bytes);
    let mut truncated: bool = false;
    let mut read_failed: bool = false;
    for note in &captured.notes {
        if note.contains("bytes at the start") {
            truncated = true;
        } else {
            read_failed = true;
        }
    }
    if truncated {
        // What: `Err` returns the capture-limit refusal with the step and limit.
        // Why:  the TypeScript runner refuses a stream past its capture limit.
        return Err(GateProfileError::PodmanCommandProducedTooMuch {
            step: PODMAN_INFO_STEP.to_string(),
            capture_limit_bytes,
        });
    }
    if read_failed {
        // What: `Err` returns the start-or-read refusal named by the query step.
        // Why:  a snapshot that could not be read whole is not a clean output.
        return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
            step: PODMAN_INFO_STEP.to_string(),
        });
    }
    let stdout: String = String::from_utf8_lossy(captured.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(captured.stderr.as_slice()).into_owned();
    let status_code: Option<i32> = status.code();
    if status_code == Some(0) {
        // What: `Ok` returns the captured standard output as owned text.
        // Why:  the caller trims and parses it as podman's JSON report.
        return Ok(stdout);
    }
    let signal_number: Option<i32> = status.signal();
    // What: `Err` returns the nonzero-or-signal failure with status, signal and stderr.
    // Why:  the TypeScript message names all three.
    return Err(GateProfileError::PodmanCommandFailed {
        step: PODMAN_INFO_STEP.to_string(),
        status_code,
        signal_number,
        stderr,
    });
}

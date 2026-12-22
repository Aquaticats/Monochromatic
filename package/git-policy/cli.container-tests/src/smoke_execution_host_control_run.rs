//! What:
//!  Runs the btrfs host controls through the package's Pants task,
//!  bounded by a deadline,
//!  and reports how the run ended and what it printed.
//! Why:
//!  The release gate needs the passing status lines and the run's ending,
//!  and a hung run must be stopped with the process tree it started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function runHostControlsOnThisHost({ filters, limitSeconds }): Promise<HostControlRun> { ... }
//! ```

/// What:
///  Imports the typed run records and the runner error.
///  The sibling types are the requirement constants and gate verdict;
///  neither carries one run's ending and captured output.
/// Why:
///  The gate and tests consume the runner's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostControlRun } from './native-release-host-control-run.ts';
/// ```
use crate::smoke_execution_host_control_records::{
    HostControlEnding,
    HostControlRun,
    HostControlRunError,
};
/// What:
///  Imports the task name and nextest status tags.
///  `PASSING_TAG` and `FAILING_TAG` are the tags the task already names in the
///  requirements;
///  the sibling literal strings would duplicate them here.
/// Why:
///  The child is asked to print passing and failing status lines through its
///  environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostControlTask } from './native-release-host-control-requirements.ts';
/// ```
use crate::smoke_execution_host_control_requirements::HOST_CONTROL_TASK;
/// What:
///  Imports the shared one-shot watched run and its terms.
///  The sibling `std::process::Command::output` blocks with no deadline and
///  keeps no process-tree stop;
///  this module uses the shared supervisor that ends the whole tree at the
///  deadline.
/// Why:
///  Program control must use `starting-and-watching-programs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnWatched } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;
/// What:
///  Imports the watch configuration record.
///  Its sibling `StepBound` carries only the ceiling;
///  `WatchTerms` holds the quiet window and notice sink the supervisor needs.
/// Why:
///  `output_watched_within` takes the complete watch configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WatchTerms } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// What:
///  Imports the ceiling bound and its predicate.
///  `is_ceiling` tells a deadline stop from another supervisor failure;
///  the sibling `StepBound::Unbounded` describes a run that cannot be stopped.
/// Why:
///  A stopped run reports `timedOut: true` with the killed ending.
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
///  Imports the Unix signal reader for a child that exited by signal.
///  `ExitStatusExt` is the Unix sibling of a cross-platform signal accessor that
///  the standard library does not expose;
///  `signal()` returns the number Node names.
/// Why:
///  A stopped run's ending carries the signal name rather than an exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode ?? 'an unknown signal'
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
///  Imports the process builder and standard stream choices.
///  `Command` starts `pants` without a shell;
///  `Stdio::null` closes standard input for the batch task.
/// Why:
///  The run is one direct program with its output captured.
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
///  Imports `Duration` for the deadline and quiet window.
///  Its sibling `u64` seconds would be a bare number and would need conversion
///  at the supervisor call;
///  `Duration` matches the typed supervisor signature.
/// Why:
///  The release deadline and fixture deadlines are both typed spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(stop, limitSeconds * 1000)
/// ```
use std::time::Duration;
/// What:
///  Imports `Write` for copying captured output to the parent streams.
///  The sibling `print!` macro adds no capture and cannot write bytes to
///  standard error separately;
///  `Write` writes each stream's text directly.
/// Why:
///  The TypeScript tees each captured chunk to the parent's own streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// target.write(text)
/// ```
use std::io::Write;

/// What:
///  `DEADLINE_VARIABLE` is the variable name the watch notices would mention.
///  `&'static str` is required by `WatchTerms`;
///  the sibling `String` cannot live in that field without allocation.
/// Why:
///  Notices are discarded here yet the watch library asks for the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineVariable = 'NATIVE_HOST_CONTROL_LIMIT';
/// ```
const DEADLINE_VARIABLE: &str = "NATIVE_HOST_CONTROL_LIMIT";

/// What:
///  `MESSAGE_PREFIX` is the prefix the watch library would print before a
///  notice.
///  `&'static str` matches the terms field;
///  the sibling `String` would allocate for one constant.
/// Why:
///  `WatchTerms` requires a prefix even with a sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const messagePrefix = 'native-release-host-controls';
/// ```
const MESSAGE_PREFIX: &str = "native-release-host-controls";

/// What:
///  `status_level_name` is the environment variable nextest reads for a
///  passing line's status level.
///  `&'static str` holds the fixed name without allocation;
///  the sibling `String` would own a copy for one constant.
/// Why:
///  The task's nextest configuration can hide passing lines unless this level
///  is requested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NEXTEST_STATUS_LEVEL: 'pass'
/// ```
const STATUS_LEVEL_NAME: &str = "NEXTEST_STATUS_LEVEL";

/// What:
///  `FINAL_STATUS_LEVEL_NAME` is the environment variable nextest reads for its
///  final summary status level.
///  `&'static str` matches the other variable name;
///  the sibling `String` would allocate.
/// Why:
///  Both status levels must print passing lines for the gate's evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NEXTEST_FINAL_STATUS_LEVEL: 'pass'
/// ```
const FINAL_STATUS_LEVEL_NAME: &str = "NEXTEST_FINAL_STATUS_LEVEL";

/// What:
///  `REQUESTED_STATUS_LEVEL` is the value the two nextest status levels receive.
///  `&'static str` is the fixed word;
///  the sibling `String` would own one constant copy.
/// Why:
///  Nextest prints a passing status line only above a configured level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NEXTEST_STATUS_LEVEL='pass'
/// ```
const REQUESTED_STATUS_LEVEL: &str = "pass";

/// What:
///  `signal_name_of` maps a Unix signal number to the name Node reports.
///  `i32` matches `ExitStatusExt::signal`'s width;
///  the sibling `u32` would need a conversion.
/// Why:
///  A signal-ended run compares against the captured `SIGTERM` ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signal = child.signalCode ?? 'an unknown signal';
/// ```
fn signal_name_of(signal: i32) -> String {
    // `match` names the common terminating signals Node prints.
    let known: Option<&'static str> = match signal {
        1 => Some("SIGHUP"),
        2 => Some("SIGINT"),
        3 => Some("SIGQUIT"),
        4 => Some("SIGILL"),
        6 => Some("SIGABRT"),
        9 => Some("SIGKILL"),
        11 => Some("SIGSEGV"),
        13 => Some("SIGPIPE"),
        14 => Some("SIGALRM"),
        15 => Some("SIGTERM"),
        _ => None,
    };
    match known {
        Some(name) => {
            // `.to_owned()` owns the static signal name in the ending record.
            return name.to_owned();
        }
        None => {
            // `format!` names an unlisted signal number rather than losing it.
            return format!("signal {signal}");
        }
    }
}

/// What:
///  `tee_output_to_parent` copies the captured output to the parent's standard
///  streams.
///  `&[u8]` borrows the captured bytes;
///  the sibling owned `Vec` would consume the bytes the run record still needs.
/// Why:
///  The TypeScript tees each chunk as it arrives so a long run stays visible;
///  the shared supervisor returns separate streams after the child ends,
///  so this copy runs after the end and cannot keep cross-stream arrival order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// target.write(text)
/// ```
fn tee_output_to_parent(
    stdout: &[u8],
    stderr: &[u8],
) {
    // `stdout()` borrows the parent's standard output handle.
    let mut parent_stdout: std::io::Stdout = std::io::stdout();
    // A broken parent pipe must not replace the run's own result.
    let _stdout_written: std::io::Result<()> = parent_stdout.write_all(stdout);
    // `stderr()` borrows the parent's standard error handle.
    let mut parent_stderr: std::io::Stderr = std::io::stderr();
    // A broken parent pipe must not replace the run's own result.
    let _stderr_written: std::io::Result<()> = parent_stderr.write_all(stderr);
}

/// What:
///  `run_host_controls_with_program` starts the program,
///  passes the Pants arguments,
///  sets the nextest status levels and returns the bounded run.
///  `program: &str` is a parameter so tests can point at a native stand-in;
///  the sibling hard-coded `"pants"` would make every test depend on the host's
///  Pants launcher.
/// Why:
///  Production calls it with `pants`,
///  and the captured host-run cases call it with a fixture program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn('pants', ['--no-pantsd', 'run', hostControlTask, ...(filters.length ? ['--', ...filters] : [])], { env: { ...process.env, NEXTEST_STATUS_LEVEL: 'pass', NEXTEST_FINAL_STATUS_LEVEL: 'pass' }, detached: true, stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
pub fn run_host_controls_with_program(
    program: &str,
    filters: &[String],
    limit: Duration,
) -> Result<HostControlRun, HostControlRunError> {
    // `Command::new` builds the direct start with no shell.
    let mut command: Command = Command::new(program);
    // `args` adds the task words in the exact Pants order.
    command.args(["--no-pantsd", "run", HOST_CONTROL_TASK]);
    if !filters.is_empty() {
        // `arg` adds the separator before the test filters.
        command.arg("--");
        for filter in filters {
            // `arg` keeps each filter as one word.
            command.arg(filter);
        }
    }
    // `env` asks nextest to print passing status lines.
    command.env(STATUS_LEVEL_NAME, REQUESTED_STATUS_LEVEL);
    // `env` asks nextest to print them in its final summary too.
    command.env(FINAL_STATUS_LEVEL_NAME, REQUESTED_STATUS_LEVEL);
    // `Stdio::null` closes standard input for the batch run.
    command.stdin(Stdio::null());
    // `WatchTerms` configures the watch and its quiet window.
    let terms: WatchTerms = WatchTerms {
        limit,
        cadence: monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence::standard(),
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: limit,
        window_variable: DEADLINE_VARIABLE,
        message_prefix: MESSAGE_PREFIX,
    };
    // `output_watched_within` starts the run and ends its tree at the deadline.
    let watched: std::io::Result<std::process::Output> = output_watched_within(
        &mut command,
        "the btrfs host controls",
        "the btrfs host controls",
        terms,
        true,
        StepBound::EndAt(limit),
        None,
    );
    // `match` turns the supervisor's result into the run record or a typed error.
    match watched {
        Ok(output) => {
            // `stdout_bytes` owns the captured standard output.
            let stdout_bytes: Vec<u8> = output.stdout;
            // `stderr_bytes` owns the captured standard error.
            let stderr_bytes: Vec<u8> = output.stderr;
            // `tee_output_to_parent` copies the captured streams after the end.
            tee_output_to_parent(stdout_bytes.as_slice(), stderr_bytes.as_slice());
            // `from_utf8_lossy` decodes standard output as Node's utf8 string does.
            let stdout_text: String =
                String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned();
            // `from_utf8_lossy` decodes standard error as Node's utf8 string does.
            let stderr_text: String =
                String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
            // `format!` appends the two streams because the shared supervisor
            // gives separate streams rather than Node's arrival-order chunks.
            let combined: String = format!("{stdout_text}{stderr_text}");
            // `code` reads an exit code; a signal ending has none.
            let exit_code: Option<i32> = output.status.code();
            // `match` builds the ending record from status or signal.
            let ending: HostControlEnding = match exit_code {
                Some(status) => {
                    // `Exited` reports the program's own exit status.
                    HostControlEnding::Exited {
                        status,
                    }
                }
                None => {
                    // `signal` reads the terminating signal number when one ended the child.
                    let signal_number: Option<i32> = output.status.signal();
                    // `signal_name_of` names the signal or records an unknown one.
                    let signal_text: String = match signal_number {
                        Some(number) => signal_name_of(number),
                        None => String::from("an unknown signal"),
                    };
                    // `Stopped` reports the signal that cut the run short.
                    HostControlEnding::Stopped {
                        signal: signal_text,
                    }
                }
            };
            return Ok(HostControlRun {
                ending,
                output: combined,
                timed_out: false,
            });
        }
        Err(error) => {
            // `is_ceiling` and `TimedOut` mean the deadline stopped the run.
            let timed_out: bool =
                is_ceiling(&error) || error.kind() == std::io::ErrorKind::TimedOut;
            if timed_out {
                // The supervisor ends a ceiling child with SIGKILL and keeps no
                // partial output; the ending and timeout flag are represented.
                let timed_out_run: HostControlRun = HostControlRun {
                    ending: HostControlEnding::Stopped {
                        signal: String::from("SIGKILL"),
                    },
                    output: String::new(),
                    timed_out: true,
                };
                return Ok(timed_out_run);
            }
            // `HostControlRunError::new` carries the supervisor's failure sentence.
            return Err(HostControlRunError::new(error.to_string()));
        }
    }
}

/// What:
///  `run_host_controls_on_this_host` runs the package's own task by starting
///  `pants`,
///  bounded by the supplied deadline.
///  `filters: &[String]` borrows the test filters because the runner only
///  forwards them;
///  the sibling owned `Vec` would copy every command-line filter.
/// Why:
///  The release gate runs the full task,
///  and a person can narrow it with test name filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runHostControlsOnThisHost({ filters, limitSeconds }) {
///   return await runHostControlsWithProgram({ program: 'pants', filters, limitSeconds });
/// }
/// ```
pub fn run_host_controls_on_this_host(
    filters: &[String],
    limit: Duration,
) -> Result<HostControlRun, HostControlRunError> {
    // `run_host_controls_with_program` starts the host's own `pants` program.
    return run_host_controls_with_program("pants", filters, limit);
}

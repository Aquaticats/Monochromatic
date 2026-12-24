//! What:
//!  Running the metadata,
//!  clean and build commands of the fresh-build step.
//! Why:
//!  the step must capture Cargo's metadata answer,
//!  stream the clean and build output,
//!  stop at its deadline and turn a nonzero exit into the TypeScript refusal.
//!  Program control comes from the shared starting-and-watching-programs library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await runCommand({ command, args, capture, cwd, env, deadlineMilliseconds });
//! ```

/// Import the shared refusal type.
///
/// What:
///     `FreshBuildError` carries the command failure and deadline sentences.
/// Why:
///     the step reports command failures with the class name and bound text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::fresh_build_error::FreshBuildError;

/// Import the supervisor's bounded captured run.
///
/// What:
///     `output_of_within_bound` starts a command,
///     keeps its output in anonymous files and ends the wait at the ceiling;
///     its sibling `Command::output` waits forever and uses pipes.
/// Why:
///     the metadata query prints a small answer that the step parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await readCapturedStream(...)
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import the retry start for the streamed commands.
///
/// What:
///     `RetryStart::spawn_retrying` calls `Command::spawn`
///     and tries again when the kernel temporarily refuses it.
/// Why:
///     streamed clean and build children start through the same retry contract as the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const child = spawn(program, args, { stdio: 'inherit' });
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;

/// Import the bounded child wait.
///
/// What:
///     `wait_within` waits for one owned child and kills and reaps it at the ceiling;
///     its sibling `Child::wait` has no bound.
/// Why:
///     the streamed commands must stop at the step's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stopAtDeadline({ child, deadlineMilliseconds, refusal })
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;

/// Import `Signal` for mapping a signal number to Node's `SIG...` spelling.
///
/// What:
///     `Signal::from_named_raw` reads a signal number as one of rustix's named constants.
/// Why:
///     the TypeScript refusal names `signal SIGTERM` rather than its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // outcome.signal // 'SIGTERM'
/// ```
use rustix::process::Signal;

/// Import `BTreeMap` for the explicit environment the request may hand in.
///
/// What:
///     `BTreeMap` is Rust's ordered map keyed by strings;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     a request's environment is passed whole to the child without depending on order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const env: NodeJS.ProcessEnv = request.environment ?? process.env;
/// ```
use std::collections::BTreeMap;

/// Import `io` for error kinds and the standard streams.
///
/// What:
///     `io::ErrorKind::TimedOut` tells the ceiling from another failure.
/// Why:
///     a timeout reports the deadline sentence while a failed start reports the start sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (deadline.stoppedTheCommand()) throw new CommandStoppedAtItsDeadlineError(...)
/// ```
use std::io;

/// Import `Path` for the child's working directory.
///
/// What:
///     `Path` borrows a file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     the request owns the package directory while each child only borrows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd: string
/// ```
use std::path::Path;

/// Import `Command`,
/// `ExitStatusExt` and `Stdio`.
///
/// What:
///     `Command` builds a program and its complete argument array without a shell,
///     `ExitStatusExt::signal` reads a signal-ended status and `Stdio::null` gives the query an empty input.
/// Why:
///     all program control is direct and no argument is passed through a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, [...args], { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] })
/// ```
use std::os::unix::process::ExitStatusExt;
/// Import the child process types.
///
/// What:
///  `Command` builds a program and its complete argument array without a shell,
///  `ExitStatus` holds the wait answer (and reads a signal-ended status through `ExitStatusExt`),
///  and `Stdio` gives the query a null input or a piped stream;
///  their sibling `std::process::Child` is the running child a spawn returns.
/// Why:
///  every program the build step starts is controlled directly,
///  with no argument passed through a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, [...args], { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] })
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Import `Duration` for the step's deadlines.
///
/// What:
///     `Duration` is Rust's time span;
///     its sibling `u64` milliseconds would leave the unit unnamed.
/// Why:
///     the supervisor takes its ceiling as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: number
/// ```
use std::time::Duration;

/// What:
///  `CommandOutcome` is one finished command's exit state and captured streams.
///  `Option<i32>` keeps an absent exit code (a signal ended it) apart from any number,
///  and `String` owns both decoded streams.
/// Why:
///  the metadata answer is parsed from standard output and command failures quote standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutcome {
    /// The exit code,
    /// absent when a signal ended the command.
    pub status: Option<i32>,
    /// The signal name,
    /// absent when the command exited by itself.
    pub signal: Option<String>,
    /// Captured standard output,
    /// empty for a streamed command.
    pub stdout: String,
    /// Captured standard error,
    /// empty for a streamed command.
    pub stderr: String,
}

/// What:
///  `signal_name` spells a signal number the way Node names `outcome.signal`.
/// Why:
///  the command failure sentence compares the signal text with the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // outcome.signal ?? 'none'
/// ```
fn signal_name(number: i32) -> String {
    // `Signal::from_named_raw` resolves the common named signals.
    let named: Option<Signal> = Signal::from_named_raw(number);
    // `match` maps the fifteen common POSIX signals to Node's names.
    return match named {
        Some(Signal::HUP) => String::from("SIGHUP"),
        Some(Signal::INT) => String::from("SIGINT"),
        Some(Signal::QUIT) => String::from("SIGQUIT"),
        Some(Signal::ILL) => String::from("SIGILL"),
        Some(Signal::TRAP) => String::from("SIGTRAP"),
        Some(Signal::ABORT) => String::from("SIGABRT"),
        Some(Signal::BUS) => String::from("SIGBUS"),
        Some(Signal::FPE) => String::from("SIGFPE"),
        Some(Signal::KILL) => String::from("SIGKILL"),
        Some(Signal::USR1) => String::from("SIGUSR1"),
        Some(Signal::SEGV) => String::from("SIGSEGV"),
        Some(Signal::USR2) => String::from("SIGUSR2"),
        Some(Signal::PIPE) => String::from("SIGPIPE"),
        Some(Signal::ALARM) => String::from("SIGALRM"),
        Some(Signal::TERM) => String::from("SIGTERM"),
        _ => format!("SIG{number}"),
    };
}

/// What:
///  `step_name` names a command and its first argument as the TypeScript refusal does.
/// Why:
///  a refusal names the step without echoing the whole argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = args[0] === undefined ? command : `${command} ${args[0]}`;
/// ```
fn step_name(
    program: &str,
    args: &[String],
) -> String {
    // `first` borrows the command's first word, when it has one.
    let first: Option<&String> = args.first();
    // `match` joins program and first word or keeps the program alone.
    return match first {
        Some(word) => format!("{program} {word}"),
        None => program.to_owned(),
    };
}

/// What:
///  `exit_fields` reads the exit code and signal name from one finished status.
/// Why:
///  both captured and streamed commands report their ending in the same fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status: child.exitCode ?? undefined, signal: child.signalCode ?? undefined })
/// ```
fn exit_fields(status: ExitStatus) -> (Option<i32>, Option<String>) {
    // `code` is the exit code when the command exited by itself.
    let code: Option<i32> = status.code();
    // `signal` is the terminating signal number when a signal ended it.
    let signal: Option<String> = status.signal().map(signal_name);
    return (code, signal);
}

/// What:
///  `failed_outcome` turns a nonzero or signal-ended status into the refusal.
/// Why:
///  a failed command names its step,
///  status,
///  signal and captured standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!allowFailure && outcome.status !== 0)
///   throw new NativeVerificationError(`${step} failed (status ...). ${outcome.stderr}`);
/// ```
fn failed_outcome(
    step: &str,
    status: Option<i32>,
    signal: Option<String>,
    stderr: String,
) -> Result<CommandOutcome, FreshBuildError> {
    // `success` is true only for an exit code of zero.
    let success: bool = status == Some(0) && signal.is_none();
    if !success {
        return Err(FreshBuildError::CommandFailed {
            step: step.to_owned(),
            status,
            signal,
            stderr,
        });
    }
    // `Ok(CommandOutcome { .. })` carries the successful outcome.
    return Ok(CommandOutcome {
        status,
        signal,
        stdout: String::new(),
        stderr,
    });
}

/// What:
///  `prepare_command` builds one direct program command with its arguments,
///  working directory and optional whole environment.
/// Why:
///  both the captured and the streamed run share the same setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(program, [...args], { cwd, env });
/// ```
fn prepare_command(
    program: &str,
    args: &[String],
    directory: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Command {
    // `command` starts a program directly with no shell.
    let mut command: Command = Command::new(program);
    command.args(args);
    command.current_dir(directory);
    // `Some(stated)` clears the inherited map and passes the stated one whole.
    if let Some(stated) = environment {
        command.env_clear();
        command.envs(stated);
    }
    return command;
}

/// What:
///  `run_captured_command` starts a command whose output the caller parses,
///  under the step's deadline.
/// Why:
///  `cargo metadata` prints the workspace answer on standard output and its errors on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command, args, capture: true, cwd, env, deadlineMilliseconds })
/// ```
pub fn run_captured_command(
    program: &str,
    args: &[String],
    directory: &Path,
    environment: Option<&BTreeMap<String, String>>,
    deadline: Duration,
) -> Result<CommandOutcome, FreshBuildError> {
    // `step` names the command and its first word for any refusal.
    let step: String = step_name(program, args);
    // `command` is the prepared direct command.
    let mut command: Command = prepare_command(program, args, directory, environment);
    // The query's standard input is the null device, matching Node's ignored stdin.
    command.stdin(Stdio::null());
    // `output` waits within the deadline through the shared supervisor.
    let output: std::process::Output = match output_of_within_bound(&mut command, deadline) {
        Ok(finished) => finished,
        Err(error) if error.kind() == io::ErrorKind::TimedOut => {
            return Err(FreshBuildError::CommandStoppedAtDeadline {
                step,
                bound_milliseconds: u64::try_from(deadline.as_millis()).unwrap_or(u64::MAX),
            });
        }
        Err(_error) => {
            return Err(FreshBuildError::CommandCouldNotStart {
                step,
            });
        }
    };
    // `(status, signal)` read the child's own ending.
    let (status, signal) = exit_fields(output.status);
    // `stdout` decodes captured standard output with replacement characters.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `stderr` decodes captured standard error with replacement characters.
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    // `failed_outcome` refuses a nonzero or signal-ended command.
    failed_outcome(step.as_str(), status, signal.clone(), stderr.clone())?;
    // `Ok(CommandOutcome { .. })` carries the successful captured answer.
    return Ok(CommandOutcome {
        status,
        signal,
        stdout,
        stderr,
    });
}

/// What:
///  `run_streamed_command` starts a command whose output goes to this process's terminals,
///  under the step's deadline.
/// Why:
///  `cargo clean` and `cargo build` print their progress while they run instead of after they end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command, args, capture: false, cwd, env, deadlineMilliseconds })
/// ```
pub fn run_streamed_command(
    program: &str,
    args: &[String],
    directory: &Path,
    environment: Option<&BTreeMap<String, String>>,
    deadline: Duration,
) -> Result<CommandOutcome, FreshBuildError> {
    // `step` names the command and its first word for any refusal.
    let step: String = step_name(program, args);
    // `command` is the prepared direct command with inherited streams.
    let mut command: Command = prepare_command(program, args, directory, environment);
    // `child` starts through the shared retry contract.
    let child: std::process::Child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(_error) => {
            return Err(FreshBuildError::CommandCouldNotStart {
                step,
            });
        }
    };
    // `waited` waits within the deadline and kills and reaps the child at the ceiling.
    let status: ExitStatus = match wait_within(child, deadline) {
        Ok(finished) => finished,
        Err(error) if error.kind() == io::ErrorKind::TimedOut => {
            return Err(FreshBuildError::CommandStoppedAtDeadline {
                step,
                bound_milliseconds: u64::try_from(deadline.as_millis()).unwrap_or(u64::MAX),
            });
        }
        Err(_error) => {
            return Err(FreshBuildError::CommandCouldNotStart {
                step,
            });
        }
    };
    // `(code, signal)` read the child's own ending.
    let (code, signal) = exit_fields(status);
    // `failed_outcome` keeps streamed stderr empty in the sentence, as the TypeScript does.
    return failed_outcome(step.as_str(), code, signal, String::new());
}

//! What:
//!  Runs one command through the shared program watch library and reports its status and captured output.
//! Why:
//!  Every base image query and build runs without a shell,
//!  through `starting-and-watching-programs/core-rust` for starts,
//!  output capture and whole-tree deadline stops,
//!  matching `runCommand` in `package/git-policy/cli/bin/native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runCommand, startCommand, podmanBuildEnvironment } from './native-verification-process.ts';
//! ```

/// Import ordered maps for an injected environment.
///
/// What:
///     `BTreeMap` is the ordered string map;
///     its sibling `HashMap` iterates in no stable order.
/// Why:
///     an explicit environment is passed to a child as stable name-value pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// Import the standard process builder and standard streams.
///
/// What:
///     `Command` builds a child without a shell,
///     and `Stdio` chooses inherited,
///     ignored or piped streams;
///     `ExitStatus` is read through the shared outcome helper.
/// Why:
///     the TypeScript runs complete argument arrays with no shell interpretation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import the command extension that makes a child lead its own process group.
///
/// What:
///     `CommandExt` adds Unix process setup methods to `Command`;
///     its sibling `std::os::windows::process::CommandExt` belongs to another platform.
/// Why:
///     the TypeScript gives a command its own process group exactly when a deadline is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { detached: deadlineMilliseconds !== undefined });
/// ```
use std::os::unix::process::CommandExt;
/// Import `Duration` for optional deadlines.
///
/// What:
///     `Duration` is a non-negative time span;
///     its sibling `Instant` is a clock reading rather than a length.
/// Why:
///     callers pass the pull,
///     inspect and control bounds as durations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deadlineMilliseconds: number
/// ```
use std::time::Duration;
/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the TypeScript class name and sentence;
///     its sibling `std::io::Error` has no captured class name.
/// Why:
///     every command refusal and deadline ending uses the group's one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError, CommandStoppedAtItsDeadlineError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the bounded captured runner with an optional deadline.
///
/// What:
///     `BoundedProgramOptions` carries the child command and byte limit,
///     `GateChildBoundedError` names its refusal branches,
///     and `run_bounded_program_options` stops the process group at the limit.
/// Why:
///     captured base-image commands share the gate's capped read and group stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand capture path: readCapturedStream kills on overflow, waitForStop releases at the bound
/// ```
use crate::gate_child_bounded_process::{
    BoundedProgramOptions,
    GateChildBoundedError,
    run_bounded_program_options,
};
/// Import the retried start that rides out a process shortage.
///
/// What:
///     `spawn_retrying_without_blocking` starts a child on the runtime and retries only a refused start;
///     its sibling synchronous form blocks the calling thread.
/// Why:
///     the shared watch library owns every child start of this group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = await spawnRetrying(command);
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Import the owned child wait used without captured pipes.
///
/// What:
///     `adopt` wraps a started child so its exit is awaited through a pidfd on the runtime;
///     its sibling `Command::wait` blocks a thread.
/// Why:
///     inherited-output commands still end through the shared wait and tree stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owned = adopt(child);
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
/// Import the shared child outcome reader.
///
/// What:
///     `outcome_of` and `ChildOutcome` split an `ExitStatus` into an exit code or a signal number;
///     its sibling `ExitStatus::code` returns nothing for a signalled child.
/// Why:
///     a refusal names the status and signal the way the TypeScript reports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.exitCode; child.signalCode;
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// Import pipe attachment and release for captured output.
///
/// What:
///     `attach_pipes_awaiting` creates the read ends before the child starts,
///     and `release_write_ends` closes the copies the command held afterward;
///     their sibling inherited streams deliver nothing to the caller.
/// Why:
///     captured commands read both streams to their end on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pipes = await attachPipes(command);
/// releaseWriteEnds(command);
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::step_output_pipes_attached_before_the_child_starts::{
    attach_pipes_awaiting,
    release_write_ends,
};
/// Import the ceiling record the captured wait carries.
///
/// What:
///     `CarriedCeiling` and `CeilingWhy` tell the wait its bound and that a read-only query ends there;
///     their sibling `Option<Duration>` would lose the ending sentence.
/// Why:
///     the shared wait stops the whole process tree at a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopAtDeadline({ child, deadlineMilliseconds, refusal });
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::step_output_ceiling_carried_by_the_wait::{
    CeilingWhy,
    carried_by,
};

/// What:
///  `CAPTURE_LIMIT_BYTES` is the largest count of bytes one captured stream may produce.
/// Why:
///  `native-verification-process.ts` refuses a stream past 64 MiB,
///  and the shared limit keeps that number in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 67_108_864;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 67_108_864;

/// What:
///  `TMPDIR` is the temporary directory variable `podman build` receives.
/// Why:
///  buildah's build-context overlay needs shared memory on an overlay root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.TMPDIR = '/dev/shm';
/// ```
pub const TMPDIR_VARIABLE: &str = "TMPDIR";
/// What:
///  `PODMAN_BUILD_TEMP_DIRECTORY` is the shared-memory directory a build uses.
/// Why:
///  the captured host path is `/dev/shm` and must stay exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PODMAN_BUILD_TEMP_DIRECTORY = '/dev/shm';
/// ```
pub const PODMAN_BUILD_TEMP_DIRECTORY: &str =
    crate::container_image_base_image_constants::PODMAN_BUILD_TEMP_DIRECTORY;

/// What:
///  `CommandRequest` holds one complete command and its execution options.
///  Its siblings are a tuple (would hide which slice is arguments)
///  and owned strings (would force every caller to clone).
/// Why:
///  every base image query passes program,
///  arguments,
///  capture mode,
///  environment and optional deadline as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRequest = {
///   command: string;
///   args: readonly string[];
///   capture: boolean;
///   allowFailure: boolean;
///   env?: NodeJS.ProcessEnv;
///   deadlineMilliseconds?: number;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct CommandRequest<'request> {
    /// Executable to start.
    pub program: &'request str,
    /// Complete argument array passed without a shell.
    pub args: &'request [String],
    /// Whether both output streams are captured for the caller.
    pub capture: bool,
    /// Whether a nonzero exit is evidence rather than a refusal.
    pub allow_failure: bool,
    /// Explicit child environment,
    /// or nothing to inherit this process's environment.
    pub environment: Option<&'request BTreeMap<String, String>>,
    /// How long the command may run before its tree is stopped,
    /// or nothing for no bound.
    pub deadline: Option<Duration>,
}

/// What:
///  `CommandOutcome` is how one command ended and what it printed.
///  Its siblings are `std::process::Output` (has no TypeScript signal name)
///  and a result-only record (would lose the status a caller inspects).
/// Why:
///  callers inspect zero and nonzero statuses and print the two captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    /// Exit code when the child exited by itself.
    pub status: Option<i32>,
    /// Signal name such as `SIGKILL` when a signal ended the child.
    pub signal: Option<String>,
    /// Captured standard output text,
    /// empty when output was inherited.
    pub stdout: String,
    /// Captured standard error text,
    /// empty when output was inherited.
    pub stderr: String,
}

/// What:
///  `CommandOutcome` renders its status and signal words.
/// Why:
///  refusal sentences spell absent values as `none` exactly as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.status ?? 'none'); outcome.signal ?? 'none';
/// ```
impl CommandOutcome {
    /// What:
    ///  Returns the exit status text or `none`.
    /// Why:
    ///  a signalled or unstarted child has no status number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(outcome.status ?? 'none')
    /// ```
    pub fn status_text(&self) -> String {
        // What: `match` extracts the optional code or uses the captured word.
        // Why:  Refusal messages quote the exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(this.status ?? 'none');
        // ```
        return match self.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
    }

    /// What:
    ///  Returns the signal name or `none`.
    /// Why:
    ///  a child that exited by itself has no signal name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome.signal ?? 'none'
    /// ```
    pub fn signal_text(&self) -> String {
        // What: `match` borrows the optional signal name or uses the captured word.
        // Why:  Refusal messages quote the exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.signal ?? 'none';
        // ```
        return match self.signal.as_deref() {
            Some(name) => name.to_owned(),
            None => String::from("none"),
        };
    }
}

/// What:
///  Maps a Unix signal number to the name Node reports.
/// Why:
///  the TypeScript's `signalCode` is a name such as `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode // 'SIGTERM'
/// ```
fn signal_name(number: i32) -> String {
    // What: `match` maps the common signals and falls back to the number.
    // Why:  the named signals are what a stopped child reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return SIGNAL_NAMES[number] ?? `SIG${number}`;
    // ```
    return match number {
        1 => String::from("SIGHUP"),
        2 => String::from("SIGINT"),
        3 => String::from("SIGQUIT"),
        6 => String::from("SIGABRT"),
        9 => String::from("SIGKILL"),
        13 => String::from("SIGPIPE"),
        15 => String::from("SIGTERM"),
        other => format!("SIG{other}"),
    };
}

/// What:
///  Returns this process's environment with one variable replaced.
/// Why:
///  a build environment is the parent's environment plus `TMPDIR=/dev/shm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { ...process.env, TMPDIR: PODMAN_BUILD_TEMP_DIRECTORY };
/// ```
pub fn process_environment_with(
    name: &str,
    value: &str,
) -> BTreeMap<String, String> {
    // What: `BTreeMap::from_iter` owns every string variable of this process.
    // Why:  A command receives an exact map rather than reading globals later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { ...process.env };
    // ```
    let mut environment: BTreeMap<String, String> =
        std::env::vars().collect::<BTreeMap<String, String>>();
    // What: `.insert` replaces one variable for the child only.
    // Why:  buildah reads TMPDIR from the child's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment[name] = value;
    // ```
    environment.insert(name.to_owned(), value.to_owned());
    // What: returns the owned map by value.
    // Why:  The caller passes it to a command after this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return environment;
    // ```
    return environment;
}

/// What:
///  Builds the step name a refusal prints for one command.
/// Why:
///  `runCommand` names a command by its program and first argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args[0] === undefined ? command : `${command} ${args[0]}`
/// ```
fn step_name_of(
    program: &str,
    args: &[String],
) -> String {
    // What: `first` borrows the optional first argument.
    // Why:  A command with no arguments is named by its program alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = args[0];
    // ```
    let first: Option<&String> = args.first();
    // What: `match` picks the two-word or one-word step name.
    // Why:  Refusal sentences keep the captured spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return first === undefined ? program : `${program} ${first}`;
    // ```
    return match first {
        Some(word) => format!("{program} {word}"),
        None => program.to_owned(),
    };
}

/// What:
///  Builds the deadline refusal sentence for one step.
/// Why:
///  `stopAtDeadline` names the step,
///  the bound in milliseconds and that the whole tree was stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${step} was still running after ${String(bound)} ms, the bound it is given, so it and everything it started were stopped.`
/// ```
fn deadline_refusal(
    step: &str,
    deadline: Duration,
) -> BaseImageCommandError {
    // What: `as_millis` renders the whole millisecond bound.
    // Why:  The sentence quotes the same integer the caller gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = deadlineMilliseconds;
    // ```
    let bound: u128 = deadline.as_millis();
    // What: `BaseImageCommandError::stopped_at_deadline` wraps the sentence.
    // Why:  The fuzz base image catches this shape rather than a registry failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new CommandStoppedAtItsDeadlineError(sentence);
    // ```
    return BaseImageCommandError::stopped_at_deadline(format!(
        "{step} was still running after {bound} ms, the bound it is given, so it and everything it started were stopped."
    ));
}

/// Run one captured command through the capped bounded runner.
///
/// What:
///  converts the request's optional deadline and environment,
///  reads both streams with the production capture limit,
///  and maps the bounded runner's failures to the base-image refusal names.
/// Why:
///  the TypeScript capture limit stops a writer while it still runs,
///  and the shared base-image outcome shape must stay unchanged.
///
async fn run_captured_command(
    request: &CommandRequest<'_>,
    step: &str,
) -> Result<CommandOutcome, BaseImageCommandError> {
    let deadline_milliseconds: Option<u64> = request
        .deadline
        .map(|deadline| return u64::try_from(deadline.as_millis()).unwrap_or(u64::MAX));
    let options = BoundedProgramOptions {
        program: request.program.to_string(),
        args: request.args.to_vec(),
        environment: request.environment.cloned(),
        working_directory: None,
        capture: true,
        capture_limit_bytes: CAPTURE_LIMIT_BYTES,
        deadline_milliseconds,
    };
    let result: Result<CommandOutcome, BaseImageCommandError> =
        match run_bounded_program_options(options).await {
            Ok(outcome) => {
                let converted = CommandOutcome {
                    status: outcome.status,
                    signal: outcome.signal.map(signal_name),
                    stdout: outcome.stdout,
                    stderr: outcome.stderr,
                };
                if !request.allow_failure && converted.status != Some(0) {
                    Err(BaseImageCommandError::native_verification(format!(
                        "{step} failed (status {}, signal {}). {}",
                        converted.status_text(),
                        converted.signal_text(),
                        converted.stderr
                    )))
                } else {
                    Ok(converted)
                }
            }
            Err(GateChildBoundedError::TimedOut {
                ..
            }) => match request.deadline {
                Some(deadline) => Err(deadline_refusal(step, deadline)),
                None => Err(BaseImageCommandError::native_verification(format!(
                    "{step} could not start or its output could not be read."
                ))),
            },
            Err(GateChildBoundedError::Overflow {
                limit_bytes,
                ..
            }) => Err(BaseImageCommandError::native_verification(format!(
                "{step} produced more than {limit_bytes} bytes on one output stream."
            ))),
            Err(GateChildBoundedError::Refused {
                ..
            }) => Err(BaseImageCommandError::native_verification(format!(
                "{step} could not start or its output could not be read."
            ))),
        };
    return result;
}

/// What:
///  Runs one command to its end or its deadline and returns its outcome.
/// Why:
///  A single async body serves both captured and inherited commands,
///  and the public wrapper builds a small runtime for synchronous callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand(request: CommandRequest): Promise<CommandOutcome>
/// ```
async fn run_command_awaiting(
    request: &CommandRequest<'_>
) -> Result<CommandOutcome, BaseImageCommandError> {
    // What: `step` is the program and first argument a refusal names.
    // Why:  Every start,
    //  capture and nonzero refusal uses the same step text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = args[0] === undefined ? command : `${command} ${args[0]}`;
    // ```
    let step: String = step_name_of(request.program, request.args);
    if request.capture {
        return run_captured_command(request, step.as_str()).await;
    }
    // What: `command` builds the child without a shell.
    // Why:  Each argument reaches the program whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(request.command);
    // ```
    let mut command: Command = Command::new(request.program);
    // What: `.args` adds the complete argument array.
    // Why:  No shell ever interprets an argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(request.args);
    // ```
    command.args(request.args);
    // What: `if` checks whether this inherited-output command has a deadline.
    // Why:  The TypeScript gives a command its own process group only when a deadline can stop it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.deadline !== undefined) command.processGroup(0);
    // ```
    if request.deadline.is_some() {
        // What: `.process_group(0)` makes the child lead a new process group.
        // Why:  A deadline stop then reaches the helpers the command started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // detached: true
        // ```
        command.process_group(0);
    }
    // What: `match` selects inherited or ignored standard input.
    // Why:  A captured command ignores standard input as the TypeScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdin(request.capture ? 'ignore' : 'inherit');
    // ```
    match request.capture {
        true => {
            // What: `.stdin(Stdio::null())` gives the child an empty input.
            // Why:  A captured command must not read the caller's terminal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stdio: ['ignore', 'pipe', 'pipe']
            // ```
            command.stdin(Stdio::null());
        }
        false => {
            // What: `.stdin(Stdio::inherit())` passes the caller's standard input through.
            // Why:  An inherited command keeps the TypeScript's `stdio: 'inherit'` behavior.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stdio: 'inherit'
            // ```
            command.stdin(Stdio::inherit());
        }
    }
    // What: `if let Some` installs an explicit environment on the child.
    // Why:  A caller can isolate a fixture without changing process state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.env !== undefined) command.env = request.env;
    // ```
    if let Some(environment) = request.environment {
        // What: `.env_clear` removes the inherited environment first.
        // Why:  The explicit pairs are the whole child environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = {};
        // ```
        command.env_clear();
        // What: `for` copies every explicit pair to the child.
        // Why:  The command sees exactly the map the caller supplied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, value] of Object.entries(environment)) command.env(name, value);
        // ```
        for (name, value) in environment {
            // What: `.env` sets one variable for this child only.
            // Why:  This process's environment stays untouched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.env(name, value);
            // ```
            command.env(name, value);
        }
    }
    // What: `pipes` holds captured stream read ends when capture is requested.
    // Why:  Pipes are attached before the start so a failure leaves no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pipes = request.capture ? await attachPipes(command) : undefined;
    // ```
    let pipes = match request.capture {
        true => {
            // What: `match` maps the await result to the optional pipes.
            // Why:  A refused pipe attaches nothing and starts nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const attached = await attachPipes(command);
            // ```
            match attach_pipes_awaiting(&mut command).await {
                Ok(attached) => Some(attached),
                Err(_error) => {
                    // What: returns the captured start refusal.
                    // Why:  The shared runner reports a command that could not start.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw new NativeVerificationError(`${step} could not start or its output could not be read.`);
                    // ```
                    return Err(BaseImageCommandError::native_verification(
                        format!("{step} could not start or its output could not be read."),
                    ));
                }
            }
        }
        false => None,
    };
    // What: `child` is the started process owned by the shared retry start.
    // Why:  A start refused for lack of processes is retried within its budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = await spawn(command);
    // ```
    let child = match spawn_retrying_without_blocking(&mut command).await {
        Ok(started) => started,
        Err(_error) => {
            // What: returns the captured start refusal.
            // Why:  The refusal names the step rather than a raw OS error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`${step} could not start or its output could not be read.`);
            // ```
            return Err(BaseImageCommandError::native_verification(
                format!("{step} could not start or its output could not be read."),
            ));
        }
    };
    // What: `output` holds the status and any captured bytes.
    // Why:  Both capture modes end through the shared watch library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await waitFor(child);
    // ```
    let output: std::process::Output = match pipes {
        Some(open) => {
            // What: `release_write_ends` drops the command's copies of the pipe write ends.
            // Why:  The readers see end of file only when every write end closes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // releaseWriteEnds(command);
            // ```
            release_write_ends(&mut command);
            // What: `ceiling` carries a deadline into the captured wait.
            // Why:  The shared wait ends the whole process tree at the bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ceiling = deadline === undefined ? undefined : carriedBy(deadline);
            // ```
            let ceiling = request
                .deadline
                .map(|deadline| return carried_by(deadline, CeilingWhy::TheQueryIsBounded));
            // What: `read` awaits both pipes and the child's exit.
            // Why:  A command that fills a pipe cannot deadlock the wait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const output = await pipes.readUntilTheChildEnds(child, step, ceiling);
            // ```
            let read = open.read_until_the_child_ends_awaiting(
                child,
                step.as_str(),
                ceiling,
            ).await;
            // What: `match` turns a timeout or read failure into the captured refusal.
            // Why:  A deadline ending must stay distinguishable from a registry failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (read instanceof CommandStoppedAtItsDeadlineError) throw read;
            // ```
            match read {
                Ok(finished) => finished,
                Err(error) => {
                    // What: `deadline` borrows the requested bound when present.
                    // Why:  Only a requested deadline may produce its refusal sentence.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (request.deadline !== undefined && error.kind === TimedOut) throw deadlineRefusal(step, request.deadline);
                    // ```
                    if let Some(deadline) = request.deadline
                        && error.kind() == std::io::ErrorKind::TimedOut
                    {
                        // What: returns the deadline refusal for this step.
                        // Why:  The caller tells it apart from a failed command.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // throw new CommandStoppedAtItsDeadlineError(refusal);
                        // ```
                        return Err(deadline_refusal(step.as_str(), deadline));
                    }
                    // What: returns the could-not-run refusal.
                    // Why:  An unexpected read or wait failure is never an exit status.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw new NativeVerificationError(`${step} could not start or its output could not be read.`);
                    // ```
                    return Err(BaseImageCommandError::native_verification(
                        format!("{step} could not start or its output could not be read."),
                    ));
                }
            }
        }
        None => {
            // What: `owned` adopts the started child for the runtime wait.
            // Why:  Ending or reaping the child uses the shared tree stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const owned = adopt(child);
            // ```
            let mut owned = adopt(child);
            // What: `status` is the exit status collected from the wait.
            // Why:  The two branches below differ only in whether a deadline bounds it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let status;
            // ```
            let status: std::process::ExitStatus = match request.deadline {
                Some(deadline) => {
                    // What: `tokio::time::timeout` bounds the shared wait.
                    // Why:  A command without pipes still stops its tree at the deadline.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await withTimeout(owned.wait(), deadline)
                    // ```
                    match tokio::time::timeout(deadline, owned.wait()).await {
                        Ok(waited) => {
                            // What: `match` unwraps the wait result or reports the refusal.
                            // Why:  Only a real exit status continues to the outcome check.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const status = waited;
                            // ```
                            match waited {
                                Ok(exit_status) => exit_status,
                                Err(_error) => {
                                    // What: returns the could-not-run refusal.
                                    // Why:  A wait error is not an exit status.
                                    //
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // throw new NativeVerificationError(`${step} could not start or its output could not be read.`);
                                    // ```
                                    return Err(BaseImageCommandError::native_verification(
                                        format!("{step} could not start or its output could not be read."),
                                    ));
                                }
                            }
                        }
                        Err(_elapsed) => {
                            // What: `end_with_the_processes_it_started` stops the tree and reaps its leader.
                            // Why:  A deadline must leave no descendant running.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // stopProcessGroup(child);
                            // ```
                            let _left_running: bool = owned.end_with_the_processes_it_started();
                            // What: returns the deadline refusal.
                            // Why:  The caller decides whether a local copy lets it continue.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // throw new CommandStoppedAtItsDeadlineError(refusal);
                            // ```
                            return Err(deadline_refusal(step.as_str(), deadline));
                        }
                    }
                }
                None => {
                    // What: awaits the child without a bound.
                    // Why:  The TypeScript gives no bound where the caller names none.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const waited = await owned.wait();
                    // ```
                    match owned.wait().await {
                        Ok(exit_status) => exit_status,
                        Err(_error) => {
                            // What: returns the could-not-run refusal.
                            // Why:  A wait error is not an exit status.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // throw new NativeVerificationError(`${step} could not start or its output could not be read.`);
                            // ```
                            return Err(BaseImageCommandError::native_verification(
                                format!("{step} could not start or its output could not be read."),
                            ));
                        }
                    }
                }
            };
            // What: `std::process::Output` carries the status with empty streams.
            // Why:  The common outcome builder below reads both streams as text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { status, stdout: '', stderr: '' };
            // ```
            std::process::Output {
                status,
                stdout: Vec::new(),
                stderr: Vec::new(),
            }
        }
    };
    // What: `overflow` reports whether either stream passed the capture limit.
    // Why:  The TypeScript refuses output past 64 MiB on one stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overflow = output.stdout.length > captureLimitBytes || output.stderr.length > captureLimitBytes;
    // ```
    if output.stdout.len() > CAPTURE_LIMIT_BYTES || output.stderr.len() > CAPTURE_LIMIT_BYTES {
        // What: returns the captured overflow refusal.
        // Why:  A runaway command must fail the step instead of passing silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`${step} produced more than ${String(captureLimitBytes)} bytes on one output stream.`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "{step} produced more than {CAPTURE_LIMIT_BYTES} bytes on one output stream."
        )));
    }
    // What: `outcome` is the decoded status and captured text.
    // Why:  Callers inspect status and stderr together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = { status: child.exitCode, signal: child.signalCode, stdout, stderr };
    // ```
    let outcome: CommandOutcome = match outcome_of(output.status) {
        ChildOutcome::Exited(code) => CommandOutcome {
            status: Some(code),
            signal: None,
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        },
        ChildOutcome::Signaled(signal) => CommandOutcome {
            status: None,
            signal: Some(signal_name(signal)),
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        },
    };
    // What: `if !allow_failure` turns a nonzero or signalled ending into a refusal.
    // Why:  Only callers that inspect failure pass `allow_failure`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!allowFailure && outcome.status !== 0) throw new NativeVerificationError(...);
    // ```
    if !request.allow_failure && outcome.status != Some(0) {
        // What: returns the captured failure sentence with the child's stderr.
        // Why:  A failed step names its status,
        //  signal and printed refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`${step} failed (status ${status}, signal ${signal}). ${stderr}`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "{step} failed (status {}, signal {}). {}",
            outcome.status_text(),
            outcome.signal_text(),
            outcome.stderr
        )));
    }
    // What: returns the finished outcome.
    // Why:  The caller reads its status and captured streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome;
    // ```
    return Ok(outcome);
}

/// What:
///  Runs one command synchronously through a current-thread tokio runtime.
/// Why:
///  The base image CLI functions are synchronous entry points around the shared runtime wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand(request): Promise<CommandOutcome>
/// ```
pub fn run_command(
    request: &CommandRequest<'_>
) -> Result<CommandOutcome, BaseImageCommandError> {
    // What: `Builder::new_current_thread` creates the runtime builder for one command.
    // Why:  The command waits through the runtime instead of blocking a worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = createRuntime();
    // ```
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(built) => built,
        Err(error) => {
            // What: returns a could-not-run refusal when the runtime cannot start.
            // Why:  No child was started when the runtime itself fails.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`could not start or its output could not be read: ${error}`);
            // ```
            return Err(BaseImageCommandError::native_verification(format!(
                "could not start a runtime: {error}"
            )));
        }
    };
    // What: `block_on` awaits the command future to completion.
    // Why:  The synchronous caller receives the captured outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runtime.run(runCommandAwaiting(request));
    // ```
    return runtime.block_on(run_command_awaiting(request));
}

/// What:
///  Writes one text to a caller's output sink.
/// Why:
///  command lines and warnings must be capturable in tests without touching global output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sink.write(text);
/// ```
pub fn write_text(
    sink: &mut dyn std::io::Write,
    text: &str,
) -> Result<(), BaseImageCommandError> {
    // What: `match` maps a sink write failure to an ordinary Error shape.
    // Why:  A closed sink is not a verification refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sink.write(text);
    // ```
    return match sink.write_all(text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => {
            // What: returns the sink failure text.
            // Why:  The caller reports it as a plain Error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(BaseImageCommandError::other(format!(
                "could not write output: {error}"
            )))
        }
    };
}

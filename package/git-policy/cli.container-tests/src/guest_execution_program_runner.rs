//! What:
//!  The injectable program runner behind every guest step command,
//!  and its production implementation over the shared program supervisor.
//! Why:
//!  Guest steps must start complete argument arrays without a shell,
//!  keep both streams in one log,
//!  stop at a bound,
//!  and stop the step's process group when a signal ends the driver.
//!  A typed trait lets tests replay recorded answers without starting them,
//!  while production runs real commands through the accepted supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await spawn(program, argumentWords, { detached: true, stdio: ['pipe', output.fd, output.fd] });
//! ```

// Import the settings for the shared output capture and bounded wait.
// Why: The worker supervisor owns process start, output capture and timing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { outputOfWithinBound } from '@monochromatic-dev/starting-and-watching-programs';
// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

// Import the retrying start so a refused start is retried by the supervisor.
// Why: Starting a step through the supervisor keeps the `EAGAIN` retry contract.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;

// Import the child that awaits its end through a pidfd.
// Why: The wait keeps the child owned until it is reaped, so a ceiling kill
// cannot reach a recycled process number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```

// Import how a finished child ended.
// Why: A signaled child answers minus one, as Node's close event did.
//
// In TS you'd write (pseudocode):
// ```ts
// child.once('close', (status, signal) => status ?? -1);
// ```

// Import the live-step holds so a signal stops a running group.
// Why: A step that is bounded at minutes must not outlive an interrupted driver.
//
// In TS you'd write (pseudocode):
// ```ts
// using watching = keepTheWatchWhileAStepStarts();
// using held = holdTheLiveStep({ child, step });
// ```
use crate::guest_execution_live_steps_process::{
    hold_the_live_step,
    keep_the_watch_while_a_step_starts,
};

// Import the existing step request and answer models.
// Why: These typed records are the shared models every guest helper reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
// ```
use crate::guest_script_step_ending::{
    GuestHostCommandAnswer,
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
    step_text_of,
};

// Import the refusal used by every guest step helper.
// Why: A refused start or wait carries the guest driver error name.
//
// In TS you'd write (pseudocode):
// ```ts
// throw refusalOf({ caught });
// ```
use crate::guest_script_refusal::GuestScriptRefusal;

// Import the Node-compatible POSIX path join for log paths.
// Why: Rust's `Path::join` would replace the folder on an absolute log name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { join } from 'node:path';
// ```
use crate::guest_script_host_paths::join_posix;

// Import the owner-only log mode shared with the guest helpers.
// Why: A step log holds the guest's output and is readable by its owner alone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LOG_FILE_MODE } from './mvm-guest-bounds.ts';
// ```
use crate::guest_options_bounds::LOG_FILE_MODE;

// Import the process builder, its streams and its exit status.
// Why: A command array is built with `Command` and starts with no shell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

// Import `CommandExt` for the child-only process-group setup.
// Why: The `pre_exec` hook sets the child's own group before it execs.
//
// In TS you'd write (pseudocode):
// ```ts
// spawn(program, args, { detached: true });
// ```
use std::os::unix::process::CommandExt;

// Import the owner-only mode option for opening a step log.
// Why: `OpenOptionsExt::mode` states the mode a new log receives.
//
// In TS you'd write (pseudocode):
// ```ts
// open(path, 'w', LOG_FILE_MODE);
// ```
use std::os::unix::fs::OpenOptionsExt;

// Import file opening, reading and writing for step logs.
// Why: Every step appends both streams to its own named log file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { open } from 'node:fs/promises';
// ```
use std::fs::OpenOptions;

// Import the process calls that kill a timed-out process group.
// Why: At its bound the whole group ends, not only its leader.
//
// In TS you'd write (pseudocode):
// ```ts
// process.kill(-pid, 'SIGKILL');
// ```

// Import the duration type for the ceiling.
// Why: The supervisor takes a `Duration`, not raw milliseconds.
//
// In TS you'd write (pseudocode):
// ```ts
// const timeout = new AbortController();
// ```
use std::time::Duration;

use crate::guest_execution_program_runner_wait::{
    StepEnd,
    status_of_step_end,
    wait_for_a_grouped_child,
};

/// What:
///  What one host query printed, how it ended and whether its bound stopped it.
///  `String` owns the two stream texts because the command's files are gone
///  after the wait, and `Option<String>` keeps the absent start problem distinct.
/// Why:
///  `answerOfHostCommand` tells a failed start, a failed exit and a timeout apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestHostCommandOutcome {
    /// The exit code, or minus one when signaled, timed out or never started.
    pub status: i32,
    /// What the command wrote to standard output.
    pub stdout: String,
    /// What the command wrote to standard error.
    pub stderr: String,
    /// Whether its bound stopped it instead of it ending by itself.
    pub timed_out: bool,
    /// Why it never ran when it never did.
    pub problem: Option<String>,
}

impl GuestHostCommandOutcome {
    /// The older answer record carrying only the status and standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ({ status: outcome.status, stdout: outcome.stdout });
    /// ```
    pub fn as_host_answer(&self) -> GuestHostCommandAnswer {
        // Copy the two fields the existing host-answer model carries.
        // Why: Existing detached log helpers take that smaller record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: outcome.status, stdout: outcome.stdout };
        // ```
        return GuestHostCommandAnswer {
            status: self.status,
            stdout: self.stdout.clone(),
        };
    }
}

/// What:
///  The four program-running operations every guest step needs.
///  Each method takes its existing typed request record.
/// Why:
///  Host commands, required steps, quiet steps, visible steps and host queries
///  share one seam, so the production supervisor and test fakes replace each
///  other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ProgramRunner { runStep(req); runQuiet(req); runVisible(req); runHost(req); }
/// ```
pub trait ProgramRunner {
    /// Run one step with both streams in its named log.
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal>;

    /// Run one step whose output a run does not read.
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal>;

    /// Run one step whose output belongs on the caller's terminal.
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal>;

    /// Run one host query and capture both streams.
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal>;
}

/// What:
///  The production runner that starts commands through the shared supervisor.
///  `environment` replaces the child's environment when present, for fixtures
///  that inject stand-in programs without changing this process's variables.
/// Why:
///  Real runs inherit the caller's environment; tests give a child a disposable
///  PATH and stand-in folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SupervisorProgramRunner { program; environment; }
/// ```
#[derive(Clone, Debug, Default)]
pub struct SupervisorProgramRunner {
    /// The complete child environment, or absent to inherit this process's.
    environment: Option<Vec<(String, String)>>,
}

impl SupervisorProgramRunner {
    /// Build the production runner, which inherits this process's environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisorProgramRunner();
    /// ```
    pub fn new() -> Self {
        // Start with no environment override.
        // Why: A real driver's children inherit its environment as before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { environment: undefined };
        // ```
        return Self {
            environment: None,
        };
    }

    /// Build a runner whose children receive exactly these variables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisorProgramRunner({ environment });
    /// ```
    pub fn with_environment(environment: Vec<(String, String)>) -> Self {
        // Store the complete child environment.
        // Why: A fixture isolates HOME and PATH in the child alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { environment };
        // ```
        return Self {
            environment: Some(environment),
        };
    }

    /// Build one command with its arguments and child-only environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const child = spawn(program, args, { env });
    /// ```
    fn command_of(
        &self,
        program: &str,
        argument_words: &[String],
    ) -> Command {
        // Start the process builder from the program word.
        // Why: No argument passes through a shell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program, [...argumentWords]);
        // ```
        let mut command: Command = Command::new(program);
        command.args(argument_words);
        if let Some(environment) = self.environment.as_ref() {
            // Clear and set every variable when the runner was given one.
            // Why: Inherited session values must not leak into a fixture child.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.env = environment;
            // ```
            command.env_clear();
            for (name, value) in environment {
                command.env(name, value);
            }
        }
        return command;
    }

    /// Put one child in a process group of its own before it execs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawn(program, args, { detached: true });
    /// ```
    fn put_in_its_own_group(command: &mut Command) {
        // Set the child's group to its own process number at exec time.
        // Why: A group stop reaches every helper the step starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // detached: true calls setsid; setpgid gives one group without a session.
        // ```
        // SAFETY: `setpgid` and error conversion are async-signal-safe; no memory of the parent is touched.
        unsafe {
            command.pre_exec(|| {
                rustix::process::setpgid(None, None)
                    .map_err(std::io::Error::from)?;
                return Ok(());
            });
        }
    }
}

impl ProgramRunner for SupervisorProgramRunner {
    /// Run one step with both streams appended to one owner-only log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runStepCommand({ logDirectory, program, argumentWords, log, timeoutMilliseconds });
    /// ```
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Open the log with truncation and owner-only mode, then start the child.
        // Why: Both streams land in the same file and each call opens it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await open(join(logDirectory, log), 'w', LOG_FILE_MODE);
        // const child = spawn(program, argumentWords, { detached: true, stdio: ['pipe', output.fd, output.fd] });
        // ```
        let log_path: String = join_posix(&[
            request.log_directory.clone(),
            request.log.clone(),
        ]);
        let output_file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(LOG_FILE_MODE)
            .open(log_path.as_str())
        {
            Ok(opened) => opened,
            Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
        };
        let error_file = match output_file.try_clone() {
            Ok(cloned) => cloned,
            Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
        };
        let mut command: Command =
            self.command_of(request.program.as_str(), request.argument_words.as_slice());
        command.stdin(Stdio::piped());
        command.stdout(Stdio::from(output_file));
        command.stderr(Stdio::from(error_file));
        SupervisorProgramRunner::put_in_its_own_group(&mut command);
        let watching = keep_the_watch_while_a_step_starts();
        let spawned = command.spawn_retrying();
        let child: Child = match spawned {
            Ok(started) => started,
            Err(error) => {
                drop(watching);
                return Err(GuestScriptRefusal::plain(error.to_string()));
            }
        };
        let step_text: String = step_text_of(&request.program, request.argument_words.as_slice());
        let held = hold_the_live_step(child.id(), step_text);
        let waited: Result<StepEnd, std::io::Error> =
            wait_for_a_grouped_child(child, request.timeout_milliseconds);
        drop(held);
        drop(watching);
        return match waited {
            Ok(ending) => Ok(status_of_step_end(ending)),
            Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
        };
    }

    /// Run one step with its output discarded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runQuietStepCommand({ program, argumentWords, timeoutMilliseconds });
    /// ```
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Start the child with null output streams and one process group.
        // Why: A detached launcher prints nothing a run reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program, argumentWords, { stdio: ['pipe', 'ignore', 'ignore'], detached: true });
        // ```
        let mut command: Command =
            self.command_of(request.program.as_str(), request.argument_words.as_slice());
        command.stdin(Stdio::piped());
        command.stdout(Stdio::null());
        command.stderr(Stdio::null());
        SupervisorProgramRunner::put_in_its_own_group(&mut command);
        let watching = keep_the_watch_while_a_step_starts();
        let spawned = command.spawn_retrying();
        let child: Child = match spawned {
            Ok(started) => started,
            Err(error) => {
                drop(watching);
                return Err(GuestScriptRefusal::plain(error.to_string()));
            }
        };
        let step_text: String = step_text_of(&request.program, request.argument_words.as_slice());
        let held = hold_the_live_step(child.id(), step_text);
        let waited: Result<StepEnd, std::io::Error> =
            wait_for_a_grouped_child(child, request.timeout_milliseconds);
        drop(held);
        drop(watching);
        return match waited {
            Ok(ending) => Ok(status_of_step_end(ending)),
            Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
        };
    }

    /// Run one step with its output on the caller's own terminal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runVisibleStepCommand({ program, argumentWords, timeoutMilliseconds });
    /// ```
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Start the child with inherited streams in one process group.
        // Why: A recipe step prints progress to the person watching it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program, argumentWords, { stdio: 'inherit', detached: true });
        // ```
        let mut command: Command =
            self.command_of(request.program.as_str(), request.argument_words.as_slice());
        command.stdin(Stdio::inherit());
        command.stdout(Stdio::inherit());
        command.stderr(Stdio::inherit());
        SupervisorProgramRunner::put_in_its_own_group(&mut command);
        let watching = keep_the_watch_while_a_step_starts();
        let spawned = command.spawn_retrying();
        let child: Child = match spawned {
            Ok(started) => started,
            Err(error) => {
                drop(watching);
                return Err(GuestScriptRefusal::plain(error.to_string()));
            }
        };
        let step_text: String = step_text_of(&request.program, request.argument_words.as_slice());
        let held = hold_the_live_step(child.id(), step_text);
        let waited: Result<StepEnd, std::io::Error> =
            wait_for_a_grouped_child(child, request.timeout_milliseconds);
        drop(held);
        drop(watching);
        return match waited {
            Ok(ending) => Ok(status_of_step_end(ending)),
            Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
        };
    }

    /// Run one host query through the supervisor's captured bounded run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand({ program, args, deadlineMilliseconds });
    /// ```
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        // Start with captured streams and map a timeout or failed start to the answer.
        // Why: A caller telling an answer from a failure reads status, both streams and problem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const done = await execFile(program, args, { timeout, killSignal: 'SIGKILL' });
        // ```
        let mut command: Command = self.command_of(request.program.as_str(), request.args.as_slice());
        command.stdin(Stdio::null());
        let limit: Duration =
            Duration::from_millis(u64::try_from(request.timeout_milliseconds).unwrap_or(0));
        let watched = output_of_within_bound(&mut command, limit);
        return match watched {
            Ok(done) => Ok(GuestHostCommandOutcome {
                status: done.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(done.stdout.as_slice()).into_owned(),
                stderr: String::from_utf8_lossy(done.stderr.as_slice()).into_owned(),
                timed_out: false,
                problem: None,
            }),
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
                Ok(GuestHostCommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: true,
                    problem: None,
                })
            }
            Err(error) => Ok(GuestHostCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(error.to_string()),
            }),
        };
    }
}

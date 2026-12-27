//! What:
//!  The typed captured-command integration shared by the Podman,
//!  image-lookup,
//!  cargo-list and unit-start modules.
//! Why:
//!  Every caller runs a program without a shell,
//!  can replace the whole environment,
//!  and reads the exit status,
//!  signal and captured streams.
//!  Production execution goes through the shared program-watching library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runCaptured } from './run-captured.ts';
//! ```

/// Import the failure carrier for program-start and unexpected failures.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the async program runner that awaits children through pidfds.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of;
/// Import the child outcome enum and its status reader.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// Import adopting of a started child so the runtime waits without a thread.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
/// Import the start retry that rides out a temporary process shortage.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Import the ordered environment map used for a replaced environment.
use std::collections::BTreeMap;
/// Import the boxed future type the integration trait returns.
use std::future::Future;
/// Import the pinned box used by the object-safe future return.
use std::pin::Pin;
/// Import process construction and stream configuration.
use std::process::{
    Command,
    Stdio,
};
/// Import the signal constants used to name a terminating signal.
use rustix::process::Signal;

/// What:
///  Exit status reported when a signal ended the program,
///  matching Node's child-process reporting.
/// Why:
///  The TypeScript runner returned status one when the child ended by signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalStatus = 1;
/// ```
const SIGNAL_EXIT_STATUS: i32 = 1;

/// What:
///  `CapturedResult` is what one finished program call left behind.
///  `String` owns the signal name and captured streams because they outlive the call;
///  status is `i32`,
///  the signed width of process exit codes and signals.
/// Why:
///  Podman,
///  image inspection and cargo listing inspect the same result shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedResult = { status: number; signal: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedResult {
    /// Exit code,
    /// or one when a signal ended the call.
    pub status: i32,
    /// Signal name such as `SIGKILL`,
    /// or empty when the call exited normally.
    pub signal: String,
    /// Captured standard output,
    /// empty when streams were inherited.
    pub stdout: String,
    /// Captured standard error,
    /// empty when streams were inherited.
    pub stderr: String,
}

/// What:
///  `CommandCall` is one program invocation without a shell.
///  `args` owns the argument words because a concurrent or deferred call may outlive the caller;
///  `environment` is `Some` when the caller replaces the whole environment.
/// Why:
///  Production and inert test runners receive one typed call record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandCall = {
///   program: string;
///   args: readonly string[];
///   capture: boolean;
///   environment?: Readonly<Record<string, string>>;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandCall {
    /// Executable name or path.
    pub program: String,
    /// Arguments passed one by one.
    pub args: Vec<String>,
    /// True to capture stdout and stderr,
    /// false to inherit the caller's streams.
    pub capture: bool,
    /// Whole replacement environment,
    /// or absent to inherit the parent's.
    pub environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `CommandRunner` is the injection seam for starting a program and awaiting its end.
///  Its method returns a pinned boxed future so trait objects can be injected while the
///  future borrows the runner for the length of the call.
/// Why:
///  Tests replay captured results with inert stand-ins while production uses the shared runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CommandRunner { run(call: CommandCall): Promise<CapturedResult> }
/// ```
pub trait CommandRunner: Send {
    /// Run one call and answer its captured result.
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>>;
}

/// What:
///  `SharedCommandRunner` runs a call through the repository's shared program-watching library.
/// Why:
///  Production callers start children through one audited runner with process-start retry and pidfd waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedRunner = { run: runCaptured };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SharedCommandRunner;

/// What:
///  `impl CommandRunner for SharedCommandRunner` builds the process and awaits it through the shared library.
/// Why:
///  It is the only production path that starts a host program for these modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCaptured({ program, args, capture, environment })
/// ```
impl CommandRunner for SharedCommandRunner {
    /// What:
    ///  Start the program without a shell and await its end on the runtime.
    /// Why:
    ///  Captured calls read both streams from anonymous files,
    ///  while inherited calls leave the streams in place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const child = spawn(program, args, { stdio: capture ? ['ignore','pipe','pipe'] : 'inherit', env });
    /// const result = await once(child, 'close');
    /// ```
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>>
    {
        return Box::pin(async move {
            // What: Build the standard-library command with its program and arguments.
            // Why: Arguments pass one by one and never through a shell.
            let mut command: Command = Command::new(call.program.as_str());
            command.args(call.args.as_slice());
            // What: Replace the environment when the caller supplied one.
            // Why: Podman inspection must see only the unit's environment.
            if let Some(environment) = call.environment.as_ref() {
                command.env_clear();
                for (name, value) in environment {
                    command.env(name.as_str(), value.as_str());
                }
            }
            // What: Branch on whether streams are captured.
            // Why: capture=false inherits stdio and leaves captured fields empty.
            if call.capture {
                // What: Close standard input so the child cannot wait on terminal input.
                // Why: Node's captured child used 'ignore' for stdin.
                command.stdin(Stdio::null());
                // What: Await the child through the shared runner.
                // Why: A refused start becomes an unexpected error rather than a silent success.
                let output = match output_of(&mut command).await {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(MutationUnitsError::unexpected(
                            "Error",
                            format!("starting {}: {error}", call.program),
                        ));
                    }
                };
                // What: Convert the exit status into status and Node's signal text.
                // Why: A signaled child reports status one and a signal name.
                let (status, signal) = status_and_signal(&output.status);
                // What: Decode the captured bytes with replacement for invalid UTF-8.
                // Why: Node's Buffer.toString('utf8') uses the same replacement character.
                let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
                let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
                return Ok(CapturedResult {
                    status,
                    signal,
                    stdout,
                    stderr,
                });
            }
            // What: Inherit all three streams for a passed-through call.
            // Why: Podman build and attached start print to the caller's terminal.
            command.stdin(Stdio::inherit());
            command.stdout(Stdio::inherit());
            command.stderr(Stdio::inherit());
            // What: Start the child with the shared process-start retry.
            // Why: A temporary refusal must not turn into a failed campaign step.
            let child = match spawn_retrying_without_blocking(&mut command).await {
                Ok(value) => value,
                Err(error) => {
                    return Err(MutationUnitsError::unexpected(
                        "Error",
                        format!("starting {}: {error}", call.program),
                    ));
                }
            };
            // What: Adopt and await the child through its pidfd on the runtime.
            // Why: The wait does not block a worker and reaps the child.
            let mut owned = adopt(child);
            let exit_status = match owned.wait().await {
                Ok(value) => value,
                Err(error) => {
                    return Err(MutationUnitsError::unexpected(
                        "Error",
                        format!("waiting for {}: {error}", call.program),
                    ));
                }
            };
            // What: Report the exit outcome with empty captured streams.
            // Why: Inherited output was never collected for the caller.
            let (status, signal) = status_and_signal(&exit_status);
            return Ok(CapturedResult {
                status,
                signal,
                stdout: String::new(),
                stderr: String::new(),
            });
        });
    }
}

/// What:
///  Convert an exit status into Node's numeric status and signal text.
/// Why:
///  Both captured and inherited calls report a signal the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = typeof code === 'number' ? code : 1;
/// const signal = typeof signal === 'string' ? signal : '';
/// ```
fn status_and_signal(status: &std::process::ExitStatus) -> (i32, String) {
    // What: Read the shared library's exit-or-signal outcome.
    // Why: This keeps signal detection in one already-tested helper.
    return match outcome_of(*status) {
        ChildOutcome::Exited(code) => (code, String::new()),
        ChildOutcome::Signaled(number) => (SIGNAL_EXIT_STATUS, node_signal_name(number)),
    };
}

/// What:
///  `node_signal_name` names a terminating signal the way Node's child process does.
/// Why:
///  Podman failure messages and captured results print `SIGKILL` and similar names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signal // 'SIGKILL'
/// ```
fn node_signal_name(number: i32) -> String {
    // What: List the known POSIX signals with their Node spelling.
    // Why: Comparing raw numbers against named constants avoids bare magic numbers.
    let known: [(&str, Signal); 31] = [
        ("SIGHUP", Signal::HUP),
        ("SIGINT", Signal::INT),
        ("SIGQUIT", Signal::QUIT),
        ("SIGILL", Signal::ILL),
        ("SIGTRAP", Signal::TRAP),
        ("SIGABRT", Signal::ABORT),
        ("SIGBUS", Signal::BUS),
        ("SIGFPE", Signal::FPE),
        ("SIGKILL", Signal::KILL),
        ("SIGUSR1", Signal::USR1),
        ("SIGSEGV", Signal::SEGV),
        ("SIGUSR2", Signal::USR2),
        ("SIGPIPE", Signal::PIPE),
        ("SIGALRM", Signal::ALARM),
        ("SIGTERM", Signal::TERM),
        ("SIGSTKFLT", Signal::STKFLT),
        ("SIGCHLD", Signal::CHILD),
        ("SIGCONT", Signal::CONT),
        ("SIGSTOP", Signal::STOP),
        ("SIGTSTP", Signal::TSTP),
        ("SIGTTIN", Signal::TTIN),
        ("SIGTTOU", Signal::TTOU),
        ("SIGURG", Signal::URG),
        ("SIGXCPU", Signal::XCPU),
        ("SIGXFSZ", Signal::XFSZ),
        ("SIGVTALRM", Signal::VTALARM),
        ("SIGPROF", Signal::PROF),
        ("SIGWINCH", Signal::WINCH),
        ("SIGIO", Signal::IO),
        ("SIGPWR", Signal::POWER),
        ("SIGSYS", Signal::SYS),
    ];
    // What: Walk the known signals once to find the matching number.
    // Why: The table keeps each spelling beside its typed rustix signal constant.
    for (name, signal) in known {
        if signal.as_raw() == number {
            return String::from(name);
        }
    }
    // What: Fall back to the numeric spelling for a signal outside the table.
    // Why: The result still names the signal number when no Node spelling is known here.
    return format!("SIG{number}");
}

//! What:
//!  The command execution seam,
//!  its bounded runner and its outcome record.
//! Why:
//!  Production starts `podman` through the shared process supervisor under a ceiling,
//!  while tests inject recorded command answers without starting any container,
//!  service manager or bus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runCommand({ command, args, capture: true, allowFailure, deadlineMilliseconds });
//! ```

/// What:
///  `ServiceManagerProofError` is the refusal every proof command and parser returns.
///  Its sibling a plain `String` would lose the error class the recorded fixtures compare.
/// Why:
///  a failed start or a nonzero command surfaces as this one typed error through every proof step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `output_of_within_bound` runs one prepared child under a total bound and captures its output.
///  Its sibling the standard library's `output` would wait forever on a hanging command.
/// Why:
///  the proof's podman commands end at a ceiling instead of hanging the whole proof run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  `ExitStatusExt` gives a Unix exit status its `signal` method,
///  the signal number that ended the child.
///  Its sibling `status.code()` answers only a normal exit record.
/// Why:
///  the outcome records the signal number when a child was killed rather than exited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.on('exit', (code, signal) => ...);
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
///  `Command` builds a child from a program path and arguments,
///  and `Stdio` says where its three standard streams point.
///  Their sibling `Child` (a started handle) is not kept beyond the supervised wait.
/// Why:
///  the runner prepares a child whose standard input is a null device before the supervisor starts it.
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
///  `Duration` carries a millisecond bound as a span of time.
///  Its sibling a bare `u64` would not type-check against the supervisor's signature.
/// Why:
///  the shared runner takes its bound as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = new Date(Date.now() + milliseconds);
/// ```
use std::time::Duration;

/// What:
///  `CommandOutcome` is one finished command's exit state and captured streams.
/// Why:
///  The proof checks status and reads trimmed standard output or standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandOutcome {
    /// The exit code,
    /// or absent when a signal ended the child.
    pub status: Option<i32>,
    /// The signal name or description,
    /// or absent when it exited by itself.
    pub signal: Option<String>,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
}

/// What:
///  `ProofCommandRunner` is the seam that starts one program and returns its outcome.
/// Why:
///  Production runs the shared bounded supervisor and tests return scripted command records,
///  so the proof code itself never starts a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ProofCommandRunner { run(program: string, args: string[], deadlineMilliseconds: number): Promise<CommandOutcome>; }
/// ```
pub trait ProofCommandRunner {
    /// Run one program with its argument array under a deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand({ command: program, args, capture: true, deadlineMilliseconds });
    /// ```
    fn run_program(
        &mut self,
        program: &str,
        args: &[String],
        deadline_milliseconds: u64,
    ) -> Result<CommandOutcome, ServiceManagerProofError>;
}

/// What:
///  `program_step_name` names a command by its program and first argument.
/// Why:
///  The TypeScript refusal quotes only that pair so a log stays short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args[0] === undefined ? command : `${command} ${args[0]}`;
/// ```
pub fn program_step_name(
    program: &str,
    args: &[String],
) -> String {
    return match args.first() {
        Some(first) => format!("{program} {first}"),
        None => program.to_owned(),
    };
}

/// What:
///  `RealCommandRunner` starts actual programs through the shared supervisor.
/// Why:
///  The runnable proof commands must not call `std::process::Command::output`
///  or any unbounded wait;
///  this is the one production process path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealCommandRunner { async run(program, args, deadlineMilliseconds) { ... } }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct RealCommandRunner;

/// What:
///  `impl ProofCommandRunner for RealCommandRunner` makes the real supervisor runner usable behind the trait object.
/// Why:
///  the proof commands take a `&mut dyn ProofCommandRunner`,
///  and production hands them this value while tests hand a recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealCommandRunner implements ProofCommandRunner { ... }
/// ```
impl ProofCommandRunner for RealCommandRunner {
    /// What:
    ///  `run_program` starts one program with null input and bounded output capture.
    /// Why:
    ///  Commands run without shell interpretation and end at the supervisor ceiling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const child = spawn(command, [...args], { stdio: ['ignore', 'pipe', 'pipe'] });
    /// ```
    fn run_program(
        &mut self,
        program: &str,
        args: &[String],
        deadline_milliseconds: u64,
    ) -> Result<CommandOutcome, ServiceManagerProofError> {
        let step: String = program_step_name(program, args);
        let mut command: Command = Command::new(program);
        command.args(args);
        command.stdin(Stdio::null());
        let deadline: Duration = Duration::from_millis(deadline_milliseconds);
        match output_of_within_bound(&mut command, deadline) {
            Ok(output) => {
                let status: Option<i32> = output.status.code();
                let signal: Option<String> = output
                    .status
                    .signal()
                    .map(|number| return format!("signal {number}"));
                let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
                let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
                return Ok(CommandOutcome {
                    status,
                    signal,
                    stdout,
                    stderr,
                });
            }
            Err(error) => {
                let message: String = if error.kind() == std::io::ErrorKind::TimedOut {
                    error.to_string()
                } else {
                    format!("{step} could not start or its output could not be read.")
                };
                return Err(ServiceManagerProofError::new(message));
            }
        }
    }
}

/// What:
///  `invoke_bounded_command` calls the runner and applies the allow-failure rule.
/// Why:
///  Both production and tests share the exact failure sentence the TypeScript
///  `runCommand` produces for a nonzero status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!allowFailure && outcome.status !== 0)
///   throw new NativeVerificationError(`${step} failed (status ${outcome.status ?? 'none'}, signal ${outcome.signal ?? 'none'}). ${outcome.stderr}`);
/// ```
pub fn invoke_bounded_command(
    runner: &mut dyn ProofCommandRunner,
    program: &str,
    args: &[String],
    deadline_milliseconds: u64,
    allow_failure: bool,
) -> Result<CommandOutcome, ServiceManagerProofError> {
    let outcome: CommandOutcome = runner.run_program(program, args, deadline_milliseconds)?;
    if !allow_failure && outcome.status != Some(0) {
        let step: String = program_step_name(program, args);
        let status_text: String = match outcome.status {
            Some(status) => status.to_string(),
            None => String::from("none"),
        };
        let signal_text: &str = outcome.signal.as_deref().unwrap_or("none");
        return Err(ServiceManagerProofError::new(format!(
            "{step} failed (status {status_text}, signal {signal_text}). {}",
            outcome.stderr
        )));
    }
    return Ok(outcome);
}

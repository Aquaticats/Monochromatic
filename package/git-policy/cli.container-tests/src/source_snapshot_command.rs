//! What:
//!  The bounded command runner the snapshot ports use for Cargo and tar.
//! Why:
//!  The TypeScript runner starts a complete argument array without a shell,
//!  captures both streams,
//!  and throws `NativeVerificationError` with the command's step word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runCommand } from './native-verification-process.ts';
//! ```

/// What:
///  `SourceSnapshotError` is the typed refusal returned by the runner.
/// Why:
///  Exact refusal sentences and names are compared with the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// What:
///  `CARGO_QUERY_BOUND` is the package's measured ten-minute Cargo command bound.
/// Why:
///  The supervisor waits through a bounded ceiling,
///  and reusing the existing bound avoids inventing a new shipped limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const bound = 600_000;
/// ```
use crate::sidecar_locks_cargo::CARGO_QUERY_BOUND;
/// What:
///  `output_of_within_bound` starts a command and reads its output through the shared supervisor.
/// Why:
///  Program control must use `starting-and-watching-programs` only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { spawn } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  `signal_name` turns a terminating signal number into Node's `SIGTERM`-style name.
/// Why:
///  The refusal sentence names a signal as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;

/// What:
///  Spells one signal number for a refusal,
///  falling back to `SIG<number>` for a number the shared table does not name.
/// Why:
///  The captured refusal sentence always names the signal.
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
/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// What:
///  `ExitStatusExt` exposes the signal number when a signal ended a child.
/// Why:
///  The refusal sentence names a signal as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.signalCode;
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  Programs and working directories are passed without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
/// What:
///  `Command` builds a process from an argument array without a shell.
/// Why:
///  The fixture arguments include shell metacharacters that must stay single arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(command, args, { cwd, env });
/// ```
use std::process::Command;
/// What:
///  `Stdio` selects the null input stream.
/// Why:
///  A captured child never waits on the caller's terminal input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stdio: ['ignore', 'pipe', 'pipe'];
/// ```
use std::process::Stdio;

/// What:
///  `CommandOutput` holds the captured streams and exit code of one step.
/// Why:
///  Cargo output parsing and refusal construction read these fields after the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutput {
    /// Exit code when the process exited by itself.
    pub status: Option<i32>,
    /// Captured standard output decoded as lossy UTF-8.
    pub stdout: String,
    /// Captured standard error decoded as lossy UTF-8.
    pub stderr: String,
}

/// What:
///  Run one command without a shell and return its captured output,
///  or the exact `NativeVerificationError` sentence for a failed start or nonzero exit.
/// Why:
///  Cargo vendor,
///  Cargo metadata and tar extraction share one refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand({ command, args, capture = true, cwd }): Promise<CommandOutcome> {
///   try { const done = await spawn(...); if (done.status !== 0) throw ...; return done; }
///   catch (cause) { throw new NativeVerificationError(`${step} could not start or its output could not be read.`, { cause }); }
/// }
/// ```
pub fn run_command(
    program: &Path,
    word: &str,
    args: &[String],
    working_directory: &Path,
) -> Result<CommandOutput, SourceSnapshotError> {
    return run_command_in_environment(program, word, args, working_directory, None);
}

/// Run one command in an explicit child environment.
///
/// What:
///  clears the inherited environment when one is supplied and copies every
///  supplied pair before the shared supervisor starts the process.
/// Why:
///  the workflow's Cargo metadata and vendor stand-ins must be found through
///  its local closed PATH rather than the calling process's environment.
///
pub fn run_command_in_environment(
    program: &Path,
    word: &str,
    args: &[String],
    working_directory: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<CommandOutput, SourceSnapshotError> {
    // Build the step name from the command word and its first argument, as TypeScript does.
    let step: String = match args.first() {
        Some(first) => format!("{word} {first}"),
        None => {
            return Err(SourceSnapshotError::CommandStartFailed {
                step: String::from(word),
            });
        }
    };
    // Build the process without a shell, with the caller's working directory.
    let mut command: Command = Command::new(program);
    command.args(args);
    command.current_dir(working_directory);
    command.stdin(Stdio::null());
    if let Some(provided) = environment {
        command.env_clear();
        for (name, value) in provided {
            command.env(name, value);
        }
    }
    // Run under the shared supervisor and map a failed start to the captured sentence.
    let output = match output_of_within_bound(&mut command, CARGO_QUERY_BOUND) {
        Ok(output) => output,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::TimedOut {
                return Err(SourceSnapshotError::Io {
                    message: error.to_string(),
                });
            }
            return Err(SourceSnapshotError::CommandStartFailed {
                step,
            });
        }
    };
    // Decode both captured streams the way Node decodes buffers.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    // Report a nonzero status or signal with the captured standard error.
    if !output.status.success() {
        let status: Option<i32> = output.status.code();
        let signal: Option<String> = output.status.signal().map(signal_word_of);
        return Err(SourceSnapshotError::CommandFailed {
            step,
            status,
            signal,
            stderr,
        });
    }
    return Ok(CommandOutput {
        status: output.status.code(),
        stdout,
        stderr,
    });
}

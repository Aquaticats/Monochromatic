//! What:
//!  Start one scoped command's client without a shell and answer its exit,
//!  its deadline and a way to read what it printed.
//! Why:
//!  A scope client runs the check as its child,
//!  and a descendant that outlives the check can hold the streams open;
//!  the caller must learn the client's own exit before reading captured output,
//!  and a deadline must really end the client.
//!  Program control comes from `monochromatic-starting-and-watching-programs`,
//!  whose capture files never block a child that writes more than a pipe holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const exited = await startScopeClient({ program, args, deadlineMilliseconds });
//! const { stdout, stderr } = await exited.output();
//! ```

/// Import what the scoped command answered.
use crate::scope_accounting_command_outcome::ScopeProgramOutput;
/// Import the captured anonymous output files of the shared program library.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// Import the process start that retries a refused `EAGAIN` start within its budget.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Import the bounded child wait that kills and reaps a child at its ceiling.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// Import the ordered environment map passed to the client.
use std::collections::BTreeMap;
/// Import input/output error kinds for telling a deadline from another failure.
use std::io;
/// Import command construction and null standard input.
use std::process::{
    Command,
    Stdio,
};
/// Import path types for the client's working directory.
use std::path::Path;
/// Import the wait duration allowed before the client is stopped.
use std::time::Duration;

/// Inputs for starting one scoped command's client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartScopeClientInput = { program: string; args: readonly string[]; deadlineMilliseconds: number; environment?: NodeJS.ProcessEnv; workingDirectory?: string }
/// ```
pub struct StartScopeClientInput<'a> {
    /// The program to start.
    pub program: &'a str,
    /// Its complete argument array.
    pub args: &'a [String],
    /// How long the client may run before the wait stops it.
    pub deadline: Duration,
    /// The client's complete environment,
    /// or the inherited environment when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// Where the client runs,
    /// or this process's directory when absent.
    pub working_directory: Option<&'a Path>,
}

/// How one scoped command's client ended and the captured output it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeProgramExit = { status: number; timedOut: boolean; problem?: string; output: () => Promise<{ stdout: string; stderr: string }> }
/// ```
pub struct ScopeProgramExit {
    /// Status the client exited with,
    /// or minus one when no exit status was given.
    pub status: i32,
    /// Whether the deadline stopped the client instead of its program ending by itself.
    pub timed_out: bool,
    /// Why the client never ran to an exit,
    /// when it never did.
    pub problem: Option<String>,
    /// The captured anonymous output files of the client.
    captured: Option<Capture>,
}

/// What one captured stream read as valid UTF-8 text,
/// with invalid byte sequences replaced as JavaScript's decoder does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buffer.toString('utf8')
/// ```
fn captured_text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).into_owned();
}

/// Start one scoped command's client and answer when its process has exited or its deadline passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function startScopeClient({ program, args, deadlineMilliseconds, environment, workingDirectory }): Promise<ScopeProgramExit>
/// ```
pub fn start_scope_client(input: StartScopeClientInput<'_>) -> ScopeProgramExit {
    let capture: Capture = match Capture::new() {
        Ok(files) => files,
        Err(error) => {
            return ScopeProgramExit {
                status: -1,
                timed_out: false,
                problem: Some(error.to_string()),
                captured: None,
            };
        }
    };
    let (standard_output, standard_error) = match capture.stdio() {
        Ok(streams) => streams,
        Err(error) => {
            return ScopeProgramExit {
                status: -1,
                timed_out: false,
                problem: Some(error.to_string()),
                captured: None,
            };
        }
    };
    let mut command: Command = Command::new(input.program);
    command.args(input.args);
    command.stdin(Stdio::null());
    command.stdout(standard_output);
    command.stderr(standard_error);
    if let Some(environment) = input.environment {
        command.env_clear();
        command.envs(environment);
    }
    if let Some(directory) = input.working_directory {
        command.current_dir(directory);
    }
    let child = match command.spawn_retrying() {
        Ok(started) => started,
        Err(error) => {
            return ScopeProgramExit {
                status: -1,
                timed_out: false,
                problem: Some(error.to_string()),
                captured: Some(capture),
            };
        }
    };
    let waited = wait_within(child, input.deadline);
    return match waited {
        Ok(status) => ScopeProgramExit {
            status: status.code().unwrap_or(-1),
            timed_out: false,
            problem: None,
            captured: Some(capture),
        },
        Err(error) if error.kind() == io::ErrorKind::TimedOut => ScopeProgramExit {
            status: -1,
            timed_out: true,
            problem: None,
            captured: Some(capture),
        },
        Err(error) => ScopeProgramExit {
            status: -1,
            timed_out: false,
            problem: Some(error.to_string()),
            captured: Some(capture),
        },
    };
}

/// What:
///  `impl ScopeProgramExit` lets a caller read what the client printed once it ended.
/// Why:
///  the captured files are read after the client's exit is known,
///  because a descendant holding a stream open would otherwise block the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScopeProgramExit { async output() { ... } }
/// ```
impl ScopeProgramExit {
    /// Read what the client printed on both streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await exited.output()
    /// ```
    pub fn output(&self) -> ScopeProgramOutput {
        let files: &Capture = match self.captured.as_ref() {
            Some(found) => found,
            None => {
                return ScopeProgramOutput {
                    stdout: String::new(),
                    stderr: String::new(),
                };
            }
        };
        let captured = files.snapshot(usize::MAX);
        return ScopeProgramOutput {
            stdout: captured_text(captured.stdout.as_slice()),
            stderr: captured_text(captured.stderr.as_slice()),
        };
    }
}

/// Sidecar tests for the scoped client's exits and rejections.
#[cfg(test)]
#[path = "scope_accounting_program_exit_tests.rs"]
mod tests;

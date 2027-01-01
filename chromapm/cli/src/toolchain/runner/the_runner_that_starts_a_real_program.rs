//! What:
//! `ProcessRunner`:
//! the `Runner` that starts a real program through `std::process::Command`,
//! with both pipes captured and nothing on its standard input.
//! Why:
//! This is the one place a program is really started,
//! so every provider reaches the host through one implementation that records nothing and decides nothing;
//! the wait it starts says one line when an answer passes the bound and ends a question at its deadline,
//! and both of those live in `waiting_for_a_program`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-runner-that-starts-a-real-program.ts
//! export class ProcessRunner implements Runner { run(request: RunRequest): RunOutcome { ... } }
//! ```

/// Imports what this module uses from `std::process`:
/// the command it builds and the started program it hands to the wait.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Imports `Instant` from `std::time`,
/// the moment a wait started,
/// which the wait reads from the machine's own clock here.
use std::time::Instant;

/// Imports the bound on how long a wait may stay silent.
use super::the_bounds_on_a_wait::A_WAIT_LONGER_THAN_ORDINARY;
/// Imports what this module uses from `super::the_request_and_what_a_program_answers`.
use super::the_request_and_what_a_program_answers::{
    RunOutcome,
    RunRequest,
    TheEndOfAProgram,
};
/// Imports the seam this implements.
use super::the_seam_that_starts_a_program::Runner;
/// Imports the wait this starts,
/// and the writer its one line goes through.
use super::waiting_for_a_program::{
    say_on_standard_error,
    wait_for_the_program,
};

/// The real runner:
/// `std::process::Command` with captured output and no standard input.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessRunner;

/// Implements `Runner` for `ProcessRunner`.
impl Runner for ProcessRunner {
    /// Production looks only at the running system,
    /// independently of the caller's home.
    #[cfg(target_os = "linux")]
    fn system_root(&self) -> Option<&std::path::Path> {
        return Some(std::path::Path::new("/"));
    }

    /// What:
    /// Starts the program with captured output,
    /// says one line on standard error when the wait for its answer passes `A_WAIT_LONGER_THAN_ORDINARY`,
    /// and ends the program when the request's deadline passes.
    /// Why:
    /// The line names a wait a person would otherwise not see;
    /// the deadline is the one thing that ends a wait,
    /// and only a request that carries one is ever ended.
    fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome {
        let mut command: Command = Command::new(&request.command);
        command.args(&request.args);
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        if let Some(env) = &request.env {
            command.env_clear();
            command.envs(env);
        }
        if let Some(directory) = &request.cwd {
            command.current_dir(directory);
        }
        // What: the started program, or the failure to start it.
        // Why: `spawn` and the wait below are two steps here where `output` was one,
        //  so a child that has not answered can be named while the caller still waits for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = command.spawn();
        // ```
        let child: Child = match command.spawn() {
            Ok(started) => started,
            Err(error) => {
                return RunOutcome {
                    stdout: String::new(),
                    stderr: format!("cannot start {}: {error}", request.command),
                    code: 1,
                    // A program the system refused to start is no program that exited nonzero,
                    // and no deadline ended a wait it never entered.
                    end: TheEndOfAProgram::CouldNotStart,
                };
            }
        };
        return match wait_for_the_program(
            child,
            request,
            A_WAIT_LONGER_THAN_ORDINARY,
            &say_on_standard_error,
            &Instant::now,
        ) {
            // What:
            // the answer,
            // or the fact that this command ended the program at its deadline.
            // Why:
            // The two are different results for the caller:
            // an ended program has no status and no streams to read,
            // and only the field saying how it ended says so.
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = waitForTheProgram(...); return { stdout: decode(answer.output.stdout), stderr: decode(answer.output.stderr), code: answer.output.status?.code ?? 1, end: answer.end };
            // ```
            Ok(answer) => RunOutcome {
                stdout: String::from_utf8_lossy(&answer.output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&answer.output.stderr).to_string(),
                code: answer.output.status.code().unwrap_or(1),
                end: answer.end,
            },
            Err(error) => RunOutcome {
                stdout: String::new(),
                stderr: format!("cannot start {}: {error}", request.command),
                code: 1,
                end: TheEndOfAProgram::CouldNotStart,
            },
        };
    }
}

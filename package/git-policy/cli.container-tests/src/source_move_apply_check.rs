//! What:
//!  The check command that stands between a move's writes and its commit.
//! Why:
//!  The move refuses to commit when the configured check exits nonzero,
//!  naming the command and the last lines it printed.
//!  The runner is an injected seam so fixtures answer without a shell.
//!  Captured from `native-source-folder-move-committing-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCheck({ crateRoot, command });
//! ```

/// Import the shared program supervisor.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the shared host program deadline.
use git_policy_rented_try::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the process failure record and its text helpers.
use crate::source_move_apply_process_error::{
    ProcessFailure,
    exit_code_of,
    printed_tail_of,
};
/// Import serialization for the captured check answer.
use serde::Serialize;
/// Import the program builder for the production shell runner.
use std::process::Command;
/// Import the borrowed path type.
use std::path::Path;
/// Import the duration ceiling type.
use std::time::Duration;

/// What:
///  `CheckRunner` runs one check command from the crate root.
///  Its siblings are the production shell runner and a scripted test stand-in.
/// Why:
///  Tests supply the exact exit status and streams without starting `/bin/sh`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CheckRunner { run(crateRoot: string, command: string): Promise<void> }
/// ```
pub trait CheckRunner {
    /// Run the command and answer success or the captured failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(crateRoot: string, command: string): Promise<void>;
    /// ```
    fn run(
        &self,
        crate_root: &Path,
        command: &str,
    ) -> Result<(), ProcessFailure>;
}

/// What:
///  `ShellCheckRunner` runs the check through `/bin/sh -c` with the shared bounded capture.
///  Its sibling a direct program start would refuse shell words the check command uses.
/// Why:
///  The TypeScript check command is a shell word string started from the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFile('/bin/sh', ['-c', command], { cwd: crateRoot, maxBuffer: OUTPUT_LIMIT_BYTES });
/// ```
pub struct ShellCheckRunner;

/// What:
///  `impl CheckRunner for ShellCheckRunner` makes the shell check runner usable behind the trait object.
/// Why:
///  the apply step takes a `&mut dyn CheckRunner`,
///  so production passes this and a test passes a recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShellCheckRunner implements CheckRunner { ... }
/// ```
impl CheckRunner for ShellCheckRunner {
    /// What:
    ///  `run` starts `/bin/sh -c <command>` and maps its exit and streams.
    /// Why:
    ///  A nonzero check becomes the captured failure shape its refusal prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await execFileAsync('/bin/sh', ['-c', command], { cwd: crateRoot });
    /// ```
    fn run(
        &self,
        crate_root: &Path,
        command: &str,
    ) -> Result<(), ProcessFailure> {
        // What: The shell child command builder.
        // Why: The shared runner starts it with bounded output capture and a ceiling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = new Command('/bin/sh'); child.arg('-c').arg(command).current_dir(crateRoot);
        // ```
        let mut child: Command = Command::new("/bin/sh");
        child.arg("-c");
        child.arg(command);
        child.current_dir(crate_root);
        // What: The bounded run result.
        // Why: A nonzero status or failed start returns the failure record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await runBounded(child, deadline);
        // ```
        let ceiling: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
        match output_of_within_bound(&mut child, ceiling) {
            Ok(output) => {
                if output.status.success() {
                    return Ok(());
                }
                return Err(ProcessFailure {
                    exit_code: output.status.code(),
                    stdout: Some(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
                    stderr: Some(String::from_utf8_lossy(output.stderr.as_slice()).into_owned()),
                });
            }
            Err(_) => return Err(ProcessFailure::default()),
        }
    }
}

/// What:
///  `CheckAnswer` records the check command and its successful exit status.
///  Its sibling a bare number would lose the command the report prints beside it.
/// Why:
///  The move report names the check command and its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckAnswer = { command: string; exitCode: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckAnswer {
    /// The command string the check ran.
    pub command: String,
    /// The check's exit status,
    /// zero on success.
    pub exit_code: i32,
}

/// What:
///  `run_check` runs the configured command and refuses the move when it fails.
///  Its sibling returning the status would let a caller forget the refusal.
/// Why:
///  A failed check stops the move before its commit with the command and output tail named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCheck({ crateRoot, command });
/// ```
pub fn run_check(
    crate_root: &Path,
    command: &str,
    runner: &dyn CheckRunner,
) -> Result<CheckAnswer, SourceMoveApplyError> {
    // What: The runner result for the check command.
    // Why: Success answers exit zero and failure becomes the refusal sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await execFileAsync('/bin/sh', ['-c', command], { cwd: crateRoot }); return { command, exitCode: 0 }; }
    // ```
    match runner.run(crate_root, command) {
        Ok(()) => {
            return Ok(CheckAnswer {
                command: command.to_string(),
                exit_code: 0,
            });
        }
        Err(failure) => {
            return Err(SourceMoveApplyError::refusal(format!(
                "the check command '{command}' exited {} before the commit:\n{}",
                exit_code_of(&failure),
                printed_tail_of(&failure)
            )));
        }
    }
}

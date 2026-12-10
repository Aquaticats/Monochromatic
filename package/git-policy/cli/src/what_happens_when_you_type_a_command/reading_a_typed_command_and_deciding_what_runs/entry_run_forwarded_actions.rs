//! What:
//!  Finishes a settled forward,
//!  runs Git for an announced query and prints the announcement after its answer,
//! and writes to the
//!  standard streams.
//! Why:
//!  `entry.rs` performs the action it planned;
//! these are the endings of a settled or announced command,
//!  kept in a file that does not use `entry.rs`;
//!  the coordinated run and everything after it is a step of its own
//!  (`index_writer_forward_step.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finishForwarded(run): number; runAnnounced(git, args, overlay, text): number; writeStream(stream, text): void
//! ```

/// A settled or plain run of the forwarded command.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// The status a usage,
/// configuration or wrapper failure ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// The announced query's own answer,
/// printed after Git answered.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::announced_query::printable_after;
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::{
    end_as_git_ended,
    exit_code,
    run_real_git,
};
/// Who a real-Git start runs for:
/// the announced query is the command the person typed.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
/// `OsString` is owned operating-system text of raw OS bytes;
///  the announced query's arguments and overlay are passed through unchanged.
use std::ffi::OsString;
/// The trait that gives output streams `.write_all(..)`.
use std::io::Write;
/// `Path` is a borrowed filesystem path of raw OS bytes.
use std::path::Path;

/// What:
///  Run Git as a child for an announced query,
///  print the announcement when Git exited with status 0,
///  and return Git's status.
/// Why:
///   The child shares the caller's streams,
/// so Git's own answer is untouched and comes first;
///  the announcement follows it only when Git answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runRealGit(realGit, args, overlay); if (outcome.exited === 0) print(text); return exitCode(outcome);
/// ```
pub(crate) fn run_announced(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    text: &str,
) -> i32 {
    // The announced query is the command the person typed, so the person's monitor setting stays (`hooks_off`).
    match run_real_git(real_git, arguments, overlay, StartOwner::Person) {
        Ok(outcome) => {
            write_stream(&mut std::io::stdout(), printable_after(outcome, text));
            return exit_code(outcome);
        }
        Err(error) => {
            write_stream(
                &mut std::io::stderr(),
                format!(
                    "monochromatic-git-policy-cli: cannot start {}: {error}. Hint: if you moved or upgraded Git, check that the file exists and is executable with `ls -l {}`, \
                     then reinstall Git or the wrapper; no Git command ran.\n",
                    real_git.display(),
                    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(real_git.as_os_str().as_encoded_bytes())
                )
                .as_str(),
            );
            return ENGINE_FAILURE_EXIT_CODE;
        }
    }
}

/// What:
///  The exit code of a forwarded run,
/// after printing the text of a run that failed.
/// Why:
///   A settled run keeps the wrapper alive around Git,
/// so the exit code returns here instead of replacing the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = outcome.exitCode;
/// ```
pub(crate) fn finish_forwarded(run: ForwardedRun) -> i32 {
    // `match` on the ending: a status, the signal Git was ended by, or a failure with its own text.
    match run {
        ForwardedRun::Ran(code) => return code,
        ForwardedRun::Killed(signal) => return end_as_git_ended(signal),
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            return code;
        }
    }
}

/// What:
///  Write text to an output stream,
///  ignoring a closed stream.
///       `&mut dyn Write` lends "any writable stream" (`dyn` means the concrete type is
///       chosen at run time,
///  like a TS interface value).
/// Why:
///   The exit code already carries the result;
///  a reader that went away must not
///       turn a diagnostic into a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStream(stream: Writable, text: string): void { try { stream.write(text); } catch {} }
/// ```
pub(crate) fn write_stream(
    stream: &mut dyn Write,
    text: &str,
) {
    // What: `let _ = ...` deliberately discards the write's `Result`.
    // Why:  There is nowhere left to report a failure to write a diagnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.write(text); } catch { /* reader closed */ }
    // ```
    let _ = stream.write_all(text.as_bytes());
}

/// The answers of a forwarded Git that cannot start:
///  the plain forward's status and the coordinated one's,
///  the words each says,
///  and both where standard error is a pipe nobody reads.
#[cfg(test)]
#[path = "forwarded_git_failed_start_tests.rs"]
mod forwarded_git_failed_start_tests;

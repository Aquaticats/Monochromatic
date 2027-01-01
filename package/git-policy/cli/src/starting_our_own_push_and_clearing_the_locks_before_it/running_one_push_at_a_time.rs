//! What:
//!  The service's Git for a push:
//! the real Git,
//! its working directory and environment,
//! the command builder,
//! the deadline-bound read-only query.
//! Why:
//!  The push,
//! its reconcile and the queries before them all start Git the same way,
//! so none re-enters the wrapper
//!  and every Git child receives the same environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = await nanoSpawn(gitPath, args, { cwd, env });
//! ```

/// The global-option parser,
/// to find the subcommand behind the caller's global options.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalOutcome,
    global_layout,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query::{
    query_window,
    run_bounded_query,
    run_bounded_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// Owned OS strings for Git arguments and the child environment.
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;
/// `Command` starts real Git.
use std::process::Command;

/// What:
///  The real Git the service runs,
/// where,
/// and with which environment.
/// Why:
///   The service passes the complete environment in (the invocation's variables with the overlay applied),
///  and nothing is read from the process environment here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushGit = { gitPath: string; cwd: string; environment: NodeJS.ProcessEnv };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushGit {
    /// Absolute real Git executable.
    pub real_git: PathBuf,
    /// Directory the commit landed in.
    pub cwd: PathBuf,
    /// Complete environment every Git child receives:
    /// the invocation's variables with the overlay applied.
    pub environment: Vec<(OsString, OsString)>,
    /// Whether the pushes of this coordinator must upload LFS objects first (`lfs_bounded_push`);
    /// queries and fetches never do.
    pub lfs: bool,
    /// The caller's global options before the subcommand,
    /// with the directory changes already applied to `cwd` and left out,
    /// so every query and push this Git starts works in the repository the typed command selected.
    pub(crate) global_prefix: Vec<OsString>,
}

/// The arguments Git receives:
/// the repository's global options first,
/// then the query's own words.
fn with_global_prefix(
    git: &PushGit,
    arguments: &[OsString],
) -> Vec<OsString> {
    let mut all: Vec<OsString> = Vec::with_capacity(git.global_prefix.len() + arguments.len());
    all.extend_from_slice(git.global_prefix.as_slice());
    all.extend_from_slice(arguments);
    return all;
}

/// What:
///  Build a real Git command with the given arguments,
/// directory and environment.
/// Why:
///   Every coordination query and push starts Git this way,
/// so none re-enters the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nanoSpawn(gitPath, args, { cwd })
/// ```
pub fn git_command(
    git: &PushGit,
    arguments: &[OsString],
) -> Command {
    let mut command = Command::new(&git.real_git);
    let all: Vec<OsString> = with_global_prefix(git, arguments);
    // Where the subcommand stands, or nothing when the line names none.
    let layout = global_layout(all.as_slice());
    let command_start: Option<usize> = if layout.outcome == GlobalOutcome::Command {
        Some(layout.prefix_len)
    } else {
        None
    };
    crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::add_arguments(
        &mut command,
        all.as_slice(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner::Wrapper,
        command_start,
    );
    let mut in_place = in_push_environment(command, git);
    // The push environment is built from nothing, so the marker is added after it: this start says it is Git's too.
    crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git::mark_real_git_start(
        &mut in_place,
        crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::StartMode::Child,
    );
    return in_place;
}

/// What:
///  Give `command` the push's working directory and its exact environment.
/// Why:
///   Both builders of push Git commands run in the same place with the same environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...command, cwd: git.cwd, env: git.environment }
/// ```
fn in_push_environment(
    mut command: Command,
    git: &PushGit,
) -> Command {
    command.current_dir(&git.cwd).env_clear();
    for pair in &git.environment {
        command.env(&pair.0, &pair.1);
    }
    return command;
}

/// The arguments as one display string,
/// for diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args.join(' ')
/// ```
fn describe_arguments(arguments: &[OsString]) -> String {
    let mut shown: Vec<String> = Vec::new();
    for argument in arguments {
        shown.push(argument.to_string_lossy().into_owned());
    }
    return shown.join(" ");
}

/// What:
///  Run a read-only Git query and return its trimmed standard output.
///       `Result<A, B>` is either the output or a failure.
/// Why:
///   Any failed query is a coordination failure;
/// it is never read as an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await nanoSpawn(gitPath, args, { cwd })).stdout.trim();
/// ```
pub fn git_output(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<String, SingleFlightError> {
    let output = run_query(git, arguments)?;
    return output_text(arguments, &output);
}

/// What:
///  The same read,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The reconcile and the push of the landing round read the object store as tasks,
/// and the synchronous face refuses a call from inside the runtime.
/// The answer is read and trimmed the same way,
/// so the two cannot differ in what they hand back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await query(args)).stdout.trim();
/// ```
pub async fn git_output_awaiting(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<String, SingleFlightError> {
    let output = run_query_awaiting(git, arguments).await?;
    return output_text(arguments, &output);
}

/// What:
///  The trimmed standard output of a query that exited zero,
/// or the failure that names the query otherwise.
/// Why:
///   Any failed query is a coordination failure,
/// and it is never read as an answer;
/// both faces of `git_output` decide that here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (output.code !== 0) throw new GitError(args, output.code, output.stderr); return trimJavascript(output.stdout);
/// ```
fn output_text(
    arguments: &[OsString],
    output: &QueryOutput,
) -> Result<String, SingleFlightError> {
    if output.code != Some(0) {
        return Err(SingleFlightError::Git {
            arguments: describe_arguments(arguments),
            code: output.code,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let text = String::from_utf8_lossy(&output.stdout);
    return Ok(trim_javascript(&text).to_owned());
}

/// What:
///  Run a read-only Git query that is ended only when it shows no sign of work,
/// and capture its streams separately.
/// Why:
///   A query that never returns would hold the caller,
/// and the service's push behind it,
/// for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nanoSpawn(gitPath, args, { cwd, signal: quietFor(windowMs) })
/// ```
pub fn run_query(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<QueryOutput, SingleFlightError> {
    let all: Vec<OsString> = with_global_prefix(git, arguments);
    // An exact read-only command line the in-process readers know costs no Git process.
    if let Some((code, stdout, stderr)) = crate::running_the_real_git_program::answering_questions_without_starting_git::trying_in_process_answers_first::try_complete(
        all.as_slice(),
        git.cwd.as_path(),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
            git.environment.as_slice(),
            git.real_git.as_path(),
        )
        .as_slice(),
    ) {
        return Ok(QueryOutput {
            code,
            stdout,
            stderr,
        });
    }
    return run_bounded_query(
        git_command(git, arguments),
        describe_arguments(all.as_slice()).as_str(),
        query_window(&git.environment),
        STOP_GRACE,
        git.environment.as_slice(),
    );
}

/// What:
///  The same query,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The synchronous face enters the runtime for the child's wait and is refused from inside it,
/// and the landing round runs its items as tasks (`foundation/parallel_runner_on_the_runtime_awaiting.rs`).
/// The in-process answer,
/// the command line,
/// the quiet window and the grace are the synchronous face's,
///  so the two cannot differ in what they ask or wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nanoSpawn(gitPath, args, { cwd, signal: quietFor(windowMs) })
/// ```
pub async fn run_query_awaiting(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<QueryOutput, SingleFlightError> {
    let all: Vec<OsString> = with_global_prefix(git, arguments);
    // An exact read-only command line the in-process readers know costs no Git process.
    if let Some((code, stdout, stderr)) = crate::running_the_real_git_program::answering_questions_without_starting_git::trying_in_process_answers_first::try_complete(
        all.as_slice(),
        git.cwd.as_path(),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
            git.environment.as_slice(),
            git.real_git.as_path(),
        )
        .as_slice(),
    ) {
        return Ok(QueryOutput {
            code,
            stdout,
            stderr,
        });
    }
    return run_bounded_query_awaiting(
        git_command(git, arguments),
        describe_arguments(all.as_slice()).as_str(),
        query_window(&git.environment),
        STOP_GRACE,
        git.environment.as_slice(),
    )
    .await;
}

/// Query behavior is controlled in the test module.
#[cfg(test)]
#[path = "running_one_push_at_a_time_tests.rs"]
mod tests;

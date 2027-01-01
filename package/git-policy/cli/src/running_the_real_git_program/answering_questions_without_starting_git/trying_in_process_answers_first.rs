//! What:
//!  The two places where the wrapper's Git runners try the in-process answers first.
//! Why:
//!  `run_metadata_git` (captured queries) and `run_git` (transaction requests) are the choke points every read-only
//!  Git start goes through,
//! so one call in each gives every caller the saving and keeps the fallback to Git in one place.
//!  Setting `CLI_GIT_IN_PROCESS_READS=off` in the wrapper's environment turns the answers off,
//! for a measurement that compares both and for diagnosing a difference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = tryInProcess(args, overlay) ?? (await spawnGit(args, overlay));
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::call_catching_panics::call_catching_panics;
#[cfg(unix)]
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::ScopeEnvironment;
#[cfg(unix)]
use crate::running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::answer_with;
#[cfg(unix)]
#[cfg(unix)]
use crate::running_the_real_git_program::answering_questions_without_starting_git::query_request_answer_and_context::{
    Answer,
    Query,
};
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::enabled;
/// The complete argument list one Git request gives.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::full_arguments;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
#[cfg(unix)]
use std::path::Path;

/// What:
///  Run a reader and turn a panic inside it into "start Git".
/// Why:
///   The readers parse bytes of any repository;
/// a defect that panics must cost one Git start,
/// not the wrapper's command.
///  The release profile keeps `panic = "unwind"` for this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return read(state); } catch (error) { log(error); return undefined; }
/// ```
pub fn guarded<S, T>(
    state: S,
    read: fn(S) -> Option<T>,
) -> Option<T> {
    return match call_catching_panics(state, read) {
        Ok(found) => found,
        Err(payload) => {
            let message: &str = if let Some(text) = payload.downcast_ref::<&str>() {
                text
            } else if let Some(text) = payload.downcast_ref::<String>() {
                text.as_str()
            } else {
                "a panic without text"
            };
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                "repo-read-guard",
                format!("an in-process read panicked and Git answers instead: {message}").as_str(),
            );
            None
        }
    };
}

/// The answer of the readers for one query,
/// as the guard calls it with the query,
/// the base environment and the scope.
#[cfg(unix)]
fn answer_for_query(
    (query, base, scope): (Query<'_>, Vec<(OsString, OsString)>, &ScopeEnvironment)
) -> Option<Answer> {
    return answer_with(&query, base, scope);
}

/// What:
///  The answer for a command line,
///  if the readers have one and the switch allows it.
/// Why:
///  `base` and `variables` are the two halves of one child's environment,
///  and three readers take that environment apart differently:
///  `cache_directory` answers with the first entry of a name,
///  the scope readers with the last,
///  and a child's own environment replaces a name the caller set.
///  So the list the scope readers and the cache place are built from is the list the child would run with,
///  which is `environment_with_overlay`'s answer:
///  this process's entries without the names the caller set,
///  then the caller's.
///  Without that,
///  a caller's `XDG_CACHE_HOME` lost to this process's own and a control's work wrote the person's home
///  cache (issue 6571).
#[cfg(unix)]
fn attempt(
    arguments: &[OsString],
    directory: Option<&Path>,
    base: Vec<(OsString, OsString)>,
    variables: &[(OsString, OsString)],
    input: Option<&[u8]>,
) -> Option<Answer> {
    if !enabled(variables) {
        return None;
    }
    // What: the environment a child would run with: this process's entries, less every name `variables` sets, then `variables`.
    // Why: every fact read from it below (the cache place, the scope's paths) must be the child's, not a mixture in which
    //  this process's own entry of a name the caller named also counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const effective = environmentWithOverlay(base, variables);
    // ```
    let effective: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay(base.as_slice(), variables);
    let scope: ScopeEnvironment = ScopeEnvironment::from_variables(
        effective.as_slice(),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(effective.as_slice()),
    );
    return guarded(
        (
            Query {
                arguments,
                directory,
                variables,
                input,
            },
            base,
            &scope,
        ),
        answer_for_query,
    );
}

/// What:
///  The captured output of a query run in the process directory with `overlay` added to Git's environment.
/// Why:
///   `None` means "start Git".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tryMetadata(args, overlay): MetadataOutput | undefined
/// ```
#[cfg(unix)]
pub fn try_metadata(
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<MetadataOutput> {
    let found: Answer = attempt(
        arguments,
        None,
        std::env::vars_os().collect(),
        overlay,
        None,
    )?;
    return Some(MetadataOutput {
        success: found.code == 0,
        code: Some(found.code),
        stdout: found.stdout,
        stderr: found.stderr,
    });
}

/// Without file system readers for this platform,
/// every query starts Git.
#[cfg(not(unix))]
pub fn try_metadata(
    _arguments: &[OsString],
    _overlay: &[(OsString, OsString)],
) -> Option<MetadataOutput> {
    return None;
}

/// What:
///  The answer to a query run in `directory` with a complete `environment`,
/// as the auto-push coordination runs them.
/// Why:
///   That runner builds the whole child environment itself,
/// so nothing of this process's own is added to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tryComplete(args, directory, environment): { code: number; stdout: Uint8Array; stderr: Uint8Array } | undefined
/// ```
#[cfg(unix)]
pub fn try_complete(
    arguments: &[OsString],
    directory: &Path,
    environment: &[(OsString, OsString)],
) -> Option<(Option<i32>, Vec<u8>, Vec<u8>)> {
    let found: Answer = attempt(arguments, Some(directory), Vec::new(), environment, None)?;
    return Some((Some(found.code), found.stdout, found.stderr));
}

/// Without file system readers for this platform,
/// every query starts Git.
#[cfg(not(unix))]
pub fn try_complete(
    _arguments: &[OsString],
    _directory: &std::path::Path,
    _environment: &[(OsString, OsString)],
) -> Option<(Option<i32>, Vec<u8>, Vec<u8>)> {
    return None;
}

/// What:
///  The output of a transaction request,
/// if the readers can answer it.
/// Why:
///   The request names its directory,
/// its private index and object directory,
/// the variables to add and to remove,
///  and whether the invocation's global options apply;
/// the readers see exactly the command Git would have run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tryRequest(context, request): GitOutput | undefined
/// ```
#[cfg(unix)]
pub fn try_request(
    context: &GitContext,
    request: &GitRequest,
) -> Option<GitOutput> {
    // The same assembly the started command uses, so an in-process answer reads what Git would.
    let arguments: Vec<OsString> = full_arguments(request, context.global_prefix.as_slice());
    // The context names the Git it runs, which the readers need to learn the system configuration file.
    // The context names the Git it runs, which the readers need to learn the system configuration file.
    let mut variables: Vec<(OsString, OsString)> =
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
            context.overlay.as_slice(),
            context.real_git.as_path(),
        );
    variables.extend(request.environment.iter().cloned());
    if let Some(index) = &request.index {
        variables.push((
            OsString::from("GIT_INDEX_FILE"),
            index.clone().into_os_string(),
        ));
    }
    if let Some(objects) = &request.object_directory {
        variables.push((
            OsString::from("GIT_OBJECT_DIRECTORY"),
            objects.clone().into_os_string(),
        ));
    }
    let mut base: Vec<(OsString, OsString)> = Vec::new();
    for (name, value) in std::env::vars_os() {
        if !request.unset.contains(&name) {
            base.push((name, value));
        }
    }
    let found: Answer = attempt(
        arguments.as_slice(),
        Some(request.cwd.as_path()),
        base,
        variables.as_slice(),
        request.input.as_deref(),
    )?;
    return Some(GitOutput {
        code: Some(found.code),
        stdout: found.stdout,
        stderr: found.stderr,
    });
}

/// Without file system readers for this platform,
/// every request starts Git.
#[cfg(not(unix))]
pub fn try_request(
    _context: &GitContext,
    _request: &GitRequest,
) -> Option<GitOutput> {
    return None;
}

#[cfg(test)]
#[path = "trying_in_process_answers_first_tests.rs"]
mod tests;

/// Differential controls for the in-process `cat-file --batch` request.
#[cfg(test)]
#[path = "repo_read_batch_tests.rs"]
mod batch_tests;

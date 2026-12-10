//! What:
//!  The two things a service's own removal of a worktree reads before it does anything:
//!  the real Git it starts,
//!  and the pool the worktree's commits fill.
//! Why:
//!  The service's handler of a record is handed the record alone,
//!  so the Git it starts is the one this process resolves,
//!  by the same search,
//!  the same refusal of a wrapper,
//!  and the same record of a Git found from the unit,
//! as the wrapper's own start makes.
//!  The pool is named by the worktree's own `.git` pointer,
//!  which the removal deletes,
//!  so both are read while the directory still stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const git = theServiceGit(item); // { realGit, overlay: [], globalPrefix: [], commonDir }
//! const pool = thePoolOf(target); // [common, admin] | undefined
//! ```

/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::{
    ResolutionInputs,
    process_resolution_inputs,
};
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{
    ResolvedGit,
    resolve_real_git,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The common Git directory of this repository and the registration directory of `target`,
///  as a removal reads them before Git deletes the worktree.
/// Why:
///   The pool a worktree's commits fill is named from its registration directory and lives in the common Git directory,
///  and both are named by the worktree's own `.git` pointer,
///  which the removal deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolOf = (target) => { const admin = gitDirOf(target); return [commonDirectoryOf(admin), admin]; };
/// ```
pub(crate) fn the_pool_of(target: &Path) -> Option<(PathBuf, PathBuf)> {
    // A `.git` pointer that is a named pipe is read at once or refused, and never waited on (`SPEC.md`: a `.git` that is not a
    // plain file ends the run with a reason).
    let pointer: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        target.join(".git").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    )
    .ok()?;
    // Git's own rule for the pointer, so the directory this reads is the one Git names: the eight bytes `gitdir: `,
    //  then the rest with only the line ends at the file's end taken off (`git_directory_of_a_pointer_file`).
    let admin: PathBuf = crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::directory_named_by(
        target,
        pointer.as_slice(),
    )?;
    let common: PathBuf =
        crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of(
            admin.as_path(),
        );
    return Some((common, admin));
}

/// What:
///  The words for process facts a Git search needs and this machine would not give.
/// Why:
///  The reason names what could not be read,
///  so a person reads why no Git was started rather than a sentence about a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noProcessFacts = (error) => `the process facts a Git search needs cannot be read (${error})`;
/// ```
fn no_process_facts(error: std::io::Error) -> String {
    return format!("the process facts a Git search needs cannot be read ({error})");
}

/// What:
///  The words for a removal that found no Git to run.
/// Why:
///  Nothing about the worktree was changed,
///  so the record is kept for another try,
///  and the reason says which record and why nothing ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noGitForARemoval = (failure) => `no Git can be started to remove the worktree a record names: ${failure}`;
/// ```
fn no_git_for_a_removal(
    failure: crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::RealGitNotFound
) -> String {
    return format!("no Git can be started to remove the worktree a record names: {failure}");
}

/// What:
///  The Git setup a service's removal of one worktree runs its Git children in:
///  the Git it starts,
///  the variables every child receives,
///  the global options before each subcommand,
///  and the common directory a request's input file is made in.
///  `given` is a setup the caller already holds,
///  and `None` is the release's own call,
///  which resolves this process's Git here.
/// Why:
///  The service's handler of a record is handed the record alone,
///  so the release resolves the Git to start here,
///  as the wrapper's own start does:
///  the same search,
///  the same refusal of a wrapper,
///  and the same record of a Git found from the unit.
///  A control hands in its fixture's setup instead (`test_support::git_context`),
///  whose overlay names a cache place of the fixture's own and turns the system configuration off,
///  so a removal it starts records nothing under this account's home (issue 6571).
///  A handed setup keeps its real Git and its overlay,
///  and the record still decides where a request's input file is made,
///  which is what the release's own context names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceGit = (given, item) => given ? { ...given, commonDir: item.gitDir } : { realGit: resolveRealGit(processResolutionInputs(process.env)), overlay: [], globalPrefix: [], commonDir: item.gitDir };
/// ```
pub(crate) fn the_service_git(
    given: Option<&GitContext>,
    item: &WorkItem,
) -> Result<GitContext, String> {
    // A caller that holds a setup of its own runs the removal's Git children in it, and this record's Git directory
    //  replaces the one that setup names.
    if let Some(context) = given {
        // The real Git, the overlay, the global options and the step record are the caller's own facts.
        return Ok(GitContext {
            common_dir: Some(item.git_dir.clone()),
            ..context.clone()
        });
    }
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    // The service is a process of its own: the directory it was started in is read here, once, as this work's entry.
    let start: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();
    let inputs: ResolutionInputs =
        process_resolution_inputs(environment.as_slice(), &start).map_err(no_process_facts)?;
    let resolved: ResolvedGit = resolve_real_git(&inputs).map_err(no_git_for_a_removal)?;
    return Ok(GitContext {
        real_git: resolved.path,
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: Some(item.git_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    });
}

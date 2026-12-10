//! What:
//!  The settled run of one forwarded invocation:
//!  the copy's lifecycle with real Git as its runner
//!  and this process's standard error as its stream.
//! Why:
//!  Real Git runs as a child so the wrapper can copy the ignored state once it returns;
//!  no lock is held around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
//! ```

use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
    Invocation,
    exit_code,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::query_directory;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_step_runner::ForwardedGit;
use crate::the_background_commit_helper::running_one_command_and_cleaning_up_the_worktree_it_made::worktree_copy_settles_one_invocation::run_with_worktree_copy;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

/// What:
///  The settled run:
/// the lifecycle with real Git as its runner and the process's standard error as its stream.
/// Why:
///   Real Git runs as a child so the wrapper can copy the ignored state once it returns;
/// no lock is held around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
/// ```
#[cfg(unix)]
pub(super) fn run_settled(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> ForwardedRun {
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        // Every copy query names absolute paths and leaves the caller's global options out.
        global_prefix: Vec::new(),
        // The copy queries send no input, so they need no scratch directory; the package repair that runs after the copy
        //  keeps the `Cargo.lock` bytes a clean displaces under the repository's Git directory, so the directory the
        //  identity names is handed on (`package_repair_cargo_lock.rs`).
        common_dir: common_directory(&facts.identity).map(Path::to_path_buf),
        step_record: CurrentStepRecord::nothing(),
    };
    let invocation: Invocation = Invocation {
        identity: facts.identity.clone(),
        effective_cwd: query_directory(&facts.identity),
        creates: facts.creates,
        destination: facts.destination.clone(),
        opted_out: false,
        short_circuit: false,
        context,
        add_plan: facts.add_plan.clone(),
        quiet: facts.quiet,
        #[cfg(target_os = "linux")]
        repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::from_arguments(arguments),
    };
    let mut stderr = std::io::stderr();
    // The runner starts Git as a child, so the wrapper is still there to copy once Git returns.
    let mut run_git: ForwardedGit<'_> = ForwardedGit {
        overlay,
        arguments,
        facts,
        invocation: &invocation,
        real_git,
        parallel: None,
        signalled: None,
    };
    match run_with_worktree_copy(&invocation, &mut run_git, &mut stderr) {
        Ok(settlement) => {
            if let Some(failure) = &settlement.copy_failure {
                // A closed standard error leaves nowhere to report the failure, and the exit status still carries it.
                let _ = writeln!(stderr, "{}", failure.0);
            }
            // What: A Git the person ran that was ended by a signal ends this process by that signal, unless the copy itself
            //       failed, whose message and status are the wrapper's own.
            // Why:  The plain forward replaces this process with Git, so a caller's `wait` sees `WIFSIGNALED` and a shell
            //       reports 128 + the signal; the copy route has to end the same way or a script that tells "the reader went
            //       away" from "Git failed" takes the wrong branch (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
            //       finding 3). A settled copy of a creating command keeps its own status, which is never a signal.
            if settlement.copy_failure.is_none()
                && settlement.git.code.is_none()
                && let Some(signal) = run_git.signalled
            {
                return ForwardedRun::Killed(signal);
            }
            // Git's own refusal of an occupied destination says only that the directory exists, and a person who removed the
            // worktree there was told what a removal had to leave. The line names each volume and what frees the path, so
            // "already exists" is answered by what stands there.
            if settlement.copy_failure.is_none()
                && settlement.git.code != Some(0)
                && let Some(destination) = facts.destination.as_ref()
            {
                let left: Vec<
                    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary,
                > = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::volumes_below(
                    destination.as_path(),
                );
                if !left.is_empty() {
                    let line: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::add_beside_a_volume_line(destination.as_path(), left.as_slice());
                    let _written = writeln!(stderr, "{line}");
                }
            }
            // A worktree Git just registered is recorded as one this program made, so a later merge that lands its branch
            // removes it by itself (`worktree_landed_removal.rs`). A record that cannot be written costs that one removal
            // and never the add.
            if facts.creates
                && settlement.copy_failure.is_none()
                && settlement.git.code == Some(0)
                && let (Some(destination), Some(common_dir)) = (
                    facts.destination.as_ref(),
                    common_directory(&facts.identity),
                )
            {
                crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record_or_log(
                    common_dir,
                    destination.as_path(),
                );
            }
            return ForwardedRun::Ran(exit_code(&settlement));
        }
        Err(failure) => {
            return ForwardedRun::Failed {
                stderr: format!("{}\n", failure.0),
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
    }
}

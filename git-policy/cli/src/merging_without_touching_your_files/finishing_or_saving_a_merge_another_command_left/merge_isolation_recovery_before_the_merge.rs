//! What:
//!  The merges a merge that died left behind,
//!  finished or discarded before this merge reads the checkout.
//! Why:
//!   A merge killed between Git's checkout update and the branch move leaves the checkout half done,
//! and the checks that follow would read it as another session's staged work.
//!  The step belongs to `merge_isolation.rs`,
//! whose round calls it before it reads anything,
//! and it is a file of its own so the round's file stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recoverDeadMerges({ input, gitDir, root });
//! ```

/// The failure rendering for state that cannot be read.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// Where recovery runs,
/// and the recovery of the records a dead process left.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_handing_over_finished_merges::hand_over_the_finished_merges;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges;
/// The invocation the merge was asked for,
/// and the ending an early stop of it takes.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMergeInput,
    refused,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure_with_hint,
};
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The repository shape.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Recover merges that died,
/// before this merge reads the checkout.
/// Why:
///   A merge killed between Git's checkout update and the branch move leaves the checkout half done,
/// and the checks that follow would read it as another session's staged work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recoverInterruptedMerges({ place, gitDir, stderr });
/// ```
pub(crate) fn recover_dead_merges(
    input: &IsolatedMergeInput<'_>,
    git_dir: &Path,
    root: &Path,
) -> Result<(), Bail> {
    let common_dir: PathBuf = match input.identity {
        WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        } => common_dir.clone(),
        _ => return Ok(()),
    };
    let place: RecoveryPlace = RecoveryPlace {
        git: GitContext {
            real_git: input.real_git.to_path_buf(),
            overlay: input.overlay.to_vec(),
            global_prefix: Vec::new(),
            common_dir: Some(common_dir.clone()),
            step_record: CurrentStepRecord::nothing(),
        },
        cwd: root.to_path_buf(),
        common_dir,
        git_dir: git_dir.to_path_buf(),
    };
    // The notices of what recovery did reach the command's standard error: the branch may have moved onto a merge commit
    //  this command finished rather than the one it is about to compute (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`, finding 1).
    match recover_interrupted_merges(&place, git_dir, &mut std::io::stderr()) {
        Ok(outcomes) => {
            // What: A merge settled here is pushed here.
            // Why:  This command's own merge may fail or park, and no later command sees the branch move.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // handOverTheFinishedMerges(place.git, root, input.environment, outcomes, stderr);
            // ```
            hand_over_the_finished_merges(
                &place.git,
                root,
                input.environment,
                outcomes.as_slice(),
                &mut std::io::stderr(),
            );
            return Ok(());
        }
        Err(error) => {
            return Err(refused(
                2,
                render_engine_failure_with_hint(
                    0,
                    EngineFailureCode::ContentUnavailable,
                    error.0.as_str(),
                    None,
                ),
            ));
        }
    }
}

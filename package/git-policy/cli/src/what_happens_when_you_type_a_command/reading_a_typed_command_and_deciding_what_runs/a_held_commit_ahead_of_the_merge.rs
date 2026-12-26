//! Finds a held commit of this branch whose reference lock still stands,
//! so a merge waits behind it and saves itself for a later command.
//! Why:
//!  The isolated merge runs in its own folder and must not use the background commit helper's
//!  settlement modules from there;
//! the command's own preparation computes the held commit ahead
//!  and hands it to the merge.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function heldCommitWaitingForThisBranch(input): Held | undefined;
//! ```

use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::IsolatedMergeInput;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{GitContext, GitOutput};
use std::path::Path;

/// What:
///  A held commit of this branch whose reference lock still stands,
///  found by settling every held commit of the worktree with no lock cleared.
/// Why:
///  A merge before it in the history would land ahead of an earlier commit of the same branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = heldCommitWaitingForThisBranch(input);
/// ```
pub(crate) fn held_commit_waiting_for_this_branch(input: &IsolatedMergeInput<'_>) -> Option<Held> {
    let (git_dir, common_dir): (&Path, &Path) = match input.identity {
        WorktreeIdentity::MainWorktree {
            git_dir,
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            common_dir,
            ..
        } => (git_dir.as_path(), common_dir.as_path()),
        _ => return None,
    };
    let session: Session = Session {
        context: GitContext {
            real_git: input.real_git.to_path_buf(),
            overlay: input.overlay.to_vec(),
            global_prefix: input.command.arguments[..input.command.subcommand_index].to_vec(),
            common_dir: Some(common_dir.to_path_buf()),
            step_record: CurrentStepRecord::nothing(),
        },
    };
    let named: GitOutput = session.run(&["symbolic-ref", "--quiet", "HEAD"]).ok()?;
    if !named.succeeded() {
        return None;
    }
    let branch: String = String::from_utf8_lossy(named.stdout.as_slice())
        .trim()
        .to_owned();
    let (settled, _damaged) = held_commit_settle::all(&session.context, git_dir, Clearing::Proved);
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != branch.as_bytes() {
            continue;
        }
        if let Settled::WaitsForLocks(locks) = outcome {
            let mut held = earlier;
            held.locks = locks;
            return Some(held);
        }
    }
    return None;
}

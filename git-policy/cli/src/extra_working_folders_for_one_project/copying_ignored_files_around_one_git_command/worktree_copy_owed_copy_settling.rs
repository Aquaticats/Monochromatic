//! What:
//!  What a copy this pass made says about a second attempt,
//!  and how an add whose copy cannot be made becomes the durable record of an unfilled worktree.
//! Why:
//!   The record is the only durable line that names a worktree holding less than its source ignores,
//!  so it is written before the claim is settled:
//!  a command killed between the two leaves the record and the claim that names it,
//!  while the other order would leave nothing at all and no later command could tell that worktree from a whole one.
//!   What the record says about a second attempt is what the copy's own failure wrote,
//!  because this pass must not promise an attempt the copy refused nor refuse one it left open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notice = await settleUnfilled(add, reason, answer);
//! ```

use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_notices::not_finished_notice;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_records::OwedAdd;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled_with_answer;
use std::path::Path;

/// What:
///  What a copy this pass made says about a second attempt,
///  read from the record the copy's own failure wrote.
/// Why:
///   The copy writes its answer where it fails:
///  a staging step that stopped for the world's cause leaves one the next command tries again,
///  and a step that failed after the stage was whole,
///  or one the ceiling stopped,
///  leaves one nothing tries again,
///  because a second attempt would pay for the whole stage and stop at the same reason.
///  The record this pass settles the claim with must give the same answer,
///  or the person reads one line from two records that disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = (await secondAttemptOf(commonDir, destination))?.answer ?? 'never';
/// ```
pub(super) fn the_answer_the_copy_left(
    common_dir: &Path,
    destination: &Path,
) -> Result<
    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt,
    WorktreeCopyError,
>{
    use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::{
        AnotherAttempt,
        SecondAttempt,
        second_attempt_of,
    };
    let mut written: Option<SecondAttempt> = None;
    if let Some((answer, _record)) = second_attempt_of(common_dir, destination)? {
        written = Some(answer);
    }
    // `match` on the answer: only "the next command stages it" is a second attempt, and a worktree no record names gets
    // the conservative one.
    return match written {
        Some(SecondAttempt::StageIt) => Ok(AnotherAttempt::ByTheNextCommand),
        Some(_) | None => Ok(AnotherAttempt::Never),
    };
}

/// What:
///  Turns an add whose copy cannot be made into the durable record of an unfilled worktree,
/// and settles its claim.
/// Why:
///   Every later command names a worktree whose record says files are missing,
/// and none of them stages the source again trying what just failed;
/// the person settles it by removing the worktree or replacing it.
/// The record's own line is written by this same pass,
/// so the failure is said once there;
/// it is written before the claim is settled,
/// so a command killed in between still leaves both the record and the claim that names it;
/// only a destination whose identity cannot be read,
/// and which therefore gets no record,
/// is named by this function's own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = await settleUnfilled(add, reason, ending); // undefined when the record says it
/// ```
pub(super) fn settle_unfilled(
    add: &OwedAdd,
    reason: &str,
    another_attempt: crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt,
) -> Result<Option<String>, WorktreeCopyError> {
    let identity: Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId> =
        path_identity(add.destination.as_path());
    // The record comes before the claim is settled, so a command killed between the two leaves the record
    // and the claim that names it: every later command still names this worktree and the reason it is
    // unfilled. The other order left a kill between the two with nothing at all on disk, and no later
    // command could tell that worktree from a whole one.
    if let Some(found) = identity {
        remember_unfilled_with_answer(
            add.claim.as_path(),
            add.destination.as_path(),
            found,
            add.owed.source.as_path(),
            None,
            reason,
            another_attempt,
        )?;
    }
    // What: the claim stays when the next command may try the same copy again.
    // Why: the claim is what holds the selection and the registration the copy is made for, so settling it would leave
    // the record's promise of another attempt with nothing to make it; a copy nothing tries again settles it now.
    if another_attempt
        == crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt::Never
        && let Some(settle) = StageClaim::adopted(
            add.claim.as_path(),
            add.container.as_path(),
            Some(add.record.as_path()),
        )
    {
        settle.settle()?;
    }
    // A destination whose identity cannot be read gets no record, so this pass's own line is the only one
    // that names it.
    return match identity {
        Some(_identified) => Ok(None),
        None => Ok(Some(not_finished_notice(add.destination.as_path(), reason))),
    };
}

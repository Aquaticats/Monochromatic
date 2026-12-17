//! What:
//!  What a later git command does with a merge parked because it conflicted:
//!  drop it when the typed branch is gone or already contained,
//!  ask whether the branch merges cleanly now and land it when it does,
//!  and ask nothing when the branch and the target have not moved since the last answer.
//! Why:
//!  The owner chose on 2026-12-16 that a real conflict in the main checkout is parked and landed later
//!  (`doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`,
//!  "A real conflict in the main checkout"):
//!  the next git command in the worktree lands it once the branch merges cleanly,
//!  and the way a merge held behind another merge lands later is reused.
//!  A branch that is gone or already contained has nothing to land,
//!  so its record is dropped and a line says why;
//!  a branch and a target that have not moved since the last conflict answer ask `merge-tree` nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = await settleAParkedConflict({ place, record, intent, out });
//! ```

/// The merge made again on the branch as it now stands.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_saved_merge_made_again::the_saved_merge_made_again_awaiting;
/// The refs and record a dropped parked merge leaves behind.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_carry::drop_the_records_refs_then_the_record_or_say;
/// Which of a dropped record's refs go with it.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_cleanup::SideRef;
/// The reads a later command makes of the branch.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    is_ancestor_awaiting,
    resolve_commit_awaiting,
    symbolic_ref_awaiting,
};
/// The record of the parked merge.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_conflict::{
    conflict_check_matches,
    remember_conflict_check,
};
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// What the later command answers for one record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryAction,
    MergeRefusal,
};
/// The lines a dropped parked merge prints.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_notice::{
    the_parked_merge_dropped_as_already_contained,
    the_parked_merge_dropped_for_a_branch_that_is_gone,
};
/// Writing the notices of what this command did.
use std::io::Write;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Drop a parked merge with a line that says why it cannot land.
/// Why:
///  A dropped record with no line looks like a merge that vanished,
///  and the line says the branch,
///  its files and its index did not change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dropParked({ place, root, record, intent, out, line }) { await dropRefsAndRecord(...); out.write(line); return 'discarded'; }
/// ```
async fn drop_parked_conflict<W: Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
    line: String,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    drop_the_records_refs_then_the_record_or_say(
        place,
        root,
        record,
        intent,
        SideRef::Drop,
        false,
        out,
    )
    .await?;
    let _noted = out.write_all(line.as_bytes());
    return Ok(MergeRecoveryAction::Discarded);
}

/// What:
///  Settle a merge parked because it conflicted,
///  once the command that parked it has ended.
/// Why:
///   The parked merge lands only in the worktree of the branch it was made on,
///  and only once nothing blocks it;
///  a branch that is gone or already contained is dropped with a line,
///  and a branch and target whose last check found a conflict ask nothing again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleAParkedConflict({ place, record, intent, out }): Promise<MergeRecoveryAction> { ... }
/// ```
pub(crate) async fn settle_a_parked_conflict_awaiting<W: Write + ?Sized>(
    place: &RecoveryPlace,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    let root: &Path = intent.repository_root.as_path();
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    let side_ref: &str = intent.side_ref.as_deref().unwrap_or("its side ref");
    let Some(typed_ref) = intent.typed_ref.as_deref() else {
        let line: String = the_parked_merge_dropped_for_a_branch_that_is_gone(
            "the typed branch",
            target,
            side_ref,
        );
        return drop_parked_conflict(place, root, record, intent, out, line).await;
    };
    let checked_out: Option<String> = match symbolic_ref_awaiting(place, root).await {
        Ok(found) => found,
        Err(_unread) => return Ok(MergeRecoveryAction::OwnerActive),
    };
    if checked_out != intent.target_ref {
        return Ok(MergeRecoveryAction::OwnerActive);
    }
    let current: Option<String> = match resolve_commit_awaiting(place, root, target).await {
        Ok(found) => found,
        Err(_unread) => return Ok(MergeRecoveryAction::OwnerActive),
    };
    let Some(head) = current else {
        return Ok(MergeRecoveryAction::OwnerActive);
    };
    let typed_now: Option<String> = match resolve_commit_awaiting(place, root, typed_ref).await {
        Ok(found) => found,
        Err(_unread) => return Ok(MergeRecoveryAction::OwnerActive),
    };
    let Some(tip) = typed_now else {
        let line: String = the_parked_merge_dropped_for_a_branch_that_is_gone(
            typed_ref, target, side_ref,
        );
        return drop_parked_conflict(place, root, record, intent, out, line).await;
    };
    let already_contained: bool =
        is_ancestor_awaiting(place, root, tip.as_str(), head.as_str())
            .await
            .unwrap_or_default();
    if already_contained {
        let line: String = the_parked_merge_dropped_as_already_contained(
            typed_ref, target, side_ref,
        );
        return drop_parked_conflict(place, root, record, intent, out, line).await;
    }
    if conflict_check_matches(record, tip.as_str(), head.as_str()) {
        return Ok(MergeRecoveryAction::OwnerActive);
    }
    match the_saved_merge_made_again_awaiting(
        place,
        root,
        record,
        intent,
        head.as_str(),
        out,
        true,
    )
    .await?
    {
        Some(action) => return Ok(action),
        None => {
            remember_conflict_check(record, tip.as_str(), head.as_str());
            return Ok(MergeRecoveryAction::OwnerActive);
        }
    }
}

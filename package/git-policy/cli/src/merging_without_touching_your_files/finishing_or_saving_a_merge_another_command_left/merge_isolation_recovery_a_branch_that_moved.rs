//! What:
//!  What a recovery does when the branch is not at the commit the merge was computed on:
//!  the person's work is carried onto the head the branch moved to,
//!  a saved merge waits or is kept with its commit named,
//!  and a partly installed merge is refused.
//! Why:
//!   A merge that landed and was then built on by another session is still the person's merge:
//! the checkout is put back to the moved head and their work is merged onto it,
//!  rather than written back as it was before the merge,
//! which would show the merge's lines undone.
//!  A merge kept on a side ref must not vanish,
//! so its record goes and the side ref that keeps its commit stays and is named;
//! one that can be made again is made again before recovery runs
//!  (`saved_merges_made_again_on_a_moved_target.rs`).
//!  One that was only recorded has nothing to promise about its commit.
//!  The record stays until every byte of the person's is in the files,
//!  so a deletion another command's lock blocked is retried by the next command.
//!  This is a file of its own so the recovery that decides whether a merge began stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = await aBranchThatMoved({ place, record, intent, head, began, out });
//! ```

/// Whether an install of this record is being put back,
/// and taking that marker away once it is finished.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::{
    clear_put_back_marker,
    put_back_marker_exists,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// The settling of a merge whose branch moved while it was prepared or applied.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_moved::settle_moved_branch_awaiting;
/// The person's own work a merge carries,
/// the keeping of the ref that holds it,
/// and the dropping of both once it is back.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_carry::{
    carry_onto_awaiting,
    drop_the_records_refs_then_the_record_or_say,
    restore_the_capture_awaiting,
};
/// Which of a record's refs go when it is dropped.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_cleanup::SideRef;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// Whether the merge's commit is behind the head the branch moved to.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::checking_whether_a_merge_landed_in_the_branch::{
    the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting,
    the_merge_is_in_the_branch_awaiting,
};
/// What one recovery came to,
/// and the refusal that carries whether the merge began.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
    MergeRefusal,
};
/// The line a saved merge waits with.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_notice::saved_merge_waits_for_the_index_lock;
/// Whether recovery may write the index now.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::may_write;
/// Whether a merge another command left open stands in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::a_merge_is_open_in;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// Writing the notices of what recovery did.
use std::io::Write;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Settle a merge whose branch is not at the commit the merge was computed on.
/// Why:
///   What a moved branch leaves behind is one of three things,
/// and each is settled from the same evidence:
///  a merge that landed and was built on,
/// a merge saved on a side ref,
///  or a merge that was only recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function aBranchThatMoved({ place, record, intent, head, began, out }): Promise<MergeRecoveryAction>;
/// ```
pub(crate) async fn a_branch_that_moved_awaiting<W: Write + ?Sized>(
    place: &RecoveryPlace,
    record: &Path,
    intent: &MergeIntent,
    head: &str,
    began: bool,
    out: &mut W,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    let root: &Path = intent.repository_root.as_path();
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    // A merge that landed and was then built on by another session is still the person's merge: the checkout is put back
    //  to the moved head, and their own work is merged onto it rather than written back as it was before the merge, which
    //  would show the merge's lines undone. The record stays until their bytes are in the files.
    if intent.carried.is_some()
        && the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
            place, root, intent, head,
        )
        .await?
    {
        let action: MergeRecoveryAction =
            settle_moving_the_record_aside_awaiting(place, record, intent, head, out).await?;
        if action != MergeRecoveryAction::BranchMoved {
            return Ok(action);
        }
        if !carry_onto_awaiting(
            place,
            root,
            intent,
            head,
            intent.target_ref.as_deref().unwrap_or("HEAD"),
            out,
        )
        .await?
        {
            return Ok(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: true,
                landed: true,
                branch_moved: false,
            }));
        }
        drop_the_records_refs_then_the_record_or_say(
            place,
            root,
            record,
            intent,
            SideRef::Drop,
            began,
            out,
        )
        .await?;
        return Ok(MergeRecoveryAction::AlreadyLanded);
    }
    if !began && the_merge_is_in_the_branch_awaiting(place, root, intent, head).await? {
        drop_the_records_refs_then_the_record_or_say(
            place,
            root,
            record,
            intent,
            SideRef::Drop,
            began,
            out,
        )
        .await?;
        return Ok(MergeRecoveryAction::AlreadyLanded);
    }
    if intent.side_ref.is_some() {
        // A merge that is partly installed here has files and index entries nobody else can settle: its record stays,
        //  and the command is told, because dropping it would leave them with nothing that ever recovers them.
        // What: a putting back that was cut is finished onto the moved head before anything else.
        // Why:  its leftover files and entries are neither the person's nor installable on the moved head, and leaving
        //       them makes every later command refuse.
        let finished_put_back: bool = put_back_marker_exists(record);
        if finished_put_back {
            let action: MergeRecoveryAction =
                settle_moved_branch_awaiting(place, record, intent, head, true, out).await?;
            if action != MergeRecoveryAction::BranchMoved {
                return Ok(action);
            }
            clear_put_back_marker(record);
        }
        if began && !finished_put_back {
            return Err(MergeRefusal {
                error: RecoveryError(format!(
                    "A merge saved for {target} in {} is partly installed in this worktree, and {target} has moved to {} \
                     since. Its index entries and any file it had set aside are still here, so the record {} was kept and \
                     nothing was removed; the merge's commit is still where it was saved. Check `git status`, finish or \
                     undo what is staged, then remove the record {} when the checkout is as you want it.",
                    root.display(),
                    head,
                    record.display(),
                    record.display()
                )),
                began,
            });
        }
        // A saved merge behind a held commit whose branch moved after the pass ran is made again here when the capture
        //  holds only bytes of the old or new head, so the command that settled the held commit also lands the merge.
        //  The bytes removed are exactly the cached layers whose mode and blob equal the entry for that path in the old
        //  head or the moved head: those bytes are committed in a head now. A person's uncommitted edit in the same file
        //  differs from both head entries of that file, and an edit in another file differs from the head entry for that
        //  other file, so neither can be removed here; the capture still holds them and no merge is made again.
        let mut carried_left: bool = intent.carried.is_some();
        if let Some(capture) = intent.carried.as_ref() {
            let mut listings: Vec<Vec<u8>> = Vec::new();
            let mut read_failed: bool = false;
            for commit in [intent.old_oid.as_str(), head] {
                let request: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest =
                    crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest::new(
                        root,
                        &["ls-tree", "-r", "-z", "--full-tree", commit],
                    );
                match crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting(&place.git, &request).await {
                    Ok(output) if output.succeeded() => listings.push(output.stdout),
                    _ => {
                        read_failed = true;
                        break;
                    }
                }
            }
            if !read_failed {
                let filtered = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::capture_without_entries(
                    capture,
                    listings[0].as_slice(),
                    listings[1].as_slice(),
                );
                carried_left = match filtered.as_ref() {
                    None => false,
                    Some(kept) => !kept.paths.is_empty(),
                };
                if !carried_left && (intent.typed_ref.is_some() || intent.saved_behind_index_lock) {
                    let mut without: MergeIntent = intent.clone();
                    without.carried = None;
                    if let Some(action) =
                        crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_saved_merge_made_again::the_saved_merge_made_again_awaiting(
                            place, root, record, &without, head, out,
                        )
                        .await?
                    {
                        return Ok(action);
                    }
                }
            }
        }
        // A merge that a command already reported as saved must not vanish: the record goes, so nothing stops a later
        //  command, and the side ref keeps its commit and is named.
        // What: a saved merge that still names what was typed waits here rather than ending.
        // Why:  the pass before recovery makes it again on the moved branch, and takes the name off a record it will
        //       not make (`saved_merges_made_again_on_a_moved_target.rs`, issue 7290). A name still here means that
        //       pass could not try yet: the index is held, another merge is open, or the branch moved after it ran.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typedRef && !carried) { if (indexHeldOrMergeOpen) out.write(waits); return waits; }
        // ```
        if (intent.typed_ref.is_some() || intent.saved_behind_index_lock) && !carried_left {
            if a_merge_is_open_in(&place.git_dir) || !may_write(&place.git_dir, false, out) {
                let waits: String = saved_merge_waits_for_the_index_lock(
                    target,
                    intent.side_ref.as_deref().unwrap_or("its side ref"),
                    place.git_dir.join("index.lock").as_path(),
                );
                let _noted = out.write_all(waits.as_bytes());
            }
            return Ok(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: true,
            }));
        }
        if !restore_the_capture_awaiting(place, root, intent, out).await? {
            return Ok(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: true,
            }));
        }
        // The side ref stays: it is the only name that still keeps the merge's commit reachable, and the line says so.
        drop_the_records_refs_then_the_record_or_say(
            place,
            root,
            record,
            intent,
            SideRef::Keep,
            began,
            out,
        )
        .await?;
        return Ok(MergeRecoveryAction::SavedBranchMoved);
    }
    let action: MergeRecoveryAction =
        settle_moved_branch_awaiting(place, record, intent, head, true, out).await?;
    if action == MergeRecoveryAction::BranchMoved {
        // The person's bytes come back before the ref that keeps them goes, and the record that names both goes last, so a
        //  deletion another command's lock blocked is retried by the next command.
        if !restore_the_capture_awaiting(place, root, intent, out).await? {
            return Ok(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: true,
            }));
        }
        drop_the_records_refs_then_the_record_or_say(
            place,
            root,
            record,
            intent,
            SideRef::Drop,
            true,
            out,
        )
        .await?;
    }
    return Ok(action);
}

/// What:
///  Put the merge's paths at the moved head while the record stays,
/// so the person's work can be carried onto it.
/// Why:
///  The record is the only thing that names the capture,
/// and the carry needs it until the bytes are in the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const action = await settleMovedBranch({ place, record, intent, movedTo, keepRecord: true });
/// ```
async fn settle_moving_the_record_aside_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    record: &Path,
    intent: &MergeIntent,
    moved_to: &str,
    out: &mut W,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    return settle_moved_branch_awaiting(place, record, intent, moved_to, true, out).await;
}

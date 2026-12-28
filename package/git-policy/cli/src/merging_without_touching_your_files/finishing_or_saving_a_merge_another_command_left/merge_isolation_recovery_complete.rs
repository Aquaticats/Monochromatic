//! What:
//!  Finishing a merge from its record:
//! the install of the index entries and the files,
//! then the branch move,
//! with the checks the branch move needs.
//! Why:
//!  The decision that a merge must be finished is made in `merge_isolation_recovery.rs`,
//! and the writes it ends in are a file of their own,
//! which is also what keeps that decision's file under the package's line limit.
//!  The last look at `HEAD` sits beside the write because the two are one step's neighbours:
//! `git update-ref` verifies the branch
//!  and not the worktree,
//! so a worktree that switched branch is met by one read after the write and put back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await complete({ place, root, record, intent, changes, judgements, installedBefore, stderr });
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_moved::settle_moved_branch_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_install::install_entries_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::put_the_install_back_awaiting;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    resolve_commit_awaiting,
    symbolic_ref_awaiting,
};
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::checking_whether_a_merge_landed_in_the_branch::the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::partly_installed;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::untouched;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    Installed,
    MergeRecoveryAction,
    MergeRefusal,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_refusals::{
    a_branch_that_could_not_be_put_back,
    a_landed_merge_in_another_branchs_worktree,
    a_worktree_that_switched,
    an_installed_merge_behind_a_held_index,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::Judged;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_checked_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use std::path::Path;

/// What:
///  Bring the index entries and the worktree files of the changed paths to the merged state,
/// then move the branch.
/// Why:
///   The index entries are set first so a file written by `checkout-index` is recorded with the object it holds;
///  deletions go before writes so a file replaced by a directory of the same name can be created;
///  the branch moves last,
/// by compare-and-swap against the old commit,
/// so a branch that moved meanwhile is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function complete({ place, root, intent, changes, standings }): Promise<void>;
/// ```
pub async fn complete_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    changes: &[Change],
    judgements: &[Judged],
    installed_before: bool,
    out: &mut W,
) -> Result<Installed, MergeRefusal> {
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    // A control reaches this instant to move the branch as another command would, between recovery's reading of it and this look.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("merge-recovery-before-install-look");
    if !installed_before {
        let now: Option<String> = resolve_commit_awaiting(place, root, target)
            .await
            .map_err(partly_installed)?;
        if let Some(head) = now.as_deref()
            && head != intent.old_oid
        {
            if head == intent.new_oid {
                return Ok(Installed::Written);
            }
            let landed: bool = the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
                place, root, intent, head,
            )
            .await?;
            if landed {
                let settled: MergeRecoveryAction =
                    settle_moved_branch_awaiting(place, record, intent, head, true, out).await?;
                if matches!(settled, MergeRecoveryAction::IndexHeld(_)) {
                    return Ok(Installed::IndexHeld);
                }
                return Ok(Installed::Written);
            }
            return Err(untouched(RecoveryError(format!(
                "A merge in {} could not be installed because {target} moved to {head} before its index entries and files were written. \
                 Nothing was changed and the record {} was kept; run any git command again to finish or settle it.",
                root.display(),
                record.display()
            ))));
        }
    }
    let installed: Installed = match install_entries_awaiting(
        place,
        root,
        changes,
        judgements,
        installed_before,
        intent.owner.transaction_id.as_str(),
        out,
    )
    .await
    {
        Ok(found) => found,
        Err(refusal) => {
            let now: Option<String> = resolve_commit_awaiting(place, root, target)
                .await
                .unwrap_or(None);
            if let Some(head) = now.as_deref()
                && head != intent.old_oid
            {
                if head == intent.new_oid {
                    return Ok(Installed::Written);
                }
                let landed: bool = the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
                    place, root, intent, head,
                )
                .await?;
                if landed {
                    let settled: MergeRecoveryAction =
                        settle_moved_branch_awaiting(place, record, intent, head, true, out)
                            .await?;
                    if matches!(settled, MergeRecoveryAction::IndexHeld(_)) {
                        return Ok(Installed::IndexHeld);
                    }
                    return Ok(Installed::Written);
                }
            }
            return Err(refusal);
        }
    };
    if installed == Installed::IndexHeld {
        // A merge that was already installed has nothing to defer: a command that went on would read it as another session's
        //  staged work, so it is stopped and told what is there.
        if installed_before {
            return Err(partly_installed(an_installed_merge_behind_a_held_index(
                intent.target_ref.as_deref().unwrap_or("HEAD"),
                root,
                place.git_dir.join("index.lock").as_path(),
                record,
            )));
        }
        return Ok(Installed::IndexHeld);
    }
    // The checkout was checked for its branch before anything was installed; this is the one more look before the branch moves,
    //  because another command can switch the worktree between the two while both branches name the same commit.
    let checked_out: Option<String> = symbolic_ref_awaiting(place, root)
        .await
        .map_err(partly_installed)?;
    if checked_out != intent.target_ref {
        return Err(partly_installed(RecoveryError(format!(
            "A merge of {} in {} was installed here, and this worktree now has {} checked out: the branch was not moved and the \
             record was kept. Check out {} in this worktree and run any git command again.",
            intent.target_ref.as_deref().unwrap_or("a detached HEAD"),
            root.display(),
            checked_out.as_deref().unwrap_or("a detached HEAD"),
            intent.target_ref.as_deref().unwrap_or("a detached HEAD")
        ))));
    }
    if let Err(error) = crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase(
        crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase::MergeRecoveryInstalled,
        None,
    ) {
        return Err(partly_installed(RecoveryError(format!("{error}"))));
    }
    // A control reaches this instant to switch the worktree as another command would, between the last look and the write.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("before-the-branch-write");
    let message: String = String::from(
        "merge: Merge made by the 'ort' strategy. (completed by monochromatic-git-policy-cli recovery)",
    );
    let mut arguments: Vec<&str> = vec!["update-ref", "-m", message.as_str()];
    if intent.target_ref.is_none() {
        arguments.push("--no-deref");
    }
    arguments.push(target);
    arguments.push(intent.new_oid.as_str());
    arguments.push(intent.old_oid.as_str());
    if let Err(error) =
        run_git_checked_awaiting(&place.git, &GitRequest::new(root, &arguments)).await
    {
        // Another command may have landed this same merge between the branch's read and this write,
        //  or landed a merge of the same two commits made again under another commit id:
        //  its second parent and carried work are in the branch now, so this merge is landed and not a refusal to report.
        //  A checkout another command switched meanwhile keeps the record, as it does for a merge found landed.
        let now_names: Option<String> = match resolve_commit_awaiting(place, root, target).await {
            Ok(found) => found,
            Err(question) => {
                return Err(MergeRefusal {
                    error: question,
                    began: true,
                });
            }
        };
        let landed_there: bool = match now_names.as_deref() {
            Some(found) if found == intent.new_oid => true,
            Some(found) => {
                match the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
                    place, root, intent, found,
                )
                .await
                {
                    Ok(held) => held,
                    Err(refusal) => return Err(refusal),
                }
            }
            None => false,
        };
        if landed_there {
            let landed_here: Option<String> = symbolic_ref_awaiting(place, root)
                .await
                .map_err(partly_installed)?;
            if landed_here != intent.target_ref {
                return Err(partly_installed(
                    a_landed_merge_in_another_branchs_worktree(
                        target,
                        root,
                        landed_here.as_deref(),
                        record,
                    ),
                ));
            }
            if let Some(found) = now_names.as_deref()
                && found != intent.new_oid
            {
                let settled: MergeRecoveryAction =
                    settle_moved_branch_awaiting(place, record, intent, found, true, out).await?;
                if matches!(settled, MergeRecoveryAction::IndexHeld(_)) {
                    return Ok(Installed::IndexHeld);
                }
            }
            return Ok(Installed::Written);
        }
        // What: put the install back only while the branch still names the old commit.
        // Why:  when another command moved the branch, old content written over the new head would stage a revert of it.
        if now_names.as_deref() == Some(intent.old_oid.as_str()) {
            // A reference lock that refused the branch write is a wait with the install put back, never a stop that leaves
            //  the merge partly installed; keep a record without a side ref on one before anything is put back, then put back
            //  the branch's own content and the person's captured work.
            let saved: crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back_saving::SavedForPutBack =
                crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back_saving::save_merge_before_put_back(place, root, intent)?;
            match put_the_install_back_awaiting(
                place,
                root,
                record,
                &saved.intent,
                changes,
                out,
            )
            .await?
            {
                crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::PutBackEnding::Done
                | crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::PutBackEnding::RestoreWaits => {
                    return Ok(Installed::PutBack {
                        side_ref: saved.side_ref,
                        lock: saved.lock,
                    });
                }
                crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::PutBackEnding::PathsWait => {
                    return Err(MergeRefusal {
                        error: RecoveryError(error.to_string()),
                        began: true,
                    });
                }
            }
        }
        if let Some(found) = now_names.as_deref() {
            let settled: MergeRecoveryAction =
                settle_moved_branch_awaiting(place, record, intent, found, true, out).await?;
            if matches!(settled, MergeRecoveryAction::IndexHeld(_)) {
                return Ok(Installed::IndexHeld);
            }
            if settled == MergeRecoveryAction::BranchMoved {
                return Err(MergeRefusal {
                    error: RecoveryError(format!(
                        "{target} moved to {found} while this merge's index entries and files were installed. They were put back to the \
                         moved head's content and the record {} was kept; run any git command again to settle it.",
                        record.display()
                    )),
                    began: false,
                });
            }
            return Ok(Installed::Written);
        }
        // The branch could not be read after the refusal, so nothing proves it still names the old commit.
        return Err(MergeRefusal {
            error: RecoveryError(error.to_string()),
            began: true,
        });
    }
    // The move is checked once more, because another command can switch the worktree in the instant between the last look and
    //  the write. A worktree that now belongs to another branch gets the branch put back and keeps the record; its index entries
    //  and files are still there, so the diagnostic says so rather than claim the checkout is clean.
    let after: Option<String> = symbolic_ref_awaiting(place, root)
        .await
        .map_err(partly_installed)?;
    if after != intent.target_ref {
        let mut undo: Vec<&str> = vec!["update-ref"];
        if intent.target_ref.is_none() {
            undo.push("--no-deref");
        }
        undo.push(target);
        undo.push(intent.old_oid.as_str());
        undo.push(intent.new_oid.as_str());
        if let Err(error) =
            run_git_checked_awaiting(&place.git, &GitRequest::new(root, &undo)).await
        {
            // The record is kept either way, but the person must not read that the branch was put back when it still names
            //  the merge (a trial reviewer's finding).
            return Err(partly_installed(a_branch_that_could_not_be_put_back(
                target,
                root,
                after.as_deref(),
                record,
                error.to_string().as_str(),
            )));
        }
        return Err(partly_installed(a_worktree_that_switched(
            target,
            root,
            after.as_deref(),
            record,
        )));
    }
    return Ok(Installed::Written);
}

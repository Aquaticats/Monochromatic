//! What:
//!  The merge a command saves for a later one:
//!  its commit kept on a side ref,
//!  the record that names that ref and the person's captured bytes,
//!  and the line the person reads instead of a refusal,
//!  and the refusal a merge takes when the branch moved before it could be saved.
//! Why:
//!  A merge that cannot reach the checkout now is never a failed merge
//!  (`SPEC.md`,
//!  "Merges and commits never fail"):
//!  the branch does not move,
//!  the command exits 0,
//!  and the next git command in the worktree finishes the merge once the index is free.
//!  Three instants end here,
//!  and each one is named by the `why` it passes,
//!  and a save that cannot be named ends with the truth about the checkout rather than a refusal:
//!  a lock the merge found when it looked,
//!  a lock another program took after that look,
//!  and a lock that stopped both Git's own update and the putting back of the person's own bytes.
//!  A save is a promise that a later command finishes this very merge,
//! and only a branch still standing where the merge was made can keep it:
//! a branch that moved first is refused,
//! never saved,
//! because no later command could land it
//!  (`SPEC.md`,
//! "Merging";
//! issue 6473).
//!  The writing half that calls this is `merge_isolation_apply.rs`,
//!  and the step ending that also reaches it is `merge_isolation_apply_stops.rs`;
//!  both are at their code-line limit,
//!  and the words are `merge_isolation_apply_findings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const saved = await saveForALaterFinish({ session, plan, intent, record, reference, why });
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The named step a control stops this program at.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_record::reach_phase;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
/// A transaction identifier of the record that names the save.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The merge another command left open in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The words a saved merge prints,
/// and the lines for a save that could not be made,
/// built from the bytes the settle left where they are,
/// and the lines for a merge the branch moved under before it could be saved.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::{
    BytesAfterAFailedMerge,
    WhyTheMergeIsSaved,
    a_deferred_save_finding,
    a_merge_the_branch_moved_before_its_save,
    a_merge_the_branch_moved_before_its_save_behind_the_lock,
    a_save_behind_a_held_commit,
    a_save_behind_an_open_merge,
};
/// What stood in the checkout and the lines for a save that could not be kept or recorded.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings_what_stood_in_the_checkout::{
    WhatStoodInTheCheckout,
    a_merge_that_could_not_be_kept,
    a_merge_whose_save_could_not_be_recorded,
};
/// Real Git,
/// which keeps the commit on the side ref.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The intent record,
/// written once per saved merge,
/// and the settling of this command's own record before a refusal.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    remove_merge_intent,
    write_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery::settle_failed_merge;
/// The command's own ending.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    BRANCH_MOVED_EXIT_CODE,
    Bail,
    IsolatedMerge,
    Plan,
    TAG,
    refused,
};
/// The ref the person typed,
/// which a saved merge keeps.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_save_records_the_ref_that_was_typed::the_ref_the_person_typed;
/// The failure rendering for a state that cannot be read.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure_with_hint,
};
/// One Git command's output.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// `Path` is a borrowed filesystem path,
/// and `PathBuf` an owned one.
use std::path::{
    Path,
    PathBuf,
};
/// The clock a side ref's number starts from.
use std::time::SystemTime;

/// What held the checkout against this merge's own apply,
/// so its result is kept beside the checkout for a later command instead.
/// Why:
///  Two things stop a merge that has nothing of itself in the checkout from applying:
///  another program's hold on `index.lock`,
///  and another merge this checkout has not concluded.
///  Each ends in its own line,
///  and one record names both here so no caller words them,
///  and a third such thing is a variant rather than a second save path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatHeldTheCheckout = { kind: 'the-index-lock'; why: WhyTheMergeIsSaved } | { kind: 'an-open-merge'; open: AnOpenMerge };
/// ```
pub(crate) enum WhatHeldTheCheckout<'a> {
    /// Another program holds this repository's index,
    /// as the wait that reads it words the hold.
    TheIndexLock(&'a WhyTheMergeIsSaved),
    /// A merge another command left open in this checkout has not concluded.
    AnOpenMerge(&'a AnOpenMerge),
    /// An earlier held commit of this branch still waits for a lock.
    HeldCommit(&'a crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held),
}

/// What:
///  How many names are tried when the merge is kept on a side ref.
/// Why:
///   A name a landing already kept is never written over;
/// the next number is tried instead,
/// and a host that took all of them is a refusal rather than a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_REF_ATTEMPTS = 8;
/// ```
const SIDE_REF_ATTEMPTS: u128 = 8;

/// What:
///  Keep the merge commit on `refs/cli-git/kept/<number>`,
/// which only a deletion removes,
/// and return the name it took.
/// Why:
///   The record that names the merge is not enough:
/// `git gc` collects a commit nothing points at,
/// and a deferred merge must still be finishable after the lock frees.
/// The write is an `update-ref` whose old value is all zeros,
/// so a name another command kept is never written over,
/// and the walk to the next number is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keepOnASideRef(session, mergeOid): string | undefined; // update-ref --no-deref refs/cli-git/kept/<ms+n> <oid> 0000...
/// ```
pub(crate) fn keep_on_a_side_ref(
    session: &Session,
    merge_oid: &str,
) -> Option<String> {
    let zeros: String = "0".repeat(merge_oid.len());
    let first: u128 = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_millis();
    for step in 0..SIDE_REF_ATTEMPTS {
        let name: String = format!("refs/cli-git/kept/{}", first + step);
        let made: GitOutput = session
            .run(&[
                "update-ref",
                "--no-deref",
                name.as_str(),
                merge_oid,
                zeros.as_str(),
            ])
            .ok()?;
        if made.succeeded() {
            return Some(name);
        }
    }
    return None;
}

/// What:
///  The short name a line gives the branch the merge was computed for.
/// Why:
///   The record keeps the whole reference,
/// and a person reads `main`,
/// not `refs/heads/main`;
/// a merge made from a detached HEAD has no branch at all,
/// so the line names the thing that moved instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchWord = (intent) => intent.targetRef?.replace(/^refs\/heads\//, '') ?? "the checkout's HEAD";
/// ```
fn branch_word(intent: &MergeIntent) -> String {
    let Some(reference) = intent.target_ref.as_deref() else {
        return String::from("the checkout's HEAD");
    };
    return String::from(reference.strip_prefix("refs/heads/").unwrap_or(reference));
}

/// What:
///  Whether the branch the merge was computed for now names a commit other than the one the merge started from.
/// Why:
///   A merge commit's first parent is the head it was made on,
/// and Git's fast-forward moves the branch only from there,
/// so a branch
///  that names another commit cannot take this merge as it was made;
///  a read that did not happen proves nothing about the branch and leaves the save as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved = git(['rev-parse', '--verify', '--quiet', `${ref}^{commit}`]).trim() !== intent.oldOid;
/// ```
pub(crate) fn the_branch_moved(
    session: &Session,
    intent: &MergeIntent,
) -> bool {
    let spec: String = match intent.target_ref.as_deref() {
        Some(reference) => format!("{reference}^{{commit}}"),
        None => String::from("HEAD^{commit}"),
    };
    let read: GitOutput = match session.run(&["rev-parse", "--verify", "--quiet", spec.as_str()]) {
        Ok(found) => found,
        // A Git that could not start leaves the branch unread, which is no evidence that it moved.
        Err(_unread) => return false,
    };
    if !read.succeeded() {
        // The branch cannot be resolved now, which says nothing about where it stands.
        return false;
    }
    return String::from_utf8_lossy(read.stdout.as_slice()).trim() != intent.old_oid.as_str();
}

/// What:
///  Answer a merge whose branch moved before it could be saved:
/// settle the record this command wrote,
/// and refuse.
/// Why:
///   Nothing of the merge is in the checkout,
/// so nothing is lost by running it again,
/// and the record must not stay:
///  a kept record is what a later command would settle as a merge nothing can land.
///  A lock that stops the settle keeps the record and the line says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleFailedMerge(place, record, intent, stderr); return refused(BRANCH_MOVED_EXIT_CODE, theLine);
/// ```
fn refuse_the_moved_branch(
    session: &Session,
    plan: &Plan<'_>,
    intent: &MergeIntent,
    record: &Path,
    reference: &str,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> Result<IsolatedMerge, Bail> {
    let place: RecoveryPlace = RecoveryPlace::settling(&session.context, plan.git_dir, plan.root);
    let branch: String = branch_word(intent);
    return match settle_failed_merge(&place, record, intent, &mut std::io::stderr()) {
        // Nothing of the merge was installed, so the record and the capture are gone and the person's bytes are where they were.
        Ok(
            MergeRecoveryAction::Discarded
            | MergeRecoveryAction::BranchMoved
            | MergeRecoveryAction::SavedBranchMoved
            | MergeRecoveryAction::MergedAgain,
        ) => Err(refused(
            BRANCH_MOVED_EXIT_CODE,
            a_merge_the_branch_moved_before_its_save(reference, branch.as_str()),
        )),
        // Another command landed this very merge in the instant this one read the branch, so there is nothing to report but that.
        Ok(MergeRecoveryAction::AlreadyLanded | MergeRecoveryAction::Completed) => {
            Ok(IsolatedMerge::Finished {
                code: 0,
                stdout: String::new(),
                stderr: format!(
                    "monochromatic-git-policy-cli: git merge {reference}: the merge is in the branch.\n"
                ),
            })
        }
        // The lock that stopped the merge stopped the settle too, so the record stays and a later command puts the bytes back.
        Ok(_) => Err(refused(
            BRANCH_MOVED_EXIT_CODE,
            a_merge_the_branch_moved_before_its_save_behind_the_lock(
                reference,
                branch.as_str(),
                bytes,
            ),
        )),
        Err(error) => Err(refused(
            2,
            render_engine_failure_with_hint(
                0,
                EngineFailureCode::ContentUnavailable,
                error.error.0.as_str(),
                None,
            ),
        )),
    };
}

/// What:
///  Save a merge that met an index lock it may not clear:
/// keep its commit on a side ref,
/// record that the checkout is still to be finished,
/// say so,
/// and end with status 0.
/// Why:
///   The owner's answer for a live foreign `index.lock` (`SPEC.md`,
/// "Merges and commits never fail") is that a merge saves its result on a side ref,
/// exits 0,
/// and finishes the checkout when the lock frees.
/// A second record,
///  created once like every other,
/// names the side ref,
/// the merge,
/// and the same capture of the person's bytes the first record names,
/// so the next command finishes this very merge even though nothing of it is in the checkout yet.
/// Once it is durable the first record goes,
///  so one merge leaves one record and a kill at any instruction leaves at least one.
/// A merge whose commit cannot be kept that way is not saved,
/// and the line says so and what the next command does with the person's own bytes,
/// rather than refusing a checkout the clear already changed.
///  A merge whose branch moved before this point is refused instead of saved,
/// with its record settled first,
///  because a save promises a later command that finishes this very merge and no command can finish one the branch
///  has moved past (`SPEC.md`,
/// "Merging";
/// issue 6473).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function saveForALaterFinish({ session, plan, intent, record, reference, why, thePathsWereCleared }): Promise<IsolatedMerge>;
/// ```
pub(crate) fn save_for_a_later_finish(
    session: &Session,
    plan: &Plan<'_>,
    intent: &MergeIntent,
    record: &Path,
    reference: &str,
    hold: WhatHeldTheCheckout<'_>,
    the_paths_were_cleared: bool,
) -> Result<IsolatedMerge, Bail> {
    let lock: PathBuf = plan.git_dir.join("index.lock");
    // The ref the captured bytes are kept on, when this merge captured any: every line here names it, because a restore the
    //  lock stopped leaves those bytes only there and the person has to be told where they are.
    let mut kept: Option<&str> = None;
    if let Some(capture) = plan.carried.as_ref() {
        kept = capture.reference.as_deref();
    }
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared,
        kept_on: kept,
    };
    // What: what stood in the checkout, in the words the failure lines take.
    // Why:  the index lock and an open merge end differently, and every line needs the right one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stood = hold.kind === 'an-open-merge' ? { kind: 'open-merge', open: hold.open } : { kind: 'index-lock', lock: indexLock };
    // ```
    let stood: WhatStoodInTheCheckout<'_> = match &hold {
        WhatHeldTheCheckout::TheIndexLock(_) => {
            WhatStoodInTheCheckout::TheIndexLock(lock.as_path())
        }
        WhatHeldTheCheckout::AnOpenMerge(open) => WhatStoodInTheCheckout::AnOpenMerge(open),
        WhatHeldTheCheckout::HeldCommit(held) => WhatStoodInTheCheckout::HeldCommit(held),
    };
    // The branch is read before anything of the save is written: a merge built on a head the branch no longer names can never be
    //  finished by a later command, so saving it would report a merge that never lands (issue 6473).
    if the_branch_moved(session, intent) {
        return refuse_the_moved_branch(session, plan, intent, record, reference, &bytes);
    }
    let mut later: MergeIntent = intent.clone();
    // A save behind another program's held index lock makes its merge again from the commit that was typed, never from the branch name it may have moved on to.
    later.saved_behind_index_lock = matches!(
        &hold,
        WhatHeldTheCheckout::TheIndexLock(_) | WhatHeldTheCheckout::HeldCommit(_)
    );
    // What: the ref the person typed is kept with every saved merge.
    // Why:  the target can move before a later command finishes this one, behind an index lock as behind an open
    //       merge, and that command needs the name to make the merge again (issue 7290; for the open merge,
    //       `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    //       "After the open merge is concluded, the next git command merges the typed branch again").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // later.typedRef = theRefThePersonTyped(session, reference);
    // ```
    later.typed_ref = the_ref_the_person_typed(session, reference);
    // The record's own identifier is made before anything is written, so a source that cannot answer leaves nothing behind.
    later.owner.transaction_id = match random_uuid() {
        Ok(id) => id,
        // A save that cannot be named is not made: the record this command wrote still puts the person's bytes back, and the
        //  merge is theirs to run again.
        Err(error) => {
            debug(
                TAG,
                format!(
                    "the merge could not be given an identifier for a later finish: {}",
                    error.0
                )
                .as_str(),
            );
            return Ok(the_merge_is_not_saved(reference, &stood, &bytes));
        }
    };
    let Some(side_ref) = keep_on_a_side_ref(session, plan.new_oid) else {
        return Ok(the_merge_is_not_saved(reference, &stood, &bytes));
    };
    later.side_ref = Some(side_ref.clone());
    if let Err(error) = write_merge_intent(plan.git_dir, &later) {
        debug(
            TAG,
            format!("the save of the merge could not be recorded: {error}").as_str(),
        );
        return Ok(IsolatedMerge::Finished {
            code: 0,
            stdout: String::new(),
            stderr: a_merge_whose_save_could_not_be_recorded(
                reference,
                &stood,
                side_ref.as_str(),
                plan.new_oid,
                &bytes,
            ),
        });
    }
    // A control stops the command here, where both records stand.
    reach_phase(Phase::MergeSavedRecordWritten)?;
    // What: the record this command wrote before it looked at the checkout is removed, now that the saved record is
    //       written and synced.
    // Why:  one merge leaves one record. A command killed before this line leaves both, and recovery drops the first
    //       (`merge_isolation_recovery_records_saved_twice.rs`); a removal that fails leaves the same pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { removeMergeIntent(record); } catch (error) { debug(error); }
    // ```
    if let Err(error) = remove_merge_intent(record) {
        debug(
            TAG,
            format!(
                "the record {} that the saved record replaces could not be removed: {error}",
                record.display()
            )
            .as_str(),
        );
    }
    debug(TAG, format!("the merge is saved on {side_ref}").as_str());
    let said: String = match &hold {
        WhatHeldTheCheckout::TheIndexLock(why) => {
            a_deferred_save_finding(reference, lock.as_path(), side_ref.as_str(), why, &bytes)
        }
        WhatHeldTheCheckout::AnOpenMerge(open) => {
            a_save_behind_an_open_merge(reference, side_ref.as_str(), open, &bytes)
        }
        WhatHeldTheCheckout::HeldCommit(held) => {
            a_save_behind_a_held_commit(reference, side_ref.as_str(), held, &bytes)
        }
    };
    return Ok(IsolatedMerge::Finished {
        code: 0,
        stdout: String::new(),
        stderr: said,
    });
}

/// What:
///  Save a merge whose wait for another merge in this checkout ended with that merge still open,
///  or make the round again when that merge concluded while this merge was computed.
/// Why:
///   One ending is the state the wait left:
///  the branch has not moved and nothing of this merge is in the checkout,
///  so the merge is kept beside the checkout exactly as a merge behind a live lock is
///  (`SPEC.md`,
///  "Merges and commits never fail").
///  The other is the instant between the wait and here:
///  the open merge may have concluded,
///  and a merge built on a head the branch no longer names can neither apply nor be saved,
///  so its own record is settled first and the round is made again on the head that merge left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function saveBehindAnOpenMerge({ session, plan, intent, record, reference, open }): Promise<IsolatedMerge>;
/// ```
pub(crate) fn save_behind_an_open_merge(
    session: &Session,
    plan: &Plan<'_>,
    intent: &MergeIntent,
    record: &Path,
    reference: &str,
    open: &AnOpenMerge,
) -> Result<IsolatedMerge, Bail> {
    if the_branch_moved(session, intent) {
        let place: RecoveryPlace =
            RecoveryPlace::settling(&session.context, plan.git_dir, plan.root);
        let _settled = settle_failed_merge(&place, record, intent, &mut std::io::stderr());
        return Err(Bail::Again(String::from(
            "the merge that was open in this checkout concluded while this merge was computed",
        )));
    }
    return save_for_a_later_finish(
        session,
        plan,
        intent,
        record,
        reference,
        WhatHeldTheCheckout::AnOpenMerge(open),
        false,
    );
}

/// What:
///  The ending of a merge whose save could not be made,
///  which says what the checkout holds and what the next command does with it.
/// Why:
///   A merge that fails on another program's lock is never a failed merge (`SPEC.md`,
/// "Merges and commits never fail"),
/// so this exits 0 with the truth rather than refusing a checkout the clear changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notSaved = (reference, held, bytes) => finished(0, aMergeThatCouldNotBeKept(reference, held, bytes));
/// ```
fn the_merge_is_not_saved(
    reference: &str,
    held: &WhatStoodInTheCheckout<'_>,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> IsolatedMerge {
    return IsolatedMerge::Finished {
        code: 0,
        stdout: String::new(),
        stderr: a_merge_that_could_not_be_kept(reference, held, bytes),
    };
}

/// Controls for the doc each item of this file carries stay out of the release executable.
#[cfg(test)]
#[path = "merge_isolation_apply_save_docs_tests.rs"]
mod docs_tests;

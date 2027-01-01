//! What:
//!  The person's own work a merge carries,
//! across the two moves the recovery of a merge can make:
//!  the carry into a merge that landed,
//!  the carry onto a moved head,
//!  and the putting back for a merge that did not land.
//! Why:
//!  A merge replaces exactly the paths this work holds,
//! so every byte of it is in the record's capture before a path changes,
//!  and putting it back is what makes the record removable;
//! the carries have a file of their own because each is one awaited sequence of reads and writes over the same capture
//! (`merge_isolation_recovery.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const carried = await carryTheCapture({ place, root, intent, stderr });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_apply::carry_awaiting;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_apply_clear_and_restore::restore_awaiting;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::LandedFile;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_notice::report_lines;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::changes_between_awaiting;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::LockWait;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// Where the record of one merge stands.
/// A refusal names it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRefusal,
    partly_installed,
};
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_steps::merge_changes_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use std::io::Write;
use std::path::Path;

use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_cleanup::{
    SideRef,
    drop_the_records_refs_then_the_record,
};
/// What:
///  Merge the person's own work in the merge's paths with the merge,
/// and say whether it is back.
/// Why:
///   A merge that landed holds the merge's content at those paths,
/// so their bytes are in the capture and nowhere else;
/// the carry is idempotent,
/// so a kill between two paths is finished by the next command with the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function carryTheCapture({ place, root, intent, out }): Promise<boolean>;
/// ```
pub(crate) async fn carry_the_capture_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    landed: &[LandedFile],
    out: &mut W,
) -> Result<bool, MergeRefusal> {
    let Some(capture) = intent.carried.as_ref() else {
        return Ok(true);
    };
    let changes: Vec<Change> = merge_changes_awaiting(place, root, intent)
        .await
        .map_err(partly_installed)?;
    // What the command that moved the checkout read, which is the one thing that tells the file Git wrote from a save whose
    //  bytes accept the whole merge: a reading that names no path leaves the bytes as all the evidence, as before
    //  (`merge_isolation_carry_landed.rs`).
    match carry_awaiting(
        &place.git,
        root,
        place.git_dir.as_path(),
        changes.as_slice(),
        capture,
        landed,
        intent.owner.transaction_id.as_str(),
        LockWait::WhileFinishing,
        out,
    )
    .await
    {
        Ok(report) => {
            for line in report_lines("", &report) {
                let _noted = out.write_all(format!("{line}\n").as_bytes());
            }
            return Ok(true);
        }
        // A lock that stays held leaves everything to the next command, which carries the same bytes.
        Err(CarryFailure::IndexHeld(lock)) => {
            debug(
                "recoverInterruptedMerges",
                format!("the work a merge carries waits for {lock}").as_str(),
            );
            return Ok(false);
        }
        Err(other) => {
            let record = intent_path(
                place.git_dir.as_path(),
                intent.owner.transaction_id.as_str(),
            );
            return Err(MergeRefusal {
                error: RecoveryError(the_work_could_not_be_carried(
                    &other,
                    intent,
                    record.as_path(),
                    true,
                )),
                began: true,
            });
        }
    }
}

/// What:
///  Merge the person's own work with the tree of one commit,
/// which is the moved head when the branch was built on the merge.
/// Why:
///   A carry onto the old merge's own commit would leave the moved head's later changes out of the files,
/// and a carry onto the moved head keeps them.
///  Each line names the command the person typed,
/// which is the merge itself for a command that is still running
///  and the branch a recovery finished the merge on otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function carryOnto({ place, root, intent, end, command, out }): Promise<boolean>;
/// ```
pub(crate) async fn carry_onto_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    end: &str,
    command: &str,
    out: &mut W,
) -> Result<bool, MergeRefusal> {
    let Some(capture) = intent.carried.as_ref() else {
        return Ok(true);
    };
    let mut changes: Vec<Change> =
        changes_between_awaiting(&place.git, root, intent.old_oid.as_str(), end)
            .await
            .map_err(the_changes_could_not_be_read)?;
    // A captured path the moved head left alone is not in that difference, so the merge's own side of it is what the person's
    //  work merges with.
    let merge: Vec<Change> = merge_changes_awaiting(place, root, intent)
        .await
        .map_err(partly_installed)?;
    for entry in &capture.paths {
        if the_change_of(changes.as_slice(), entry.path.as_slice()).is_some() {
            continue;
        }
        if let Some(change) = the_change_of(merge.as_slice(), entry.path.as_slice()) {
            changes.push(change.clone());
        }
    }
    // The reading this carry judges against is the one taken now,
    //  never the one the merge published: the settling before it wrote the moved head's entries into these files itself, so the
    //  published entries stand no longer and every captured path would be read as someone else's write. A path written again
    //  between this read and the carry's own read of it is caught by `the_file_git_landed` and kept as it is
    //  (`merge_isolation_carry_landed.rs`).
    let mut written_paths: Vec<Vec<u8>> = Vec::with_capacity(capture.paths.len());
    for entry in &capture.paths {
        written_paths.push(entry.path.clone());
    }
    let written: Vec<LandedFile> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_of(root, written_paths.as_slice());
    match carry_awaiting(
        &place.git,
        root,
        place.git_dir.as_path(),
        changes.as_slice(),
        capture,
        written.as_slice(),
        intent.owner.transaction_id.as_str(),
        LockWait::WhileFinishing,
        out,
    )
    .await
    {
        Ok(report) => {
            for line in report_lines(command, &report) {
                let _noted = out.write_all(format!("{line}\n").as_bytes());
            }
            return Ok(true);
        }
        Err(CarryFailure::IndexHeld(lock)) => {
            debug(
                "recoverInterruptedMerges",
                format!("the work a merge carries waits for {lock}").as_str(),
            );
            return Ok(false);
        }
        Err(other) => {
            let record = intent_path(
                place.git_dir.as_path(),
                intent.owner.transaction_id.as_str(),
            );
            return Err(MergeRefusal {
                error: RecoveryError(the_work_could_not_be_carried(
                    &other,
                    intent,
                    record.as_path(),
                    true,
                )),
                began: true,
            });
        }
    }
}

/// What:
///  Put the person's own work back exactly as it was captured,
/// for a merge that does not land.
/// Why:
///   The clear may have run before the merge did,
/// so the checkout can hold the branch's content where their bytes were;
/// a merge that is abandoned gives them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function restoreTheCapture({ place, root, intent, out }): Promise<boolean>;
/// ```
pub(crate) async fn restore_the_capture_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Result<bool, MergeRefusal> {
    let Some(capture) = intent.carried.as_ref() else {
        return Ok(true);
    };
    let changes: Vec<Change> = merge_changes_awaiting(place, root, intent)
        .await
        .map_err(partly_installed)?;
    match restore_awaiting(
        &place.git,
        root,
        place.git_dir.as_path(),
        changes.as_slice(),
        capture,
        intent.owner.transaction_id.as_str(),
        LockWait::WhileFinishing,
        out,
    )
    .await
    {
        Ok(()) => return Ok(true),
        // A lock that stays held leaves everything to the next command.
        Err(CarryFailure::IndexHeld(lock)) => {
            debug(
                "recoverInterruptedMerges",
                format!("the work a merge puts back waits for {lock}").as_str(),
            );
            return Ok(false);
        }
        Err(other) => {
            let record = intent_path(
                place.git_dir.as_path(),
                intent.owner.transaction_id.as_str(),
            );
            return Err(MergeRefusal {
                error: RecoveryError(the_work_could_not_be_carried(
                    &other,
                    intent,
                    record.as_path(),
                    false,
                )),
                began: true,
            });
        }
    }
}

/// The refusal for work of the person's that could not be put back,
/// naming what stopped it,
/// whether the branch already holds the merge,
/// and where the bytes are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWorkCouldNotBeCarried = (failure: CarryFailure, intent: MergeIntent, record: string, mergeLanded: boolean) => `... ${failure.detail} ...`;
/// ```
pub(crate) fn the_work_could_not_be_carried(
    failure: &CarryFailure,
    intent: &MergeIntent,
    record: &Path,
    merge_landed: bool,
) -> String {
    let detail: String = match failure {
        CarryFailure::IndexHeld(text) | CarryFailure::Failed(text) => String::from(text.as_str()),
        CarryFailure::Foreign(path) | CarryFailure::Changed(path) => {
            format!(
                "{} changed after the merge captured it",
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text(path.as_slice())
            )
        }
    };
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    let capture_reference: Option<&str> = intent
        .carried
        .as_ref()
        .and_then(|capture| return capture.reference.as_deref());
    let kept: String = match capture_reference {
        Some(found_ref) => format!(
            "The edits are kept in the record {} and the capture ref {found_ref}, whose objects hold their bytes",
            record.display()
        ),
        None => format!(
            "The edits are kept in the record {}, whose objects hold their bytes",
            record.display()
        ),
    };
    return match merge_landed {
        true => format!(
            "The branch {target} holds the merge {}, and the work its paths held could not be put back into them yet: {detail}. \
             {kept}. The record was kept, and the next git command in this worktree tries again. Nothing of the person's was removed.",
            intent.new_oid
        ),
        false => format!(
            "A merge of {target} in this worktree was not applied, and the work its paths held could not be put back into them yet: \
             {detail}. {kept}. The record was kept, and the next git command in this worktree tries again. Nothing of the person's was \
             removed."
        ),
    };
}

/// The one change of a list that names this path,
/// or nothing when the list has none.
/// Why:
///   A captured path asks both the moved head's difference and the merge's own for its entry,
/// and a named function answers it without a closure that a reader has to follow across the loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theChangeOf = (changes: Change[], path: Uint8Array): Change | undefined => changes.find((change) => sameBytes(change.path, path));
/// ```
fn the_change_of<'a>(
    changes: &'a [Change],
    path: &[u8],
) -> Option<&'a Change> {
    for change in changes {
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::note_looked_at(1);
        if change.path == path {
            return Some(change);
        }
    }
    return None;
}

/// The refusal of a difference a settling could not read,
/// which is reported as a merge that may be half installed.
/// Why:
///   The bytes of the moved head decide which paths a settling writes,
/// so a read that failed cannot be told from an install that began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theChangesCouldNotBeRead = (error: string): MergeRefusal => partlyInstalled(new RecoveryError(error));
/// ```
fn the_changes_could_not_be_read(error: String) -> MergeRefusal {
    return partly_installed(RecoveryError(error));
}

/// What:
///  Take away what a record keeps and then the record,
///  keeping it and saying so when a ref could not go,
///  and refusing with what the caller knows of the install when the record itself cannot be removed.
/// Why:
///   Every caller of the cleanup needs the same three answers and the same line,
/// and a refusal that names whether the merge began is what they already report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dropTheRecordsRefsThenTheRecordOrSay({ place, root, record, intent, sideRef, began, out }): Promise<void>; // throws MergeRefusal
/// ```
pub(crate) async fn drop_the_records_refs_then_the_record_or_say<W: Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    side_ref: SideRef,
    began: bool,
    out: &mut W,
) -> Result<(), MergeRefusal> {
    let cleared: bool =
        match drop_the_records_refs_then_the_record(place, root, record, intent, side_ref).await {
            Ok(cleared) => cleared,
            Err(error) => {
                return Err(MergeRefusal {
                    error,
                    began,
                });
            }
        };
    if !cleared {
        let _noted = out.write_all(a_record_kept_until_its_refs_are_gone(record).as_bytes());
    }
    return Ok(());
}

/// What:
///  The line a command prints when a merge's record stayed because a ref it names could not be deleted.
/// Why:
///   The person learns that the merge itself is settled and that the wrapper still owes a cleanup,
/// so a name left in their repository is expected rather than mysterious,
/// and the next command's recovery is what finishes it
/// (`a cross-vendor audit of alpha.12`,
/// "Capture-ref cleanup is never retried after a transient failure").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (record) => `... the record ${record} was kept and the next git command here tries again ...`;
/// ```
pub(crate) fn a_record_kept_until_its_refs_are_gone(record: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: a merge in this worktree is settled, and a ref its record keeps could not be removed yet, so \
         the record {} was kept and the next git command here tries again; nothing of yours was removed.\n",
        record.display()
    );
}

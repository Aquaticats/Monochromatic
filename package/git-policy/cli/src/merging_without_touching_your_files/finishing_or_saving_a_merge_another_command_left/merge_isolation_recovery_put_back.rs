//! What:
//!  Putting a merge's install back when the branch write it needs is refused by a reference lock.
//! Why:
//!  The index entries and files are written before the branch moves;
//!  a lock that stands when the branch write runs leaves the branch where it was,
//!  and leaving the merge's entries in the checkout would stop every later command as partly installed.
//!  This puts the branch's own content back at every path the merge changed and restores the person's captured work,
//!  so the record stays for the next command and the command goes on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const back = await putTheInstallBack({ place, root, intent, changes, out }); // true when everything is back
//! ```

/// The raw changes of the merge and the paths they name.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
/// The person's captured work put back once the branch content is in place.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_carry::restore_the_capture_awaiting;
/// The intent record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// What recovery answers when a step refuses.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRefusal,
    partly_installed,
};
/// The judgement one worktree write stands on.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_place_judgement::JudgedFile;
/// The file form of an object and the paths the merge changes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::file_form_awaiting;
/// The batch kind of these writes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_batches::Batch;
/// Why a carry write stopped.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::{
    CarryFailure,
    failure_detail,
};
/// The two forms one step of a carry writes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_forms::{
    FileWrite,
    IndexWrite,
};
/// The step the writes are made of.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::{
    LockWait,
    Step,
    write_steps_awaiting,
};
/// The paths judged against the merge's two sides.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::{
    Judged,
    judge_changes_awaiting,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Put the branch's own content back at every path the merge changed,
///  then restore the person's captured work over it.
/// Why:
///  The install wrote the merge's entries and files before the branch write was refused;
///  nothing of the merge may stay in the checkout,
///  because a later command must read it as not begun.
///  A lock on the index leaves the putting back for the next command and answers false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function putTheInstallBack({ place, root, intent, changes, out }): Promise<boolean>;
/// ```
pub(crate) async fn put_the_install_back_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    changes: &[Change],
    out: &mut W,
) -> Result<bool, MergeRefusal> {
    let judged: Vec<Judged> = judge_changes_awaiting(place, root, changes)
        .await
        .map_err(partly_installed)?;
    let mut steps: Vec<Step> = Vec::with_capacity(changes.len());
    for (change, seen) in changes.iter().zip(judged.iter()) {
        let index: IndexWrite = if change.existed() {
            IndexWrite::Entry(change.old_mode.clone(), change.old_oid.clone())
        } else {
            IndexWrite::Remove
        };
        let worktree: FileWrite = if change.existed() {
            let bytes: Vec<u8> = file_form_awaiting(
                &place.git,
                root,
                change.path.as_slice(),
                change.old_oid.as_str(),
            )
            .await
            .map_err(|reason| {
                return partly_installed(RecoveryError(reason));
            })?;
            FileWrite::Bytes {
                bytes,
                mode: change.old_mode.clone(),
                the_persons_bits: None,
            }
        } else {
            FileWrite::Remove
        };
        let judged_file: JudgedFile = JudgedFile {
            identity: seen.identity,
            content: seen.content.clone(),
        };
        steps.push(Step {
            path: change.path.clone(),
            index,
            worktree,
            judged: judged_file,
            keep_the_planned_bytes: false,
        });
    }
    match write_steps_awaiting(
        &place.git,
        root,
        place.git_dir.as_path(),
        steps.as_slice(),
        intent.owner.transaction_id.as_str(),
        LockWait::WhileFinishing,
        Batch::Restore,
        out,
    )
    .await
    {
        Ok(_) => {}
        Err(CarryFailure::IndexHeld(_)) => return Ok(false),
        Err(other) => {
            return Err(MergeRefusal {
                error: RecoveryError(format!(
                    "the merge's install could not be put back: {}",
                    failure_detail(&other)
                )),
                began: true,
            });
        }
    }
    if intent.carried.is_some() && !restore_the_capture_awaiting(place, root, intent, out).await? {
        return Ok(false);
    }
    return Ok(true);
}

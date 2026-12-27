//! What:
//!  Putting a merge's install back when the branch write it needs is refused by a reference lock.
//! Why:
//!  The index entries and files are written before the branch moves;
//!  a lock that stands when the branch write runs leaves the branch where it was,
//!  and leaving the merge's entries in the checkout would stop every later command as partly installed.
//!  This puts back only what still holds the merge's content,
//!  each of the index and the file on its own,
//!  leaves every other path as it is and names it,
//!  then restores the person's captured work.
//!  The install marker stands before the first write and goes after the last,
//!  so a kill in the middle is known.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const back = await putTheInstallBack({ place, root, record, intent, changes, out }); // true when everything is back
//! ```

/// The raw changes of the merge and the paths they name.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::{
    Change,
    WorktreeState,
    file_identity,
    worktree_path,
};
/// The record's install marker,
/// placed before the first write and taken away after the last.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::{
    clear_install_marker,
    clear_put_back_marker,
    mark_install_started,
    mark_put_back_started,
    put_back_marker_exists,
};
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
/// The line that says a path was left as it is.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_notice::note_left_alone;
/// The judgement one worktree write stands on.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_place_judgement::JudgedFile;
/// The file form and index entry reads of a path.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::{
    file_form_awaiting,
    index_entry_awaiting,
};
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
/// The merge save helpers:
/// one side ref and the rewritten record.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_apply_save::keep_on_a_side_ref;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::replace_merge_intent;
/// Nothing waits for a lock;
/// this refuses.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// Real Git and its environment.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// `Path` is a borrowed filesystem path.
use std::path::{
    Path,
    PathBuf,
};
use std::ffi::OsString;

/// What the record and the side ref say before the first byte is put back.
pub(crate) struct SavedForPutBack {
    /// The side ref that keeps the merge commit.
    pub(crate) side_ref: String,
    /// The reference lock that refused the branch write.
    pub(crate) lock: PathBuf,
    /// The record as it now stands,
    /// with the side ref.
    pub(crate) intent: MergeIntent,
}

/// What:
///  Keep a typed merge that has no side ref on one,
///  and rewrite its record with it,
///  before the first byte of its install is put back.
/// Why:
///  A record without a side ref that is put back has nothing that keeps its merge commit,
///  so the next command would drop it and the merge would be lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saveMergeBeforePutBack({ place, root, intent }): SavedForPutBack;
/// ```
pub(crate) fn save_merge_before_put_back(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
) -> Result<SavedForPutBack, MergeRefusal> {
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    let mut saved: MergeIntent = intent.clone();
    let side_ref: String = match intent.side_ref.clone() {
        Some(found) => found,
        None => {
            let session: Session = Session {
                context: GitContext {
                    global_prefix: vec![OsString::from("-C"), root.as_os_str().to_owned()],
                    ..place.git.clone()
                },
            };
            let Some(name): Option<String> = keep_on_a_side_ref(&session, intent.new_oid.as_str())
            else {
                return Err(MergeRefusal {
                    error: RecoveryError(format!(
                        "The merge of {target} in {} could not be kept on a side ref before its install was put back, so nothing \
                         of it was put back and the record {} was kept. Check the reference locks and the repository for writing, \
                         then run any git command again.",
                        root.display(),
                        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path(place.git_dir.as_path(), intent.owner.transaction_id.as_str()).display()
                    )),
                    began: true,
                });
            };
            saved.side_ref = Some(name.clone());
            saved.saved_behind_index_lock = true;
            if let Err(error) = replace_merge_intent(place.git_dir.as_path(), &saved) {
                return Err(MergeRefusal {
                    error: RecoveryError(format!(
                        "The merge of {target} in {} was kept on {name}, but its record could not be rewritten: {error}. Nothing was \
                         put back and the record was kept.",
                        root.display()
                    )),
                    began: true,
                });
            }
            name
        }
    };
    let lock: PathBuf = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::reference_lock_that_can_refuse_write(place, target)
        .unwrap_or_else(|| {
            if target == "HEAD" {
                place.git_dir.join("HEAD.lock")
            } else {
                place.common_dir.join(format!("{target}.lock"))
            }
        });
    return Ok(SavedForPutBack {
        side_ref,
        lock,
        intent: saved,
    });
}

/// The line for a put-back that is saved and waits for a reference lock.
pub(crate) fn put_back_saved_line(
    target: &str,
    side_ref: &str,
    lock: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge for {target} waits for {lock}: nothing of it is in the checkout, the merge is saved \
         on {side_ref} and this command exits 0. The next git command in this worktree lands it once that lock is gone.\n",
        lock = lock.display()
    );
}

/// What:
///  Put back the merge's index entry and file wherever they still hold the merge's content,
///  then restore the person's captured work over them.
/// Why:
///  The install wrote the merge's entries and files before the branch write was refused;
///  a file saved in between is the person's and is left as it is and named,
///  each of the index and the file judged on its own.
///  A lock on the index leaves the putting back for the next command and answers false with the marker standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function putTheInstallBack({ place, root, record, intent, changes, out }): Promise<boolean>;
/// ```
pub(crate) enum PutBackEnding {
    /// Everything of the merge is put back and the captured work is restored.
    Done,
    /// The merge's paths are back,
    /// and restoring the captured work waits on an index lock.
    RestoreWaits,
    /// The index lock stood before the merge's paths were put back.
    PathsWait,
}

pub(crate) async fn put_the_install_back_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    changes: &[Change],
    out: &mut W,
) -> Result<PutBackEnding, MergeRefusal> {
    let resumed: bool = put_back_marker_exists(record);
    if let Err(error) = mark_install_started(record) {
        return Err(MergeRefusal {
            error: RecoveryError(format!(
                "the install marker beside {} could not be written: {error}",
                record.display()
            )),
            began: true,
        });
    }
    if let Err(error) = mark_put_back_started(record) {
        return Err(MergeRefusal {
            error: RecoveryError(format!(
                "the putting-back marker beside {} could not be written: {error}",
                record.display()
            )),
            began: true,
        });
    }
    if resumed
        && intent.carried.is_some()
        && !restore_the_capture_awaiting(place, root, intent, out).await?
    {
        return Ok(PutBackEnding::RestoreWaits);
    }
    let mut steps: Vec<Step> = Vec::with_capacity(changes.len());
    let mut left_paths: Vec<Vec<u8>> = Vec::new();
    for change in changes {
        let location: std::path::PathBuf = worktree_path(root, change.path.as_slice());
        let identity = file_identity(location.as_path());
        let state: WorktreeState = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::state_of_file_awaiting(
            &place.git,
            root,
            change.path.as_slice(),
            location.as_path(),
        )
        .await
        .map_err(|reason| {
            return partly_installed(RecoveryError(reason));
        })?;
        let current = index_entry_awaiting(&place.git, root, change.path.as_slice())
            .await
            .map_err(|reason| {
                return partly_installed(RecoveryError(reason));
            })?;
        let index_is_the_merges: bool = if change.exists_after() {
            current.as_ref().is_some_and(|(mode, oid)| {
                return mode == &change.new_mode && oid == &change.new_oid;
            })
        } else {
            current.is_none()
        };
        let worktree_is_the_merges: bool = match &state {
            WorktreeState::Content {
                object,
                mode,
            } => change.exists_after() && object == &change.new_oid && mode == &change.new_mode,
            WorktreeState::Missing => !change.exists_after(),
            WorktreeState::Other => false,
        };
        let mut path_left: bool = false;
        let expected_index = if index_is_the_merges {
            if change.exists_after() {
                crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::IndexExpectation::Entry(
                    change.new_mode.clone(),
                    change.new_oid.clone(),
                )
            } else {
                crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::IndexExpectation::Absent
            }
        } else {
            crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::IndexExpectation::Any
        };
        let index: IndexWrite = if index_is_the_merges {
            if change.existed() {
                IndexWrite::Entry(change.old_mode.clone(), change.old_oid.clone())
            } else {
                IndexWrite::Remove
            }
        } else {
            path_left = true;
            IndexWrite::Leave
        };
        let worktree: FileWrite = if worktree_is_the_merges {
            if change.existed() {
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
            }
        } else {
            path_left = true;
            FileWrite::Leave
        };
        if path_left {
            left_paths.push(change.path.clone());
        }
        if matches!(index, IndexWrite::Leave) && matches!(worktree, FileWrite::Leave) {
            continue;
        }
        let judged_file: JudgedFile = JudgedFile {
            identity,
            content: match &state {
                WorktreeState::Content {
                    object,
                    ..
                } => Some(object.clone()),
                WorktreeState::Missing | WorktreeState::Other => None,
            },
        };
        steps.push(Step {
            path: change.path.clone(),
            index,
            worktree,
            judged: judged_file,
            keep_the_planned_bytes: false,
            expected_index,
        });
    }
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("put-back-before-index-write");
    if !steps.is_empty() {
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
            Ok(result) => {
                for path in result.changed {
                    left_paths.push(path);
                }
            }
            Err(CarryFailure::IndexHeld(_)) => return Ok(PutBackEnding::PathsWait),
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
    }
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("merge-put-back-before-restore");
    if !resumed
        && intent.carried.is_some()
        && !restore_the_capture_awaiting(place, root, intent, out).await?
    {
        return Ok(PutBackEnding::RestoreWaits);
    }
    for path in &left_paths {
        note_left_alone(out, path.as_slice());
    }
    clear_install_marker(record);
    clear_put_back_marker(record);
    return Ok(PutBackEnding::Done);
}

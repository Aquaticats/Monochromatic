//! What:
//!  The hand-over of one worktree removal to the commit service:
//!  the record it writes,
//!  the queue it enters,
//!  and the wake of the service that reads that queue.
//! Why:
//!  A removal whose fast path cannot take the whole worktree records the work
//!  and wakes the service of the repository that found it landed.
//!  A wake that cannot be made is never the removal's failure,
//!  because the record is already durable and the next `git commit` of the repository wakes the same service.
//!  The record names the worktree by its path and by the identity of the registration beside it,
//!  so a later service can tell the worktree the proof was made for from another one added at the same path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await handOverWorktreeRemoval({ context, gitDir, target, registration, comparedWith, told }); // record, then wake; a wake that fails leaves the record
//! ```

/// Import the record's path and item builder,
/// which this module writes and queues.
use super::worktree_remove_hand_over_queue_and_wake::{
    WORKTREE_REMOVAL_REFERENCE,
    pending_record_path,
    worktree_removal_item,
};
/// Import the warning a removal prints when the service that reads its record was not told.
use super::worktree_remove_hand_over_queue_and_wake_warning::not_woken_warning;
/// Import the diagnostic lines this crate's hand-over leaves.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
/// Import the one queue write that adds one work item to a directory,
/// and the one a worktree removal asks again after a refusal.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
    enqueue_worktree_removal_again,
};
/// Import the length at which an object name is a clone binding digest.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA256_HEX_LENGTH;
/// Import the clone digest of a managed clone's binding.
#[cfg(target_os = "linux")]
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_creation_proof::clone_digest;
/// Import the recorded deletion fingerprint writers and forgetter.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions_for_service_work::{
    forget_recorded_deletions_for_work_item,
    remember_recorded_deletions_for_a_new_work_item,
};
/// Import the search for a claim and the work item its queue stands in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the names of the queue states and their directories.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    PENDING,
    RECOVERING,
    entries_oldest_first,
    state_directory,
};
/// Import the kind and record-name reader of a removal record.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::names_a_subvolume_delete;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the plain-file reader that refuses a named pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the subvolume removal's own item builder and the name a left subvolume takes.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::{
    deleting_name,
    removal_item,
};
/// Import the record a hand-over writes beside the registration for its service.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::record_what_the_service_compares;
/// Import how a worktree was created,
/// which a clone's record carries as its proof.
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::Creation;
/// Import the Git context whose session service is woken.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the tag every log line of this subject carries.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::TAG;

/// What:
///  How a handed-over removal tells the service that a record waits.
/// Why:
///   A teller with state carries it in a named type rather than a closure this crate cannot keep,
///  and a plain closure still implements this trait when it carries nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheServiceTold { tell(context: GitContext, gitDir: string): string | undefined }
/// ```
pub(crate) trait TheServiceTold {
    /// Tell the service of `context` about the record of `git_dir`.
    fn tell(
        &self,
        context: &GitContext,
        git_dir: &Path,
    ) -> Result<(), String>;
}

impl<Tell> TheServiceTold for Tell
where
    Tell: Fn(&GitContext, &Path) -> Result<(), String>,
{
    fn tell(
        &self,
        context: &GitContext,
        git_dir: &Path,
    ) -> Result<(), String> {
        return self(context, git_dir);
    }
}

/// What:
///  The item that will delete the renamed subvolume,
///  built and refused before anything of the removal moves,
///  and the queueing of it that a later round reads.
/// Why:
///   The record is written before the rename,
/// so the two orders a kill can leave are both safe:
/// a record whose path does not exist deletes nothing,
/// and a rename whose record is missing is named by the leaving record written beside it
///  (`worktree_removal_leaving_that_outlives_its_record.rs`).
/// Writing it twice is one record:
/// the queue's id is the subvolume's and the directory that holds it,
/// so a second write finds the first.
/// A directory whose path is not valid UTF-8 is refused here,
/// because a work item names its paths in text:
///  a record of the replacement character names another directory,
/// which no delete could ever find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = theRemovalOf(commonDir, parentPath, id); // throws when the parent path is not text
/// await queueTheRemoval(commonDir, item);
/// ```
pub(crate) fn the_removal_of(
    common_dir: &Path,
    parent_path: &Path,
    id: u64,
) -> Result<WorkItem, String> {
    if parent_path.to_str().is_none() {
        return Err(format!(
            "the directory that holds {} is not named by text, so no work record can name the directory the removal would rename it to ({} is not valid UTF-8)",
            parent_path.join(deleting_name(id)).display(),
            parent_path.display()
        ));
    }
    return Ok(removal_item(common_dir, parent_path, id));
}

/// What:
///  Put one removal's delete in the queue a round of the commit service reads.
/// Why:
///   A record whose id the queue already holds is the same work and is left as it stands,
/// so a hand-over that ran twice writes one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enqueue(join(workDir(commonDir), 'pending'), item)
/// ```
pub(crate) fn queue_the_removal(
    common_dir: &Path,
    item: &WorkItem,
) -> Result<(), String> {
    return match enqueue(work_directory(common_dir).as_path(), item) {
        Ok(_added) => Ok(()),
        Err(reason) => Err(reason),
    };
}

/// What:
///  Whether a record for `item` is still queued for a consumer to run.
/// Why:
///   A record a service already settled names no directory,
/// and neither does a claimed one:
/// the claim is taken before the consumer looks,
/// so a consumer that looked while the directory still stood at its old name found nothing to delete
/// and settles the record without a delete.
/// A record still queued is work a consumer has yet to begin,
/// so only that one leaves the directory to the service.
/// A queued record is asked for rather than listed,
///  which costs one lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// exists(pending/<id>)
/// ```
pub(crate) fn a_record_is_queued(
    common_dir: &Path,
    item: &WorkItem,
) -> bool {
    return pending_record_path(common_dir, item).is_file();
}

/// What:
///  The record one removal at `path` holds when it decodes as a work item,
///  or nothing.
/// Why:
///  A queue entry of another shape is no record this lookup may answer with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removalRecordAt(path) { try { return WorkItem.decode(readPlainText(path)); } catch { return undefined; } }
/// ```
#[cfg(test)]
thread_local! {
    /// How many removal records this thread read in the hand-over's lookup.
    static REMOVAL_RECORDS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
///  The count of removal records this thread has read since the last reading.
/// Why:
///  A control proves that a lookup compares the names in the queue before reading any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeRemovalRecordReads() // clears and returns the counter
/// ```
#[cfg(test)]
pub(crate) fn take_removal_record_reads() -> usize {
    return REMOVAL_RECORDS_READ.with(std::cell::Cell::take);
}

fn removal_record_at(path: &Path) -> Option<WorkItem> {
    let text: String = read_plain_text(path).ok()?;
    #[cfg(test)]
    REMOVAL_RECORDS_READ.with(|reads| return reads.set(reads.get() + 1));
    return WorkItem::decode(text.as_str()).ok();
}

/// What:
///  Whether two worktree removal records name the same worktree.
/// Why:
///  The object name is the worktree's own identity:
///  the path and directory identity for an ordinary worktree,
///  and the clone binding digest for a managed clone,
///  while the parent names the path they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameWorktree = (a, b) => a.kind === 'subvolume-delete' && a.ref === WORKTREE_REMOVAL_REFERENCE && b.ref === WORKTREE_REMOVAL_REFERENCE && a.parent === b.parent && a.oid === b.oid;
/// ```
fn same_worktree_removal(
    found: &WorkItem,
    wanted: &WorkItem,
) -> bool {
    return found.kind == WorkKind::SubvolumeDelete
        && found.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && wanted.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && found.parent == wanted.parent
        && found.oid == wanted.oid;
}

/// What:
///  The record of this very worktree's removal the queue already holds while it waits,
///  is being done or is done,
///  or nothing.
/// Why:
///  A second sweep of one worktree must not record the same removal again,
///  while a new worktree made at the same path has another identity and gets its own record.
///  An older managed clone record carries its hand-over time in its name,
///  so the waiting and claimed states are also matched by the worktree's own object name and parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function existingRemovalOf(workDir, item) { /* pending, done, claim, then older names by identity */ }
/// ```
pub(crate) fn existing_removal_of_this_worktree(
    work_dir: &Path,
    item: &WorkItem,
) -> Option<WorkItem> {
    let folder_stands: bool = Path::new(item.parent.as_str()).exists();
    // A finished record counts only when the folder it names is gone; waiting and claimed ones always count.
    let mut states_to_check: Vec<&str> = vec![PENDING];
    if !folder_stands {
        states_to_check.push(DONE);
    }
    for state in states_to_check {
        let path: PathBuf = state_directory(work_dir, state).join(item.id());
        if path.is_file()
            && let Some(found) = removal_record_at(path.as_path())
        {
            return Some(found);
        }
    }
    if let Some(claim) = find_claim(work_dir, item.id().as_str())
        && let Some(found) = removal_record_at(claim.as_path())
    {
        return Some(found);
    }
    // The object name stands in every record's file name, so only matching names are opened.
    let prefix: String = format!("{}-{}-", WorkKind::SubvolumeDelete.name(), item.oid);
    for state in [PENDING, CLAIMED, RECOVERING] {
        for (name, _written) in entries_oldest_first(work_dir, state) {
            if !names_a_subvolume_delete(name.as_str()) || !name.starts_with(prefix.as_str()) {
                continue;
            }
            let path: PathBuf = state_directory(work_dir, state).join(name.as_str());
            let Some(found) = removal_record_at(path.as_path()) else {
                continue;
            };
            if same_worktree_removal(&found, item) {
                return Some(found);
            }
        }
    }
    // Older clone records put the hand-over time in their suffix, so only their object name finds them.
    if !folder_stands
        && item.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && item.oid.len() == SHA256_HEX_LENGTH
    {
        if let Ok(listing) = std::fs::read_dir(state_directory(work_dir, DONE)) {
            for entry in listing.flatten() {
                let name = entry.file_name();
                let Some(text) = name.to_str() else {
                    continue;
                };
                if !text.starts_with(prefix.as_str()) {
                    continue;
                }
                if let Some(found) = removal_record_at(entry.path().as_path())
                    && same_worktree_removal(&found, item)
                {
                    return Some(found);
                }
            }
        }
    }
    return None;
}

/// What:
///  Hand one landed worktree whose removal the fast path could not take to the commit service:
///  record it,
///  and wake the service of the worktree whose command found it landed.
/// Why:
///   The removal runs real `git worktree remove`,
///  which reads every tracked file of the worktree and can take minutes on a large tree,
///  and it is a step that may not be run twice:
///  a merge that waited for it kept the person's command open for as long as the deletion took
///  (the coordinator's integration passes of 2026-11-11 waited more than twenty seconds on one).
///  Nothing here touches the worktree:
///  Git's own judgment of what it would keep is the removal's whole proof,
///  so a path renamed or emptied here would take away what it judges.
///  What became of it is the record's state,
///  which the service settles into `done` or `failed` with Git's own words.
///
///  The record names the worktree by its path and by the identity of the registration that stands beside it,
///  so the service can tell the worktree the proof was made for from one a person added at the same path meanwhile.
///  The comparison the sweep made of the worktree's ignored files is not repeated at the service by itself:
///  no command of the merge is there any more,
///  so the worktree those files were compared with is written beside the registration before the record is queued,
///  and the service reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await handOverWorktreeRemoval({ context, gitDir, target, registration, comparedWith, told }); // record, then wake; a wake that fails leaves the record
/// ```
/// # Errors
///
/// The words for a record that cannot be written,
/// and for a worktree whose path is not absolute or not nameable in text.
#[cfg(test)]
pub(crate) fn hand_over_worktree_removal(
    context: &GitContext,
    git_dir: &Path,
    target: &Path,
    registration: &Path,
    compared_with: Option<&Path>,
    told: &dyn TheServiceTold,
) -> Result<WorkItem, String> {
    return hand_over_created_worktree(
        context,
        git_dir,
        target,
        registration,
        compared_with,
        told,
        &Creation::Ordinary,
    );
}

/// What:
///  Hand one landed worktree whose removal recorded its entries to the service,
///  publishing that recorded fingerprint for the service work item before the record can be seen.
/// Why:
///  The fast removal wrote the lines before its destroy failed,
///  and only a retry of this service item may skip those same unchanged lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await handOverWorktreeRemovalRecording({ ...fields, recordedDeletions });
/// ```
pub(crate) fn hand_over_worktree_removal_recording(
    context: &GitContext,
    git_dir: &Path,
    target: &Path,
    registration: &Path,
    compared_with: Option<&Path>,
    told: &dyn TheServiceTold,
    recorded_deletions: Option<&str>,
) -> Result<WorkItem, String> {
    return hand_over_created_worktree_recording(
        context,
        git_dir,
        target,
        registration,
        compared_with,
        told,
        &Creation::Ordinary,
        recorded_deletions,
    );
}

/// What:
///  Put the merge's own creation evidence into the request before waking the service.
/// Why:
///  A clone's registration might disappear and a replacement may have its own valid removal identity.
///  Reading its marker again to make the request would let the replacement answer for the earlier add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (creation.kind === 'clone') item.oid = cloneDigest(creation.binding)
/// ```
pub(crate) fn hand_over_created_worktree(
    context: &GitContext,
    git_dir: &Path,
    target: &Path,
    registration: &Path,
    compared_with: Option<&Path>,
    told: &dyn TheServiceTold,
    creation: &Creation,
) -> Result<WorkItem, String> {
    return hand_over_created_worktree_recording(
        context,
        git_dir,
        target,
        registration,
        compared_with,
        told,
        creation,
        None,
    );
}

/// What:
///  Write the hand-over record,
///  publish deletion evidence for its work item,
///  queue the item and wake the service.
/// Why:
///  The evidence is in place before the pending record can be read,
///  and an enqueue that fails removes what this call published so no stale file stands for a new item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverCreatedWorktreeRecording(context, gitDir, target, registration, comparedWith, told, creation, recordedDeletions)
/// ```
fn hand_over_created_worktree_recording(
    context: &GitContext,
    git_dir: &Path,
    target: &Path,
    registration: &Path,
    compared_with: Option<&Path>,
    told: &dyn TheServiceTold,
    creation: &Creation,
    recorded_deletions: Option<&str>,
) -> Result<WorkItem, String> {
    if !target.is_absolute() {
        return Err(format!(
            "the removal of {} names no absolute path",
            target.display()
        ));
    }
    // A work item names its paths in text, so a path that is not text would be a record naming another directory.
    if target.to_str().is_none() {
        return Err(format!(
            "the path of {} is not valid UTF-8, so no work record can name the worktree to remove",
            target.display()
        ));
    }
    record_what_the_service_compares(registration, target, compared_with)?;
    let mut item: WorkItem = worktree_removal_item(git_dir, target, registration);
    match creation {
        Creation::Ordinary => {}
        #[cfg(target_os = "linux")]
        Creation::Clone(binding) => {
            item.oid = clone_digest(binding);
        }
    }
    let work: PathBuf = work_directory(git_dir);
    if let Some(existing) = existing_removal_of_this_worktree(work.as_path(), &item) {
        debug(
            TAG,
            format!(
                "the removal of {} already has the record {}",
                target.display(),
                existing.id()
            )
            .as_str(),
        );
        if let Err(why) = told.tell(context, git_dir) {
            warn(TAG, not_woken_warning(target, why.as_str()).as_str());
        }
        return Ok(existing);
    }
    let folder_exists: bool = target.exists();
    let published: bool = match recorded_deletions {
        Some(fingerprint) => {
            remember_recorded_deletions_for_a_new_work_item(git_dir, &item, fingerprint)
        }
        None => false,
    };
    let added: Enqueued = match enqueue_worktree_removal_again(work.as_path(), &item, folder_exists)
    {
        Ok(answer) => answer,
        Err(reason) => {
            if published {
                forget_recorded_deletions_for_work_item(git_dir, item.id().as_str());
            }
            return Err(reason);
        }
    };
    if added == Enqueued::Known
        && let Some(existing) = existing_removal_of_this_worktree(work.as_path(), &item)
    {
        return Ok(existing);
    }
    debug(
        TAG,
        format!(
            "the removal of {} waits for the commit service's own Git at {}",
            target.display(),
            pending_record_path(git_dir, &item).display()
        )
        .as_str(),
    );
    if let Err(why) = told.tell(context, git_dir) {
        warn(TAG, not_woken_warning(target, why.as_str()).as_str());
    }
    return Ok(item);
}

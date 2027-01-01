//! What:
//!  The hand-over of a clean ordinary worktree's folder to the commit service:
//!  the name it takes while it waits,
//!  the durable records that name it,
//!  and the one rename that takes it out of the person's way.
//! Why:
//!  An ordinary worktree is deleted one entry at a time,
//!  and that deletion is the bulk of the person's wait
//!  (`doc/planning/where-the-seconds-of-an-ordinary-worktree-removal-go-2026-12-29.md`).
//!  The subvolume route already answers after one rename and lets the commit service delete the folder later
//!  (`worktree_remove_hand_over.rs`).
//!  This route gives the ordinary worktree the same answer with the parts that already exist:
//!  the leaving record,
//!  the queue record,
//!  the wake,
//!  the held-parent walk of the service,
//!  and the interrupted-destroy record that finishes the registration.

// What:     `GitContext` carries the Git setup and session service route a hand-over wakes.
// Why:      The hand-over wakes the commit service of the repository that the removal runs in.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext } from '../transaction_git_request_and_reply_types';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `debug` and `warn` write the hand-over's diagnostic lines to standard error.
// Why:      A wake that fails warns, and a hand-over that stands says so in the journal.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; the package's own logger, called by tag
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
// What:     `ObjectId` is the device, inode and birth time of the worktree root an open descriptor proved.
// Why:      The record names that identity so the service deletes only the folder the removal proved.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ObjectId } from '../fs_beneath_identity';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
// What:     `rename_at` renames one plain name below a held directory descriptor.
// Why:      The rename happens inside the parent the removal already holds, never by a path resolved again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { renameAt } from '../fs_beneath_entries';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at;
// What:     `WorkItem` is one queued job; `WorkKind` names the queue family.
// Why:      The plain folder's delete travels in the same queue as the subvolume delete.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WorkKind, type WorkItem } from '../work_item_record';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
// What:     `sha1` hashes bytes into twenty bytes; `hexadecimal_of_bytes` spells them as forty lowercase digits.
// Why:      The record's identity digest and the hidden name are both built from them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
// What:     `now_iso` is the enqueue time text every work item carries.
// Why:      The work item record requires one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: new Date().toISOString()
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
// What:     `deleting_name` builds the hidden sibling name from a 64-bit id.
// Why:      The wrapper's scans already recognize that shape as this program's own (`is_a_leaving_name`).
//
// In TS you'd write (pseudocode):
// ```ts
// import { deletingName } from './worktree_removal_leaves_a_subvolume_for_the_service';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::deleting_name;
// What:     `ToldOfHandOver` and `ThroughTheService` are the wake seam the subvolume hand-over already uses.
// Why:      A control can hold the wake away without starting a service.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThroughTheService, type ToldOfHandOver } from './worktree_remove_hand_over_queue_and_wake';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::{
    ThroughTheService,
    ToldOfHandOver,
};
// What:     `record_a_leaving` and `forget_the_leaving` maintain the durable leaving record.
// Why:      A command killed after the rename still leaves a record the next command queues from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { recordALeaving, forgetTheLeaving } from './worktree_removal_leaving_that_outlives_its_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::{
    forget_the_leaving,
    record_a_leaving,
};
// What:     `queue_the_removal` writes the work item into the queue; `pending_record_path` names that pending record.
// Why:      The wake-failure fallback takes the record back only while it is still pending.
//
// In TS you'd write (pseudocode):
// ```ts
// import { queueTheRemoval } from './worktree_remove_hand_over_queue_and_wake_hand_over';
// import { pendingRecordPath } from './worktree_remove_hand_over_queue_and_wake';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::pending_record_path;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::queue_the_removal;
// What:     the interrupted-destroy record functions keep the registration finishable after a kill.
// Why:      A kill after the rename leaves the registration standing for the next command to remove.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetDestroy, recordDestroy, recordDestroyed, recordLeaving } from './worktree_removal_interrupted_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    forget_destroy,
    record_destroy,
    record_destroyed,
    record_leaving,
};
// What:     the phase-marker reader is the test-only event pause and kill seam.
// Why:      A control holds or kills the command at the two windows around the rename.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Phase, reachTransactionPhase } from '../phase_markers_for_crash_tests';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};

/// The tag every diagnostic line of this subject carries.
const TAG: &str = "worktreeRemovalPlainFolderHandOver";

/// What:
///     The reference a plain-folder delete record carries.
/// Why:
///     One queue kind already carries several removal jobs,
///     so the reference says which handler deletes this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_WORKTREE_DELETE_REFERENCE = 'refs/worktree/cli-git-service/plain-worktree-delete';
/// ```
pub(crate) const PLAIN_WORKTREE_DELETE_REFERENCE: &str =
    "refs/worktree/cli-git-service/plain-worktree-delete";

/// What:
///  The forty-digit digest of a folder's inode and birth time.
/// Why:
///   The service looks the folder up by its exact name below the parent it was renamed from,
///  so the only question is whether the same object stands there.
///   A device number can move when the file system is mounted again and still names the same folder,
///  while another folder there has another inode or birth time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainFolderIdentityDigest = (identity) => sha1(Buffer.from('plain-worktree-removal\0' + inodeAndBirth(identity))).toString('hex');
/// ```
pub(crate) fn plain_folder_identity_digest(identity: &ObjectId) -> String {
    // What: the folder's inode and birth time without its device number.
    // Why:  the device can change at a remount,
    //       and the exact parent name asks only which object stands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = identity.birth ? `${identity.inode}:${birth.seconds}:${birth.nanos}` : `${identity.inode}:-:-`;
    // ```
    let text: String = match identity.birth {
        Some((seconds, nanos)) => format!("{}:{seconds}:{nanos}", identity.inode),
        None => format!("{}:-:-", identity.inode),
    };
    // What: the domain word and the identity's encoding as bytes.
    // Why:  the domain separates this digest from every other sha1 in the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = `plain-worktree-removal\0${text}`;
    // ```
    let named: String = format!("plain-worktree-removal\0{text}");
    // What: the sha1 bytes spelled as hexadecimal.
    // Why:  work item object names hold text only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(sha1(Buffer.from(named))).toString('hex');
    // ```
    return hexadecimal_of_bytes(sha1(named.as_bytes()).as_slice());
}

/// What:
///  The sixteen-digit name id a folder's identity gives its hidden name.
/// Why:
///   The hidden name keeps the old `cli-git-deleting-` shape every scan already recognizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainFolderId = (identity) => Number.parseInt(plainFolderIdentityDigest(identity).slice(0, 16), 16);
/// ```
pub(crate) fn plain_folder_id(identity: &ObjectId) -> u64 {
    let digest: String = plain_folder_identity_digest(identity);
    // What: the first sixteen hexadecimal digits parsed as a 64-bit number.
    // Why:  `deleting_name` formats exactly sixteen digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseInt(digest.slice(0, 16), 16);
    // ```
    return u64::from_str_radix(&digest[..16], 16).unwrap_or(0);
}

/// What:
///  The work item that names one renamed plain folder and the identity it holds.
/// Why:
///   The item's `parent` is the exact hidden path and its `oid` is the digest the service proves before deleting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainFolderItem(commonDir, parentPath, identity): WorkItem {
///   const deleting = join(parentPath, deletingName(plainFolderId(identity)));
///   return { kind: 'subvolume-delete', repository: parentPath, gitDir: commonDir, ref: PLAIN_WORKTREE_DELETE_REFERENCE, oid: plainFolderIdentityDigest(identity), parent: deleting, created: nowIso(), tries: 0, transport: false };
/// }
/// ```
pub(crate) fn plain_folder_item(
    common_dir: &Path,
    parent_path: &Path,
    identity: &ObjectId,
) -> Result<WorkItem, String> {
    if parent_path.to_str().is_none() {
        return Err(format!(
            "the directory that holds {} is not named by text, so no work record can name the directory the removal would rename it to",
            parent_path.display()
        ));
    }
    let deleting: OsString = deleting_name(plain_folder_id(identity));
    return Ok(WorkItem {
        kind: WorkKind::SubvolumeDelete,
        repository: parent_path.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(PLAIN_WORKTREE_DELETE_REFERENCE),
        oid: plain_folder_identity_digest(identity),
        parent: parent_path.join(deleting).display().to_string(),
        created: now_iso(),
        tries: 0,
        transport: false,
    });
}

/// What:
///  Put the renamed folder back where the person's command found it.
/// Why:
///   Both a failed enqueue and a wake that failed leave the folder where it was before the hand-over,
///   so today's removal runs over the same path unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renamedBack = renameAt(parent, deleting, parent, name);
/// ```
fn rename_back(
    parent: &File,
    deleting: &OsStr,
    name: &OsStr,
) -> Result<(), String> {
    return rename_at(parent, deleting, parent, name, false).map_err(rename_back_refusal);
}

/// What:
///  Word the error a failed rename back returned.
/// Why:
///  A named function takes the error where an ordinary function call does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renameBackRefusal = (error) => `the folder cannot be renamed back (${error})`;
/// ```
fn rename_back_refusal(error: std::io::Error) -> String {
    return format!("the folder cannot be renamed back ({error})");
}

/// What:
///  Hand one proven ordinary worktree's folder to the service,
///  with the wake given.
/// Why:
///   Every step before the one rename leaves the folder in place if it fails;
///  a kill after the records leaves either the whole worktree or a record the next command finishes;
///  and a wake that cannot be made renames the folder back so the old removal runs unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverPlainRemovalWith({ commonDir, parent, parentPath, name, identity, adminIdentity, target, registration, told });
/// ```
pub(crate) fn hand_over_plain_removal_with(
    common_dir: &Path,
    parent: &File,
    parent_path: &Path,
    name: &OsStr,
    identity: &ObjectId,
    admin_identity: Option<&ObjectId>,
    target: &Path,
    registration: &OsStr,
    told: &dyn ToldOfHandOver,
) -> Result<(), String> {
    let item: WorkItem = plain_folder_item(common_dir, parent_path, identity)?;
    if let Err(reason) = record_a_leaving(common_dir, &item) {
        return Err(format!(
            "the delete of {} cannot be recorded: {reason}",
            target.display()
        ));
    }
    let deleting: OsString = deleting_name(plain_folder_id(identity));
    let hidden_path: PathBuf = parent_path.join(deleting.as_os_str());
    if let Some(admin_identity) = admin_identity {
        if let Err(reason) = record_destroy(common_dir, registration, admin_identity, target) {
            warn(
                TAG,
                format!(
                    "the destroy of {} is not recorded, so a command that dies before its registration is removed leaves it to `git worktree prune`: {reason}",
                    target.display()
                )
                .as_str(),
            );
        }
        record_leaving(common_dir, registration, hidden_path.as_path());
    }
    if let Err(error) = reach_transaction_phase(Phase::PlainRemovalRecorded, None) {
        warn(
            TAG,
            format!(
                "the phase marker before the plain rename of {} failed ({error})",
                target.display()
            )
            .as_str(),
        );
    }
    if let Err(error) = rename_at(parent, name, parent, deleting.as_os_str(), false) {
        forget_the_leaving(common_dir, item.id().as_str());
        if admin_identity.is_some() {
            forget_destroy(common_dir, registration);
        }
        return Err(format!(
            "the folder of {} cannot be renamed out of the way ({error})",
            target.display()
        ));
    }
    if let Err(error) = reach_transaction_phase(Phase::PlainRemovalRenamed, None) {
        warn(
            TAG,
            format!(
                "the phase marker after the plain rename of {} failed ({error})",
                target.display()
            )
            .as_str(),
        );
    }
    if let Err(reason) = queue_the_removal(common_dir, &item) {
        if rename_back(parent, deleting.as_os_str(), name).is_ok() {
            forget_the_leaving(common_dir, item.id().as_str());
            if admin_identity.is_some() {
                forget_destroy(common_dir, registration);
            }
            return Err(format!(
                "the delete of {} cannot be recorded: {reason}",
                target.display()
            ));
        }
        warn(
            TAG,
            format!(
                "the delete of {} cannot be recorded ({reason}) and its folder cannot be renamed back, so the leaving record names it for the next command",
                target.display()
            )
            .as_str(),
        );
        if admin_identity.is_some() {
            record_destroyed(common_dir, registration);
        }
        return Ok(());
    }
    if let Err(why) = told.told(common_dir) {
        let pending: PathBuf = pending_record_path(common_dir, &item);
        let taken_back: bool = match std::fs::remove_file(pending.as_path()) {
            Ok(()) => true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => {
                warn(
                    TAG,
                    format!(
                        "the pending record of {} cannot be taken back ({error}); it stays for the service",
                        target.display()
                    )
                    .as_str(),
                );
                false
            }
        };
        if taken_back {
            if rename_back(parent, deleting.as_os_str(), name).is_ok() {
                forget_the_leaving(common_dir, item.id().as_str());
                if admin_identity.is_some() {
                    forget_destroy(common_dir, registration);
                }
                return Err(format!(
                    "the delete of {} is recorded and not woken ({why})",
                    target.display()
                ));
            }
            warn(
                TAG,
                format!(
                    "the folder of {} cannot be renamed back after the failed wake ({why}), so it stays hidden and its delete is queued again",
                    target.display()
                )
                .as_str(),
            );
            if let Err(reason) = queue_the_removal(common_dir, &item) {
                warn(
                    TAG,
                    format!(
                        "the delete of {} cannot be queued again ({reason}); the leaving record still names it",
                        target.display()
                    )
                    .as_str(),
                );
            }
        }
        warn(
            TAG,
            format!(
                "the delete of {} is recorded and not woken ({why})",
                target.display()
            )
            .as_str(),
        );
    }
    if admin_identity.is_some() {
        record_destroyed(common_dir, registration);
    }
    debug(
        TAG,
        format!(
            "the folder of {} waits for the service's delete at {}",
            target.display(),
            hidden_path.display()
        )
        .as_str(),
    );
    return Ok(());
}

/// What:
///  `hand_over_plain_removal_with` waking the service the command's context names.
/// Why:
///   The production removal has a Git context and wakes the session's service through the same route the subvolume hand-over uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverPlainRemoval(context, commonDir, parent, parentPath, name, identity, adminIdentity, target, registration);
/// ```
pub(crate) fn hand_over_plain_removal(
    context: &GitContext,
    common_dir: &Path,
    parent: &File,
    parent_path: &Path,
    name: &OsStr,
    identity: &ObjectId,
    admin_identity: &ObjectId,
    target: &Path,
    registration: &OsStr,
) -> Result<(), String> {
    return hand_over_plain_removal_with(
        common_dir,
        parent,
        parent_path,
        name,
        identity,
        Some(admin_identity),
        target,
        registration,
        &ThroughTheService {
            context,
        },
    );
}

/// What:
///  A target path's hidden sibling path under its parent.
/// Why:
///  A control reads where the rename put the files without recomputing the identity digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hiddenPathOf = (parentPath, identity) => join(parentPath, deletingName(plainFolderId(identity)));
/// ```
#[cfg(test)]
pub(crate) fn hidden_path_of(
    parent_path: &Path,
    identity: &ObjectId,
) -> PathBuf {
    return parent_path.join(deleting_name(plain_folder_id(identity)));
}

/// Controls of the plain folder hand-over stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_plain_folder_hand_over_tests.rs"]
mod tests;

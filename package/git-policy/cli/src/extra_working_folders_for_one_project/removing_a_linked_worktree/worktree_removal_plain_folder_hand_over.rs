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
// What:     `ObjectId` is the device, inode and birth time of the worktree root an open descriptor proved.
// Why:      The record names that identity so the service deletes only the folder the removal proved.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ObjectId } from '../fs_beneath_identity';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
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
// What:     `record_a_leaving` writes the durable leaving record before a rename.
// Why:      A command killed after the rename still leaves a record the next command queues from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { recordALeaving } from './worktree_removal_leaving_that_outlives_its_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::record_a_leaving;
// What:     `printable` nothing; the imports below are the write, rename and record primitives this file uses.
// Why:      They keep the hand-over's order explicit.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; each import names one primitive
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};

/// Import the reading of a folder's identity and the error type this file never constructs directly.
/// What:
///     `File` is an owned open directory descriptor and `Path`/`PathBuf` are borrowed/owned paths.
/// Why:
///     The rename is made through the held parent descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { File } from 'node:fs';
/// ```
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
///  The forty-digit digest of a folder's device,
///  inode and birth time.
/// Why:
///   The service compares this digest on the folder it opens with the one the record carries,
///  so a replacement at the hidden name is left alone and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainFolderIdentityDigest = (identity) => sha1(Buffer.from('plain-worktree-removal\0' + identity.encode())).toString('hex');
/// ```
pub(crate) fn plain_folder_identity_digest(identity: &ObjectId) -> String {
    // What: the domain word and the identity's encoding as bytes.
    // Why:  the domain separates this digest from every other sha1 in the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(`plain-worktree-removal\0${identity.encode()}`);
    // ```
    let named: String = format!("plain-worktree-removal\0{}", identity.encode());
    // What: the sha1 bytes spelled as hexadecimal.
    // Why:  work item object names hold text only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(sha1(bytes)).toString('hex');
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
///  Hand one proven ordinary worktree's folder to the service,
///  with the wake given.
/// Why:
///   This is the stub the controls of this change run red against before the rename and records are wired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverPlainRemoval({ commonDir, parent, parentPath, name, identity, target, registration, told });
/// ```
pub(crate) fn hand_over_plain_removal_with(
    _common_dir: &Path,
    _parent: &File,
    _parent_path: &Path,
    _name: &OsStr,
    _identity: &ObjectId,
    _target: &Path,
    _registration: &OsStr,
    _told: &dyn ToldOfHandOver,
) -> Result<(), String> {
    let _item: WorkItem = plain_folder_item(_common_dir, _parent_path, _identity)?;
    return Err(String::from("the plain folder hand-over is not wired yet"));
}

/// What:
///  `hand_over_plain_removal_with` waking the service the command's context names.
/// Why:
///   The production removal has a Git context and wakes the session's service through the same route the subvolume hand-over uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverPlainRemoval(context, commonDir, parent, parentPath, name, identity, target, registration);
/// ```
pub(crate) fn hand_over_plain_removal(
    context: &GitContext,
    common_dir: &Path,
    parent: &File,
    parent_path: &Path,
    name: &OsStr,
    identity: &ObjectId,
    target: &Path,
    registration: &OsStr,
) -> Result<(), String> {
    return hand_over_plain_removal_with(
        common_dir,
        parent,
        parent_path,
        name,
        identity,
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

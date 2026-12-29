//! What:
//!  Queueing one leaving's delete again,
//!  for a renamed subvolume and for a renamed ordinary worktree folder,
//!  and the answer one command's look at the leavings came to.
//! Why:
//!  The leaving look's file reached the repository's code-line limit,
//!  and queueing one delete has two shapes:
//!  a subvolume proven by its id and a plain folder proven by its identity digest.
//!  Both answer the same `Leavings` value and the same attempts limit.

// What:     `debug` writes the look's journal line when a round already owes one delete.
// Why:      The command says why it queued nothing without writing to the person's standard error.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; the package's own logger, called by tag
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
// What:     `MAX_TRIES` is how many times a queue may cost one work item before the person is told.
// Why:      A delete the kernel keeps refusing ends in words a person acts on.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MAX_TRIES } from '../service_work_kinds_and_a_wake';
// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
// What:     `Leaving` is the record of one renamed folder and its work item.
// Why:      This file decides whether to queue its delete again.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Leaving } from './worktree_removal_leaving_that_outlives_its_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::Leaving;
// What:     `queue_the_delete_again` writes the queue record again and counts the attempt;
//           `forget_the_leaving` drops a record that names nothing this program owns.
// Why:      Every branch that leaves a folder alone forgets its leaving record, and a queued delete counts its attempt.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetTheLeaving, queueTheDeleteAgain } from './worktree_removal_leaving_that_outlives_its_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::{
    forget_the_leaving,
    queue_the_delete_again,
};
// What:     `is_a_leaving_name` recognizes the hidden hidden-folder shape.
// Why:      A record can only delete a folder named the way this program names its renamed folders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isALeavingName } from './worktree_removal_takes_its_pending_deletions';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::leaving_folder_name::is_a_leaving_name;
// What:     `identity_of` reads an opened folder's identity;
//           `open_root` and `open_directory_at` open the parent and the hidden name without following a link.
// Why:      A plain leaving is proven by the identity digest of the folder standing there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { identityOf } from '../fs_beneath_identity';
// import { openDirectoryAt, openRoot } from '../fs_beneath_open';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
// What:     the plain folder's reference and identity digest;
// Why:      The record names the folder kind and the digest the folder standing there must have.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PLAIN_WORKTREE_DELETE_REFERENCE, plainFolderIdentityDigest } from './worktree_removal_plain_folder_hand_over';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::{
    PLAIN_WORKTREE_DELETE_REFERENCE,
    plain_folder_identity_digest,
};
// What:     `work_directory`, `state_directory` and `FAILED` name the failed record of one plain folder's deletion.
// Why:      A failed record stands for the next command's failed-work notice, which tells the person once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { workDirectory } from '../work_item_record';
// import { stateDirectory, FAILED } from '../workItemStateDirectories';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    state_directory,
};
use std::collections::HashSet;
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeRemovalLeavingQueueing";

/// The words every line the leaving look writes starts with,
/// so a person reading a terminal knows which program said it.
pub(super) const SAID: &str = "monochromatic-git-policy-cli:";

/// What:
///  What one command's look at the leaving records came to.
/// Why:
///   The caller tells the service once when a delete was queued,
///  and writes every line it is given,
///  so the two halves of the answer travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Leavings = { queued: boolean; said: string[] };
/// ```
pub(crate) struct Leavings {
    /// Whether this command queued a delete a round of the service will run.
    pub(crate) queued: bool,
    /// What the person reads:
    /// one line per leaving this program may not delete and per queueing that could not be made.
    pub(crate) said: Vec<String>,
}

/// Whether an error means nothing stands at the name any more.
fn is_gone(kind: std::io::ErrorKind) -> bool {
    return kind == std::io::ErrorKind::NotFound || kind == std::io::ErrorKind::NotADirectory;
}

/// What:
///  Decide the leaving record of one renamed plain worktree folder.
/// Why:
///   The folder is proven by its identity digest,
///   and a directory of another identity is left exactly as it is and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queueOnePlainFolderLeaving(commonDir, record, id, leaving, owed, answer)
/// ```
pub(super) fn queue_one_plain_folder_leaving(
    common_dir: &Path,
    record: &Path,
    id: &str,
    leaving: &Leaving,
    owed: &HashSet<String>,
    answer: &mut Leavings,
) {
    let target: PathBuf = PathBuf::from(leaving.item.parent.as_str());
    if !target.is_absolute() || !is_a_leaving_name(target.as_path()) {
        answer.said.push(format!(
            "{SAID} the record {record:?} names {named}, which is not a name a removal of a worktree gives the folder it renames aside, so it was left exactly as it is.",
            named = target.display()
        ));
        forget_the_leaving(common_dir, id);
        return;
    }
    let Some(parent_path) = target.parent() else {
        forget_the_leaving(common_dir, id);
        return;
    };
    let Some(name) = target.file_name() else {
        forget_the_leaving(common_dir, id);
        return;
    };
    let parent: File = match open_root(parent_path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            forget_the_leaving(common_dir, id);
            return;
        }
        Err(error) => {
            answer.said.push(format!(
                "{SAID} {named} is where a removal renamed the folder of a worktree aside, and it cannot be looked at (the directory cannot be opened: {error}), so no delete of it was queued; remove it by hand and free the space it holds.",
                named = target.display()
            ));
            return;
        }
    };
    let standing: File = match open_directory_at(&parent, name) {
        Ok(opened) => opened,
        Err(error) if is_gone(error.kind()) => {
            forget_the_leaving(common_dir, id);
            return;
        }
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            answer.said.push(format!(
                "{SAID} the removal that recorded {named} renamed the folder aside, and a link stands there now instead of that folder, so it was left exactly as it is.",
                named = target.display()
            ));
            forget_the_leaving(common_dir, id);
            return;
        }
        Err(error) => {
            answer.said.push(format!(
                "{SAID} {named} is where a removal renamed the folder of a worktree aside, and it cannot be opened ({error}), so no delete of it was queued; remove it by hand and free the space it holds.",
                named = target.display()
            ));
            return;
        }
    };
    let actual: ObjectId = match identity_of(&standing) {
        Ok(found) => found,
        Err(error) => {
            answer.said.push(format!(
                "{SAID} {named} is where a removal renamed the folder of a worktree aside, and its identity cannot be read ({error}), so no delete of it was queued; remove it by hand and free the space it holds.",
                named = target.display()
            ));
            return;
        }
    };
    let digest: String = plain_folder_identity_digest(&actual);
    if digest != leaving.item.oid {
        answer.said.push(format!(
            "{SAID} the removal that recorded {named} renamed the folder of identity {recorded} aside, and a folder of identity {digest} stands there now, so it was left exactly as it is; remove it by hand if it is yours.",
            named = target.display(),
            recorded = leaving.item.oid
        ));
        forget_the_leaving(common_dir, id);
        return;
    }
    queue_the_delete_of_one_standing_leaving(common_dir, leaving, target.as_path(), owed, answer);
}

/// What:
///  Queue the delete of a leaving whose folder still stands where the rename put it,
///  unless a round already owes that delete,
///  and say so when the attempts a record may cost are spent.
/// Why:
///   A record in `pending`,
/// `claimed`,
/// `recovering` or `held` is work a round has or will be handed,
///  so queueing it again would cost a round and say nothing.
///   Everything else is a delete nothing reads again:
///  a record settled in `done` by a round that looked before the rename,
///  one settled in `failed` once its attempts ran out,
///  or no record at all.
///   The count of queueings is what ends this:
///  a directory the kernel refuses every time must be the person's to remove rather than an attempt on every command,
///  and the words name the directory and the command that ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (owed.has(leaving.item.id())) return;
/// if (leaving.tries >= MAX_TRIES) { answer.said.push(spentWords); return; }
/// const queued = queueTheDeleteAgain(commonDir, leaving); if (queued.error) { answer.said.push(cannotQueueWords(queued.error)); return; }
/// answer.queued = true;
/// ```
pub(super) fn queue_the_delete_of_one_standing_leaving(
    common_dir: &Path,
    leaving: &Leaving,
    target: &Path,
    owed: &HashSet<String>,
    answer: &mut Leavings,
) {
    if owed.contains(leaving.item.id().as_str()) {
        debug(
            TAG,
            format!(
                "a round of the service owes the delete of {}, so nothing here is queued",
                target.display()
            )
            .as_str(),
        );
        return;
    }
    let plain: bool = leaving.item.branch_ref == PLAIN_WORKTREE_DELETE_REFERENCE;
    if plain {
        let failed_record: PathBuf =
            state_directory(work_directory(common_dir).as_path(), FAILED).join(leaving.item.id());
        if failed_record.is_file() {
            debug(
                TAG,
                format!(
                    "the failed record of {} stands for the next command's failed-work notice, so nothing here is queued",
                    target.display()
                )
                .as_str(),
            );
            return;
        }
    }
    if leaving.tries >= MAX_TRIES {
        if plain {
            answer.said.push(format!(
                "{SAID} the folder a removed worktree was renamed to at {named} is still there after {} more attempts to delete it, so nothing here deletes it; `journalctl --identifier=monochromatic-git-policy-cli` says why the commit service could not, and `rm --recursive -- {operand_named}` removes it by hand and frees the space it holds.",
                leaving.tries,
                named = target.display(),
                operand_named = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(target.as_os_str().as_encoded_bytes())
            ));
            return;
        }
        answer.said.push(format!(
            "{SAID} the subvolume a removed worktree was renamed to at {named} is still there after {} more attempts to delete it, so nothing here deletes it; `journalctl --identifier=monochromatic-git-policy-cli` says why the commit service could not, and `btrfs subvolume delete {operand_named}` removes it by hand and frees the space it holds.",
            leaving.tries,
            named = target.display(),
            operand_named = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(target.as_os_str().as_encoded_bytes())
        ));
        return;
    }
    match queue_the_delete_again(common_dir, leaving) {
        // This command queued the delete, so it is the one whose queueing the record counts.
        Ok(true) => answer.queued = true,
        // Another command of the repository queued the same delete between this one's look and its write: that command's
        // count is the one this attempt costs, and this one says nothing about it.
        Ok(false) => {}
        Err(reason) => {
            if plain {
                answer.said.push(format!(
                    "{SAID} the folder a removed worktree was renamed to at {named} still stands there, and the delete that would remove it cannot be queued ({reason}), so `rm --recursive -- {operand_named}` removes it by hand and frees the space it holds.",
                    named = target.display(),
                    operand_named = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(target.as_os_str().as_encoded_bytes())
                ));
            } else {
                answer.said.push(format!(
                    "{SAID} the subvolume a removed worktree was renamed to at {named} still stands there, and the delete that would remove it cannot be queued ({reason}), so `btrfs subvolume delete {operand_named}` removes it by hand and frees the space it holds.",
                    named = target.display(),
                    operand_named = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(target.as_os_str().as_encoded_bytes())
                ));
            }
        }
    }
}

//! What:
//!  Asking the commit service to take up work an add leaves for it:
//!  one record in the queue of upkeep work,
//!  and one wake.
//! Why:
//!  An add leaves two things for the service:
//!  an unfinished add it tries to settle once,
//!  and a clone the add gave up,
//!  which the service looks through and removes later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await askTheCommitService(commonDir, reference, slot, context);
//! ```

/// Import the queue's writer.
/// What:
///  `enqueue` writes one record the commit service reads.
/// Why:
///  A record outlives the command and a service that could not be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { enqueue } from './work_item_enqueue';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
    enqueue_again_when_not_held,
    unfinished_add_record_is_pending,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE;
/// Import the record of the queue and its folder.
/// What:
///  `WorkItem` is one record,
///  and `work_directory` the folder they stand in.
/// Why:
///  The work is asked for with a record of the upkeep kind,
///  which every release of the service knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type WorkItem, workDirectory } from './work_item_record';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the wake of the service.
/// What:
///  `wake_the_service` starts the service where none runs and tells it to read its queue.
/// Why:
///  Without a wake the record waits for the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wakeTheService } from './worktree_remove_hand_over_queue_and_wake';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service;
/// Import the short checksum.
/// What:
///  `sha1` answers 20 bytes that differ when the input does.
/// Why:
///  A queue record's object field holds 40 digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha1').update(text).digest();
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
/// Import the hexadecimal text of bytes.
/// What:
///  Each byte as two digits.
/// Why:
///  The checksum is written into a text field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.toString('hex');
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// Import the time stamp.
/// What:
///  The time as text,
///  never the same twice.
/// Why:
///  Two requests must not share an id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date().toISOString();
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice;
/// Import what one Git call is made with.
/// What:
///  `GitContext` names the Git program and the environment laid over its own.
/// Why:
///  The wake finds the service through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitContext = { realGit: string; overlay: [string, string][] };
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the standard path type.
/// What:
///  `Path` is a borrowed path.
/// Why:
///  The queue stands in the common Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  Queue one pending upkeep record for `slot` when no pending record already asks for its try.
/// Why:
///  A look that skips a try leaves the try owed,
///  and so does a service that stops before the look runs;
///  a pending record brings it back even after the record whose look skipped is settled done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queueATryAgain(commonDir: string, slot: string): void;
/// ```
pub(crate) fn queue_a_try_again(
    common_dir: &Path,
    slot: &str,
) {
    let work: std::path::PathBuf = work_directory(common_dir);
    if unfinished_add_record_is_pending(work.as_path(), slot) {
        return;
    }
    let created: String = now_iso_never_the_same_twice();
    let named: String = format!("{slot}\0{created}");
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
        repository: common_dir.parent().unwrap_or(common_dir).to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(UNFINISHED_ADD_REFERENCE),
        oid: hexadecimal_of_bytes(sha1(named.as_bytes()).as_slice()),
        parent: String::from(slot),
        created,
        tries: 0,
        transport: false,
    };
    let _enqueued: Result<Enqueued, String> = enqueue(work.as_path(), &item);
}

/// What:
///  Write one queue record under `reference` that names `slot`,
///  and wake the service that reads it.
///  `&str` is borrowed text,
///  and `Result<(), String>` is success with no value or the reason it failed.
/// Why:
///  The upkeep step of the service does the work,
///  and a command waits for the service's greeting at most.
///
/// # Errors
/// The record cannot be written,
/// or no service could be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askTheCommitService(commonDir, reference, slot, context): Promise<void>;
/// ```
pub(super) fn ask_the_commit_service(
    common_dir: &Path,
    reference: &str,
    slot: &str,
    context: &GitContext,
) -> Result<(), String> {
    let created: String = now_iso_never_the_same_twice();
    let unfinished_add: bool = reference == UNFINISHED_ADD_REFERENCE;
    // One record stands for one slot, however often it is asked.
    // `format!` builds a new owned text; `\0` is a byte no name holds.
    let named: String = if unfinished_add {
        String::from(slot)
    } else {
        format!("{slot}\0{created}")
    };
    // What: `WorkItem { .. }` builds the record field by field.
    //       `unwrap_or` answers the fallback when a path has no parent,
    //       and `to_path_buf` copies a borrowed path into an owned one.
    // Why:  An upkeep record needs no new kind, so a service of another release reads it too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const item: WorkItem = { kind: 'maintenance', repository, gitDir, ref, oid, parent: '', created, tries: 0 };
    // ```
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
        repository: common_dir.parent().unwrap_or(common_dir).to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(reference),
        oid: hexadecimal_of_bytes(sha1(named.as_bytes()).as_slice()),
        parent: if unfinished_add {
            String::from(slot)
        } else {
            String::new()
        },
        created,
        tries: 0,
        transport: false,
    };
    if unfinished_add {
        let work: std::path::PathBuf = work_directory(common_dir);
        if !unfinished_add_record_is_pending(work.as_path(), slot) {
            enqueue_again_when_not_held(work.as_path(), &item)?;
        }
    } else {
        // `?` returns the writer's reason at once.
        enqueue(work_directory(common_dir).as_path(), &item)?;
    }
    return wake_the_service(context, common_dir);
}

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
///  The try counts the maintenance records carried,
///  for the looks they started.
/// Why:
///  A look that hits an error takes the count of the record that started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tryCounts: Map<string, number> = new Map();
/// ```
static TRY_COUNTS: std::sync::Mutex<Vec<(std::path::PathBuf, String, u32)>> =
    std::sync::Mutex::new(Vec::new());

/// What:
///  Record the try count the maintenance record of `slot` carries,
///  for the look it starts.
/// Why:
///  A look that hits an error grows the pause and stops at the queue's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheTryCount(commonDir: string, slot: string, tries: number): void;
/// ```
pub(crate) fn note_the_try_count(
    common_dir: &Path,
    slot: &str,
    tries: u32,
) {
    let mut counts = match TRY_COUNTS.lock() {
        Ok(held) => held,
        Err(poisoned) => poisoned.into_inner(),
    };
    counts.retain(|(repo, known, _)| return repo.as_path() != common_dir || known != slot);
    counts.push((common_dir.to_path_buf(), String::from(slot), tries));
}

/// What:
///  Take the try count recorded for `slot` in `common_dir`,
///  or zero when none stands.
/// Why:
///  One error adds one try to the count and its pause grows with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheTryCount(commonDir: string, slot: string): number;
/// ```
fn take_the_try_count(
    common_dir: &Path,
    slot: &str,
) -> u32 {
    let mut counts = match TRY_COUNTS.lock() {
        Ok(held) => held,
        Err(poisoned) => poisoned.into_inner(),
    };
    for index in 0..counts.len() {
        if counts[index].0.as_path() == common_dir && counts[index].1 == slot {
            return counts.remove(index).2;
        }
    }
    return 0;
}

/// What:
///  Queue one pending upkeep record for `slot`
///  when no pending record already asks for its try.
/// Why:
///  A look that skips a try leaves the try owed,
///  and so does a service that stops before the look runs;
///  a pending record brings it back even after the record whose look skipped is settled done.
///  An error counts its tries,
///  grows its pause and stops at the queue's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queueATryAgain(commonDir: string, slot: string, error: boolean): void;
/// ```
pub(crate) fn queue_a_try_again(
    common_dir: &Path,
    slot: &str,
    error: bool,
) {
    let work: std::path::PathBuf = work_directory(common_dir);
    if unfinished_add_record_is_pending(work.as_path(), slot) {
        return;
    }
    let tries: u32 = if error {
        let next: u32 = take_the_try_count(common_dir, slot).saturating_add(1);
        if next >= crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES {
            return;
        }
        next
    } else {
        0
    };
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
        tries,
        transport: false,
    };
    #[cfg(test)]
    {
        // What: the point a control holds before this try's record is written.
        // Why: a second look can then write its record first and show whether two pending records stand.
        let held_point: String = before_a_try_record_is_written_point(common_dir, slot);
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::run_on_any_thread(held_point.as_str());
    }
    let _enqueued: Result<Enqueued, String> = enqueue(work.as_path(), &item);
    #[cfg(test)]
    {
        // What: the point a control holds after the record is published and before its pause is stamped.
        // Why: a drain that reads the record here takes a pause meant to wait as already due.
        let held_point: String = after_a_try_record_is_published_point(common_dir, slot);
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::run_on_any_thread(held_point.as_str());
    }
    if error {
        let pause = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::pause_before(
            tries,
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::FIRST_PAUSE,
        );
        let pending = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(work.as_path(), crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING).join(item.id());
        if let Ok(file) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_without_blocking(pending.as_path()) {
            let _stamped: std::io::Result<()> =
                file.set_modified(std::time::SystemTime::now() + pause);
        }
    }
}

/// The fault point a control holds before an unfinished-add try record is written.
/// Why:
///  Two looks that both pass the pending check are held here to show whether the second record is refused.
#[cfg(test)]
pub(crate) fn before_a_try_record_is_written_point(
    common_dir: &Path,
    slot: &str,
) -> String {
    return format!("before-a-try-record-is-written:{}:{slot}", common_dir.display());
}

/// The fault point a control holds after an unfinished-add try record is published and before its pause is set.
/// Why:
///  A drain that looks here sees the record's pause as not yet written.
#[cfg(test)]
pub(crate) fn after_a_try_record_is_published_point(
    common_dir: &Path,
    slot: &str,
) -> String {
    return format!("after-a-try-record-is-published:{}:{slot}", common_dir.display());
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

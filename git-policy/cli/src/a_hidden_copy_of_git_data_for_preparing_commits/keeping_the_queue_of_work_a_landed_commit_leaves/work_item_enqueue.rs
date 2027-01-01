//! What:
//!  Writing one producer's record,
//!  or a round of them,
//!  to the queue,
//!  and finding what is already there.
//! Why:
//!   The producer never waits for a consumer and never reads the queue back,
//!  so the id is the idempotency key and the exclusive publish makes two racing producers agree on one winner.
//!   A replayed landing and a restarted service enqueue again,
//!  and the second time must change nothing.
//! The work record itself is described beside it in `work_item.rs`,
//!  which re-exports these so a caller names one module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await enqueueAll(workDir, items); // 'added' | 'known' for each, in the order given
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::{
    write_private_file_unsynced,
    write_private_file_unsynced_modified,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    entries_oldest_first,
    id_of_entry,
    state_directory,
};
use std::collections::HashSet;
use std::path::Path;
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  Whether an enqueue added the item or found it already known.
/// Why:
///   A landing that is replayed,
/// or a daemon that restarts,
/// enqueues again;
/// the second time must change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Enqueued = 'added' | 'known';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enqueued {
    /// A new pending item was written.
    Added,
    /// The id already exists in some state directory.
    Known,
}

/// What:
///  The ids of the items that hold a claim file in `claimed` or `recovering`,
/// from one listing of each.
/// Why:
///  `enqueue_all` treats an item that is being worked on as already known,
/// and a round of items must answer that
///  for all of them from one listing per directory rather than one per item (`RG2`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set([CLAIMED, RECOVERING].flatMap((state) => entriesOldestFirst(workDir, state).map(([name]) => idOfEntry(name))))
/// ```
fn claimed_or_recovering_ids(work_dir: &Path) -> HashSet<String> {
    let mut held: HashSet<String> = HashSet::new();
    for state in [CLAIMED, RECOVERING] {
        for (name, _modified) in entries_oldest_first(work_dir, state) {
            held.insert(String::from(id_of_entry(name.as_str())));
        }
    }
    return held;
}

/// What:
///  Write `item` as a pending record,
/// whole or absent,
/// unless its id is already in any state,
/// and answer whether it was added.
///  The producer never waits for a consumer and never reads anything back.
/// Why:
///   The id is the idempotency key;
/// the exclusive publish makes two racing producers agree on one winner.
/// This is `enqueue_all` for one item.
///
/// # Errors
///
/// As `enqueue_all`.
pub fn enqueue(
    work_dir: &Path,
    item: &WorkItem,
) -> Result<Enqueued, String> {
    let answers: Vec<Enqueued> = enqueue_all(work_dir, std::slice::from_ref(item))?;
    let Some(answer) = answers.first() else {
        return Err(format!(
            "the round of the one item {} answered nothing",
            item.id()
        ));
    };
    return Ok(*answer);
}

/// What:
///  Write every item of one producer's round as a pending record,
/// whole or absent,
/// unless its id is already in any state,
/// answering what happened to each in the order given.
/// Why:
///   The id is the idempotency key;
/// the exclusive publish makes two racing producers agree on one winner.
/// A round that asked `claimed` and `recovering` once per item cost one listing per item,
/// so a producer of N items cost N listings (`RG2`);
/// the round takes each of those listings once.
/// The price is the window the listing opens:
/// an item that a consumer claims
///  after the round listed the claims is queued again,
/// because nothing reads the queue back.
///
/// # Errors
///
/// A state directory that cannot be made,
/// or a pending record that cannot be written for a reason other than its id being there already.
pub fn enqueue_all(
    work_dir: &Path,
    items: &[WorkItem],
) -> Result<Vec<Enqueued>, String> {
    return write_the_round(work_dir, items, None, None);
}

/// What:
///  Write one worktree removal record again when its worktree still stands,
///  whatever finished or failed record the queue already holds.
/// Why:
///  A removal kept for files Git refuses,
///  a holder inside it or a finished record that named a folder still standing
///  must not swallow the later landing that asks again.
///  A worktree whose folder is gone keeps its finished record,
///  and a waiting or claimed record always answers `Known`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await enqueueWorktreeRemovalAgain(workDir, item, folderExists);
/// ```
///
/// # Errors
///
/// As `enqueue_all`.
pub(crate) fn enqueue_worktree_removal_again(
    work_dir: &Path,
    item: &WorkItem,
    folder_exists: bool,
) -> Result<Enqueued, String> {
    let answers: Vec<Enqueued> = write_the_round(
        work_dir,
        std::slice::from_ref(item),
        None,
        Some(folder_exists),
    )?;
    let Some(answer) = answers.first() else {
        return Err(format!(
            "the round of the one item {} answered nothing",
            item.id()
        ));
    };
    return Ok(*answer);
}

/// What:
///  Write one record that waits for the programs of the command that asked for its push,
///  naming that command in the record itself.
/// Why:
///   A push record a merge,
/// a cherry-pick,
/// a revert,
/// an applied patch or a pull leaves is written before anything asks whether a service can be reached,
/// and the programs its push must run with travel in the wake that follows it.
/// The record therefore names the command whose programs are coming,
/// so no round claims it while that command lives
///  (`push_record_waiting_for_its_programs.rs`).
/// This is the one producer of such a record;
///  every other record of the queue is written as it was.
///
/// # Errors
///
/// As `enqueue_all`.
pub(crate) fn enqueue_waiting_for_its_programs(
    work_dir: &Path,
    item: &WorkItem,
    command: &str,
) -> Result<Enqueued, String> {
    let answers: Vec<Enqueued> =
        write_the_round(work_dir, std::slice::from_ref(item), Some(command), None)?;
    let Some(answer) = answers.first() else {
        return Err(format!(
            "the round of the one item {} answered nothing",
            item.id()
        ));
    };
    return Ok(*answer);
}

/// What:
///  Write every item of one producer's round,
///  each as the line its producer builds,
///  whole or absent,
///  unless its id is already in any state.
/// Why:
///   `enqueue_all` and the one record that names the command its programs come from differ only in the line they write,
///  so the listing of the claims,
///  the idempotency of the id and the exclusive publish sit here once.
///
/// # Errors
///
/// A state directory that cannot be made,
/// or a pending record that cannot be written for a reason other than its id being there already.
/// Write one record as pending unless a pending,
/// claimed or recovering record of its id stands,
/// ignoring any finished or failed record of that id.
/// Why:
///  One upkeep record stands for a slot however often a command asks for it,
///  and a finished record must not stop the next ask for that slot from being queued.
pub(crate) fn enqueue_again_when_not_held(
    work_dir: &Path,
    item: &WorkItem,
) -> Result<Enqueued, String> {
    let answers: Vec<Enqueued> =
        write_the_round(work_dir, std::slice::from_ref(item), None, Some(true))?;
    let Some(answer) = answers.first() else {
        return Err(format!(
            "the round of the one item {} answered nothing",
            item.id()
        ));
    };
    return Ok(*answer);
}

/// What:
///  Publish one unfinished-add try-again record at its stable id,
///  or answer `Known` when that pending name is already taken,
///  with its pause already set when it has one.
/// Why:
///  A reader sees the record from the instant its name exists,
///  so a pause stamped later lets a drain take it before the pause;
///  the stable id makes two looks that both passed the pending check publish one record,
///  and a finished or claimed record of the id does not stop the try being queued again.
///
/// # Errors
///
/// A state directory that cannot be made,
/// or a pending record that cannot be written for a reason other than its id being there already.
pub(crate) fn enqueue_unfinished_add_try_again(
    work_dir: &Path,
    item: &WorkItem,
    pause: Option<Duration>,
) -> Result<Enqueued, String> {
    for state in [PENDING, CLAIMED, DONE, FAILED] {
        if let Err(error) = create_private_directory_all(state_directory(work_dir, state).as_path())
        {
            return Err(format!("creating the {state} directory failed: {error}"));
        }
    }
    let id: String = item.id();
    let path = state_directory(work_dir, PENDING).join(id.as_str());
    let line: String = item.encode();
    let written: std::io::Result<()> = match pause {
        Some(duration) => write_private_file_unsynced_modified(
            path.as_path(),
            line.as_bytes(),
            SystemTime::now() + duration,
        ),
        None => write_private_file_unsynced(path.as_path(), line.as_bytes()),
    };
    return match written {
        Ok(()) => Ok(Enqueued::Added),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(Enqueued::Known),
        Err(error) => Err(format!("writing the work item {id} failed: {error}")),
    };
}

/// What:
///  Whether a pending record already asks a try to settle the unfinished add of `slot`,
///  whatever id that record has.
/// Why:
///  A try skipped by a look queues its own follow-up record,
///  and a later command asking again must not queue a second one for the same slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfinishedAddRecordIsPending(workDir: string, slot: string): boolean;
/// ```
pub(crate) fn unfinished_add_record_is_pending(
    work_dir: &Path,
    slot: &str,
) -> bool {
    for (id, _modified) in entries_oldest_first(work_dir, PENDING) {
        let path = state_directory(work_dir, PENDING).join(id.as_str());
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) else {
            continue;
        };
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        if item.kind
            == crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance
            && item.branch_ref
                == crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE
            && item.parent == slot
        {
            return true;
        }
    }
    return false;
}

fn write_the_round(
    work_dir: &Path,
    items: &[WorkItem],
    programs_from: Option<&str>,
    worktree_removal_of_a_folder: Option<bool>,
) -> Result<Vec<Enqueued>, String> {
    for state in [PENDING, CLAIMED, DONE, FAILED] {
        if let Err(error) = create_private_directory_all(state_directory(work_dir, state).as_path())
        {
            return Err(format!("creating the {state} directory failed: {error}"));
        }
    }
    // The claims are listed once for the whole round; `done` and `failed` are named by the id alone, so each item asks
    //  about them by name and no listing sees them.
    let mut held: HashSet<String> = claimed_or_recovering_ids(work_dir);
    let mut answers: Vec<Enqueued> = Vec::with_capacity(items.len());
    for item in items {
        let id: String = item.id();
        // A round holds every id once: a second item of one id finds the first one's record where the round put it.
        // A finished removal blocks only while its worktree is gone.
        let done_blocks: bool = match worktree_removal_of_a_folder {
            Some(folder_exists) => !folder_exists,
            None => true,
        };
        // A failed removal counts like a finished one: only while its worktree is gone.
        let failed_blocks: bool = match worktree_removal_of_a_folder {
            Some(folder_exists) => !folder_exists,
            None => true,
        };
        if held.contains(id.as_str())
            || (done_blocks && state_directory(work_dir, DONE).join(id.as_str()).exists())
            || (failed_blocks && state_directory(work_dir, FAILED).join(id.as_str()).exists())
        {
            answers.push(Enqueued::Known);
            continue;
        }
        let line: String = match programs_from {
            Some(named) => crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::with_programs_from(
                item.encode().as_str(),
                named,
            ),
            None => item.encode(),
        };
        match write_private_file_unsynced(
            state_directory(work_dir, PENDING)
                .join(id.as_str())
                .as_path(),
            line.as_bytes(),
        ) {
            Ok(()) => {
                held.insert(id);
                answers.push(Enqueued::Added);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                answers.push(Enqueued::Known)
            }
            Err(error) => return Err(format!("writing the work item {id} failed: {error}")),
        }
    }
    return Ok(answers);
}

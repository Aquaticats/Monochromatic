//! What:
//!  How one item whose kind answers with words rather than a push is settled:
//! a skipped one is done and says why,
//! a failed one is failed and says why,
//! and one that answered `Retry` keeps its claim,
//! whose lease running out queues it again with one more try.
//! Why:
//!  A trash and a preview and a relink and a subvolume delete answer the same four verdicts and leave the person the same two kinds of line,
//! so the drain keeps one account of them,
//! and the file they sit in stays short enough to read whole.
//! A retryable answer is a condition that can pass (a busy volume,
//! a full disk,
//! an I/O error),
//! so it may not become a failed record:
//! nothing scans `failed`,
//! and an id that reached it can never be queued again,
//! which leaves a copy of the source that proved stale on the disk for ever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleWithTheWords(held, workDir, item, verdict, kind)
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::settle_all_awaiting;
/// Import the settlement that writes a failed record's reason and time.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::settle_all_awaiting_with_last_failure;
/// Import the settlement that writes a finished record's note.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::settle_all_awaiting_with_answers;
/// Import the writer that keeps a retryable failure's words in the claimed record.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::name_the_last_failure_in_claim;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the claimed record and the work item it holds.
/// Why:
///  Settlement reads the item's reference,
///  and the journal names what kind of folder the delete record is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Claimed, WorkItem } from './work_item_record';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the reference that marks a plain folder's delete record.
/// Why:
///  A plain folder's delete shares the subvolume delete kind,
///  and its journal line calls it a folder rather than a subvolume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLAIN_WORKTREE_DELETE_REFERENCE } from './worktree_removal_plain_folder_hand_over';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::PLAIN_WORKTREE_DELETE_REFERENCE;

/// What:
///  The word the service log uses for what one delete record names a folder or a subvolume.
/// Why:
///  A plain folder's delete shares the subvolume delete kind,
///  so its record's reference decides the word a person reads in the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatTheDeleteIs = (item) => item.branchRef === PLAIN_WORKTREE_DELETE_REFERENCE ? 'folder' : 'subvolume';
/// ```
fn what_the_delete_is(item: &WorkItem) -> &'static str {
    if item.branch_ref == PLAIN_WORKTREE_DELETE_REFERENCE {
        return "folder";
    }
    return "subvolume";
}

/// What:
///  What the queue does when a retryable item's claim expires.
/// Why:
///   Recovery counts this attempt before it compares the count with `MAX_TRIES`.
/// The journal must not promise a further run once the record is due to move to `failed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = tries + 1 < MAX_TRIES ? 'pending' : 'failed';
/// ```
fn when_the_claim_expires(tries: u32) -> &'static str {
    if tries.saturating_add(1) < MAX_TRIES {
        return "the record returns to the queue when its claim expires";
    }
    return "the retry limit is reached and the record moves to failed when its claim expires";
}

/// What:
///  Settle one item whose kind answers with words rather than a push:
/// a skipped one is done and says why,
/// a failed one is failed and says why,
/// and a retryable one is left where it is with the reason said.
/// Why:
///   The kinds differ only in the words the person reads,
/// so the account of them is one function.
/// A retried item is settled by nothing here:
/// its claim keeps its lease,
/// and the lease running out returns the record to `pending` or moves it to `failed` at the limit
/// (`work_item_recovery.rs`),
/// which is the retry the answer asked for.
///  The look that kept it answers that moment as when to look at this directory again
/// (`service_work_drain_pending_claims.rs`),
/// so the record is queued again and run without another request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleWithTheWords(held, workDir, item, verdict, kind)
/// ```
pub(crate) async fn settle_with_the_words(
    held: HeldClaims,
    work_dir: &Path,
    item: Claimed,
    verdict: Verdict,
    kind: &str,
) -> Option<HeldClaims> {
    match verdict {
        Verdict::Done => {
            forget_the_reason(kind, &item);
            return settle_all_awaiting(held, work_dir, vec![item], DONE).await;
        }
        Verdict::DoneWithNote(note) => {
            // What: a finished relink record that keeps the note its handler returned.
            // Why:  the fact that missing metadata was fetched with the network and for which package outlives the report.
            // In TS: `forgetTheReason(kind, item); return settleAllAwaitingWithAnswers(held, workDir, [item], DONE, undefined, note);`
            forget_the_reason(kind, &item);
            return settle_all_awaiting_with_answers(
                held,
                work_dir,
                vec![item],
                DONE,
                None,
                Some(note.as_str()),
            )
            .await;
        }
        Verdict::Delivered {
            said,
            ..
        } => {
            // Only a push answers this, and a push is settled by `settle_after_the_push`, which records what it said before
            //  the item moves. A kind that answers in words reaches this only if a handler is given a push's verdict shape,
            //  which this module cannot make: the words are said rather than dropped, and the item is settled as done, because
            //  nothing here may fail a person's work over the shape of an answer.
            warn(format!(
                "a step that answers in words answered as a push did, and its words are said here: {said}"
            ).as_str());
            forget_the_reason(kind, &item);
            return settle_all_awaiting(held, work_dir, vec![item], DONE).await;
        }
        Verdict::Failed(reason) => {
            say_it_failed(kind, &item, reason.as_str());
            forget_the_reason(kind, &item);
            // What: the answer every failed record keeps, so a reader learns what the handler gave up on.
            // Why:  a person who later finds the record in `failed` sees the last words of the failure.
            // In TS: `return settleAllAwaitingWithLastFailure(held, workDir, [item], FAILED, reason);`
            return settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                vec![item],
                FAILED,
                Some(reason.as_str()),
            )
            .await;
        }
        Verdict::NoRemoteAtTheAddress {
            address,
            said,
        } => {
            // Only a push answers this, and a push is settled by `settle_after_the_push`, which writes the record that names
            //  the address. A kind that answers in words reaches it only if a handler is given a push's verdict shape, which
            //  this module cannot make: the failure and the address are said, so nothing is dropped.
            let reason: String =
                format!("the push went to `{address}`, which holds no repository: {said}");
            say_it_failed(kind, &item, reason.as_str());
            forget_the_reason(kind, &item);
            return settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                vec![item],
                FAILED,
                Some(reason.as_str()),
            )
            .await;
        }
        Verdict::Retry(reason) => {
            if let Err(problem) = name_the_last_failure_in_claim(
                work_dir,
                item.name.as_str(),
                &item.item,
                reason.as_str(),
            ) {
                warn(problem.as_str());
            }
            keep_the_reason(kind, &item, reason.as_str());
            say_it_failed(
                kind,
                &item,
                format!("{reason}. {}", when_the_claim_expires(item.item.tries)).as_str(),
            );
            return Some(held);
        }
        Verdict::Skipped(reason) => {
            match kind {
                "trash" => log(format!(
                    "the trash {} was left as it is: {reason}",
                    item.item.parent
                )
                .as_str()),
                "prewarm" => log(format!(
                    "the Cargo build directory of {} was left as it is: {reason}",
                    item.item.repository.display()
                )
                .as_str()),
                "relink" => log(format!(
                    "the package state of {} was left as it is: {reason}",
                    item.item.repository.display()
                )
                .as_str()),
                "subvolume delete" => log(format!(
                    "the {} {} was left as it is: {reason}",
                    what_the_delete_is(&item.item),
                    item.item.parent
                )
                .as_str()),
                "landed sweep" => log(format!(
                    "the landed sweep {} was skipped: {reason}",
                    item.item.id()
                )
                .as_str()),
                _ => log(format!("the review of {} was skipped: {reason}", item.item.oid).as_str()),
            }
            forget_the_reason(kind, &item);
            return settle_all_awaiting(held, work_dir, vec![item], DONE).await;
        }
    }
}

/// What:
///  Keep the answer the last try of a relink gave,
///  for the notice a record that runs out its tries leaves.
/// Why:
///   A record whose tries ran out is given up on by the recovery,
///   which holds the record and never the answer the tool gave,
///   so a count of tries would be the only word about a worktree whose links still name another checkout.
///   The kinds that answer in words share this step,
///   and only a relink leaves a notice that can quote a tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (kind === 'relink') remember(item.item.gitDir, item.item.id(), reason);
/// ```
fn keep_the_reason(
    kind: &str,
    item: &Claimed,
    reason: &str,
) {
    if kind != "relink" {
        return;
    }
    if let Err(problem) = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_failure::remember(
        item.item.git_dir.as_path(),
        item.item.id().as_str(),
        reason,
    ) {
        warn(format!(
            "the reason the relink of {} failed could not be kept for the person: {problem}",
            item.item.repository.display()
        ).as_str());
    }
}

/// What:
///  Take a kept reason away,
///  because the record it belongs to settled and nothing reads it again.
/// Why:
///   The reason is a file of its own,
///   and a record that is done or failed leaves no step that would remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (kind === 'relink') forget(item.item.gitDir, item.item.id());
/// ```
fn forget_the_reason(
    kind: &str,
    item: &Claimed,
) {
    if kind == "landed sweep" {
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::forget_sweep_record(
            item.item.git_dir.as_path(),
            item.item.id().as_str(),
        );
    }
    if kind != "relink" {
        return;
    }
    crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_failure::forget(
        item.item.git_dir.as_path(),
        item.item.id().as_str(),
    );
}

/// What:
///  Say in the service's log what one item of `kind` could not do,
/// and why.
/// Why:
///   The kinds differ only in what the person reads,
/// and a retried item says the same thing plus what happens next,
/// so one function says it for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayItFailed(kind, item, reason) // every line goes to the service's log, through the queue that never holds its caller
/// ```
fn say_it_failed(
    kind: &str,
    item: &Claimed,
    reason: &str,
) {
    match kind {
        "trash" => warn(
            format!(
                "the trash {} could not be emptied: {reason}",
                item.item.parent
            )
            .as_str(),
        ),
        "prewarm" => warn(
            format!(
                "the Cargo build directory of {} could not be filled: {reason}",
                item.item.repository.display()
            )
            .as_str(),
        ),
        "relink" => warn(
            format!(
                "the package state of {} could not be relinked: {reason}",
                item.item.repository.display()
            )
            .as_str(),
        ),
        "subvolume delete" => warn(
            format!(
                "the {} {} could not be deleted: {reason}",
                what_the_delete_is(&item.item),
                item.item.parent
            )
            .as_str(),
        ),
        "landed sweep" => warn(
            format!(
                "the landed sweep {} could not finish: {reason}",
                item.item.id()
            )
            .as_str(),
        ),
        _ => warn(format!("the review of {} failed: {reason}", item.item.oid).as_str()),
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_work_settling_with_words_tests.rs"]
mod tests;

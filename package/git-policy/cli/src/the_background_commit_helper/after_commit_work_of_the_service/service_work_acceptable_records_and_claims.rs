//! What:
//!  Which records of the work directory are acceptable work,
//!  and what becomes of the claims this instance holds:
//!  the fields an item must carry before anything runs it,
//!  settling every claim to a state,
//!  and keeping only the claims a renewal still holds.
//! Why:
//!  Anyone who can write the work directory can write an item,
//!  so the fields that become a directory,
//!  a reference or a program argument are checked before they are used,
//!  and an item whose claim another instance took over must not run twice;
//!  these rules bound the drain and hold no state of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ok = isAcceptable(item, gitDir);
//! settleAll(workDir, held, claimed, 'failed');
//! const mine = stillHeld(held, workDir, claimed);
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
/// Import the writer that puts a failed record's answer and time into its own record.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::{
    name_the_last_failure,
    name_the_note,
};
/// Import the kind whose failed record names its last try's answer.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the state whose record is the one a person reads after the worktree is gone.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Whether an item is one this service should act on for this repository.
/// Why:
///   Anyone who can write the work directory can write an item,
/// so the fields that become a directory,
/// a reference or a program argument are checked before they are used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAcceptable(item, gitDir)
/// ```
pub fn is_acceptable(
    item: &WorkItem,
    git_dir: &Path,
) -> bool {
    return item.repository.is_absolute()
        && item.repository.is_dir()
        && item.git_dir.as_path() == git_dir
        && item.branch_ref.starts_with("refs/")
        && !item.branch_ref.contains(['\0', '\n', ' '])
        && item.oid.len() >= 40
        && item.oid.as_bytes().iter().all(u8::is_ascii_hexdigit);
}

/// Moves the claims to `state` and stops renewing them;
/// a claim that another instance took over is said,
/// and left to it;
/// and a relink settled in `failed` with an answer keeps that answer in its record.
pub(crate) fn settle_all(
    work_dir: &Path,
    held: &HeldClaims,
    claimed: &[Claimed],
    state: &str,
    last_failure: Option<&str>,
    note: Option<&str>,
) {
    for item in claimed {
        // What: write a finished relink's note into its still-claimed record before the move publishes it.
        // Why:  the `done` record keeps the fact that missing metadata was fetched with the network and for which package.
        // In TS: `if (state === DONE && note && item.item.kind === 'relink') nameTheNote(workDir, item.name, item.item, note);`
        if let Some(said) = note
            && state == DONE
            && item.item.kind == WorkKind::Relink
            && let Err(problem) = name_the_note(work_dir, item.name.as_str(), &item.item, said)
        {
            warn(problem.as_str());
        }
        match held.settle(work_dir, item.id.as_str(), state) {
            Ok(()) => {
                // What: the answer and time written into every failed record, when this settlement has an answer.
                // Why:  the record is what remains after the sidecar reason and the worktree's notice are gone,
                //       and a record the service refused to run says why even when no handler gave words.
                // In TS: `if (state === FAILED) nameTheLastFailure(workDir, item, lastFailure ?? UNACCEPTABLE_REASON);`
                if state == FAILED {
                    let reason: &str = last_failure
                        .unwrap_or(crate::the_background_commit_helper::after_commit_work_of_the_service::failed_work_records_that_say_why_and_go_in_time::UNACCEPTABLE_REASON);
                    if let Err(problem) = name_the_last_failure(work_dir, &item.item, reason) {
                        warn(problem.as_str());
                    }
                }
            }
            Err(reason) => warn(format!("{reason}").as_str()),
        }
    }
}

/// What:
///  The claims of `claimed` that this instance still holds,
/// before their work starts.
/// Why:
///   A claim whose renewal found it gone was taken over:
/// another instance runs that item now,
/// so running it here as well would do it twice.
/// The claim is forgotten and the loss said,
/// and nothing else is done for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimed.filter((c) => held.isHeld(c.id))
/// ```
pub(crate) fn still_held(
    held: &HeldClaims,
    work_dir: &Path,
    claimed: Vec<Claimed>,
) -> Vec<Claimed> {
    let mut mine: Vec<Claimed> = Vec::new();
    let mut lost: Vec<Claimed> = Vec::new();
    for item in claimed {
        if held.is_held_on_disk(work_dir, item.id.as_str()) {
            mine.push(item);
        } else {
            lost.push(item);
        }
    }
    for item in lost {
        warn(format!(
            "the claim on {} ran out before this instance could run it, so another instance took the work over and it is not run here",
            item.id
        ).as_str());
        held.release(item.id.as_str());
    }
    return mine;
}

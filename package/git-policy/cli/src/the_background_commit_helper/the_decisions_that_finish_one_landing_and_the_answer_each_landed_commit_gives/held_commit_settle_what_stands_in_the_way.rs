//! What:
//!  The reference locks that can refuse the branch write of a held commit,
//!  the ones still standing,
//!  whether the write may be tried now,
//!  and whether a settlement may remove one at all.
//! Why:
//!   A live holder lets go within its step,
//!  so a landing waits for one and lands;
//!  a command that merely resumes a held commit does not wait at all,
//!  it looks once and says what stands.
//!  Only the locks that can refuse this write are asked for,
//!  so a lock of another reference never keeps a settlement from trying.
//!  It sits in a file of its own because the settlement was over the limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const locks = standingLocks(candidates); if (locks.length === 0) return { ready: true };
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::finding_reference_lock_files::{
    Candidate,
    locks_that_can_refuse_a_write,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::the_background_commit_helper::landing_commits::service_land_reference_lock::{
    Waiting,
    wait_out_the_reference_locks_of,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::{
    remove_if_unowned,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Unheld;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::the_bounded_holder_scan_where_only_a_writer_counts;
use std::path::PathBuf;
use std::time::Instant;

/// Whether a settlement may remove a reference lock that the judgement proves stale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clearing {
    /// Never remove one:
    /// the caller is a command resuming work,
    /// not a landing.
    Never,
    /// Clear the ones a proof reaches,
    /// as the landing that waits for them does.
    Proved,
}

/// The Git directories whose reference locks can refuse a batch's branch write:
/// the common one holds the references,
/// and a linked worktree keeps its own `HEAD.lock` in its own Git directory.
fn lock_roots(held: &Held) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![held.common_dir.clone()];
    if held.git_dir != held.common_dir {
        roots.push(held.git_dir.clone());
    }
    return roots;
}

/// The locks of `candidates` that stand now.
fn standing_locks(candidates: &[Candidate]) -> Vec<PathBuf> {
    let mut locks: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        if candidate.lock.symlink_metadata().is_ok() {
            locks.push(candidate.lock.clone());
        }
    }
    return locks;
}

/// What:
///  The locks that stand now and can refuse a held commit's own branch write,
///  the index lock the settlement installs its entries under included.
/// Why:
///   The service watches these files while the commit waits and tries the settlement again when one changes;
///  a lock of another reference is not in its way and is not one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// locksNow(held) // [indexLock, mainLock, ...]
/// ```
pub(crate) fn locks_now(held: &Held) -> Vec<PathBuf> {
    let mut locks: Vec<PathBuf> = Vec::new();
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    if index_lock.symlink_metadata().is_ok() {
        locks.push(index_lock);
    }
    let candidates: Vec<Candidate> = locks_that_can_refuse_a_write(
        lock_roots(held).as_slice(),
        held.reference.bytes(),
        kept_reference(held.seq).as_bytes(),
    );
    locks.extend(standing_locks(candidates.as_slice()));
    locks.sort();
    locks.dedup();
    return locks;
}

/// What:
///  Whether the branch write may be tried now,
///  and the locks in its way when it may not.
/// Why:
///   A live holder lets go within its step,
///  so a landing waits for one and lands;
///  a command that merely resumes a held commit does not wait at all,
///  it looks once and says what stands.
///  Under `Clearing::Proved` this is the landing's own wait with no time left in it,
///  which judges every lock in its way once and clears the ones the proof reaches.
///  Only the locks that can refuse this write are asked for (`locks_that_can_refuse`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const locks = standingLocks(candidates); if (locks.length === 0) return { ready: true }; ... { ready: false, locks }
/// ```
pub(crate) fn readiness(
    held: &Held,
    clearing: Clearing,
) -> Result<(), Vec<PathBuf>> {
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    if index_lock.symlink_metadata().is_ok() {
        if matches!(clearing, Clearing::Proved) {
            let outcome = remove_if_unowned(
                &SYSTEM,
                held.index.as_path(),
                &the_bounded_holder_scan_where_only_a_writer_counts,
            );
            if matches!(outcome, Unheld::Removed(_)) {
                // The lock is set aside, so the branch may move.
            } else if index_lock.symlink_metadata().is_ok() {
                return Err(vec![index_lock]);
            }
        } else {
            return Err(vec![index_lock]);
        }
    }
    let candidates: Vec<Candidate> = locks_that_can_refuse_a_write(
        lock_roots(held).as_slice(),
        held.reference.bytes(),
        kept_reference(held.seq).as_bytes(),
    );
    if matches!(clearing, Clearing::Proved) {
        let waiting =
            wait_out_the_reference_locks_of(candidates.as_slice(), &Judge::here(), Instant::now());
        if matches!(waiting, Waiting::Gone) {
            return Ok(());
        }
    }
    let locks: Vec<PathBuf> = standing_locks(candidates.as_slice());
    return if locks.is_empty() { Ok(()) } else { Err(locks) };
}

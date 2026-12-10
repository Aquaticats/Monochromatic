//! What:
//!  The one attempt to take Git's index lock that never waits:
//!  the marker is written,
//!  the lock is placed by exclusive creation,
//!  a stale lock the proof reaches is removed and the placement tried once more,
//!  and every other holder leaves the batch open for the next round.
//! Why:
//!   Finishing a batch a killed service left open must not hold up the next batch for the whole limit;
//!  a foreign holder,
//!  or a service holder that still runs,
//!  leaves the batch open for the next round,
//!  which is why this face takes no announcement and no ceiling.
//!  It sits in a file of its own because the index lock's file was over the limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const taken: IndexLock | undefined = tryAcquire(index, seq);
//! ```

use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::{
    Placed,
    Platform,
    SYSTEM,
    log_placement_failure,
    place_lock,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::{
    Reclaimed,
    reclaim,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::staging_files_of_the_lock::{
    refresh_age,
    remove_dead_staging,
    stage_marker_synced,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use std::path::{
    Path,
    PathBuf,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;

/// What:
///  One attempt to take the lock,
/// with no wait.
/// Why:
///   Finishing a batch a killed service left open must not hold up the next batch for the whole limit;
/// a foreign holder,
/// or
///  a service holder that still runs,
/// leaves the batch open for the next round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tryAcquireIndexLock(index, seq)
/// ```
pub fn try_acquire(
    index: &Path,
    seq: u64,
) -> Option<IndexLock> {
    return try_acquire_on(&SYSTEM, index, seq);
}

/// `try_acquire` with the calls of `platform`.
pub fn try_acquire_on(
    platform: &Platform,
    index: &Path,
    seq: u64,
) -> Option<IndexLock> {
    let lock: PathBuf = lock_path_of(index);
    let marker: String = match marker_text(seq, platform.identity) {
        Ok(text) => text,
        Err(error) => {
            service_error_line(format!(
                "cannot take the index lock {}: this process has no birth identity to name in the lock ({error})",
                lock.display()
            ).as_str());
            return None;
        }
    };
    let (staged, held) = match stage_marker_synced(platform.sync, &lock, seq, marker.as_str()) {
        Ok(made) => made,
        Err(error) => {
            log_placement_failure(&lock, &error);
            return None;
        }
    };
    refresh_age(&held);
    let attempt: std::io::Result<Placed> =
        match place_lock(platform, &staged, marker.as_str(), &lock) {
            // A stale lock removed (or replaced by then) is worth one more placement; a lock another reclaimer is removing, a live
            //  one, and one that cannot be removed leave the batch open for the next round.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                match reclaim(platform, &lock) {
                    Reclaimed::Removed | Reclaimed::Changed => {
                        place_lock(platform, &staged, marker.as_str(), &lock)
                    }
                    Reclaimed::Busy
                    | Reclaimed::Kept
                    | Reclaimed::Stuck
                    | Reclaimed::Unguarded(_)
                    | Reclaimed::Foreign {
                        ..
                    }
                    | Reclaimed::Unjudged {
                        ..
                    } => Err(error),
                }
            }
            other => other,
        };
    let _removed = std::fs::remove_file(&staged);
    let placed: Placed = match attempt {
        Ok(found) => found,
        Err(error) => {
            log_placement_failure(&lock, &error);
            return None;
        }
    };
    remove_dead_staging(&lock);
    return Some(IndexLock::placed(
        lock,
        index,
        marker,
        placed.held_or(held),
        (platform.inspect, platform.release),
    ));
}

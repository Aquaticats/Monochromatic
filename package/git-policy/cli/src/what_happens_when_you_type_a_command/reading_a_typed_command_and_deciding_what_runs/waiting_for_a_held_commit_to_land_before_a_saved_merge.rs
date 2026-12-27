//! What:
//!  Wait a short second look while the commit service's own live hold on `index.lock`
//!  is landing a held commit whose reference lock is gone,
//!  before a saved merge is made again or installed.
//! Why:
//!  The service lands the held commit as soon as its lock goes;
//!  a saved merge made or installed before that names a head the branch has left,
//!  and its install meets the files the held commit is still writing.
//!  A lock that any other program holds,
//!  or that stays after the second look,
//!  is not waited for:
//!  the saved merge waits behind it with the held commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (serviceHoldsTheIndex()) await waitForTheLockToGo(LIVE_GIT_LOCK_LOOK_AGAIN_BOUND);
//! ```

use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle;
use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::Watch;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::LIVE_GIT_LOCK_LOOK_AGAIN_BOUND;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::{
    holder_is_running,
    marker_of,
};
use std::path::Path;

/// What:
///  Wait a short second look while the commit service's own live hold on `index.lock`
///  is landing a held commit whose reference lock is gone,
///  before a saved merge is made again or installed.
/// Why:
///  The service lands the held commit as soon as its lock goes;
///  a saved merge made or installed before that names a head the branch has left,
///  and its install meets the files the held commit is still writing.
///  A lock that any other program holds,
///  or that stays after the second look,
///  is not waited for:
///  the saved merge waits behind it with the held commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (serviceHoldsTheIndex()) await waitForTheLockToGo(LIVE_GIT_LOCK_LOOK_AGAIN_BOUND);
/// ```
pub(crate) fn wait_for_a_held_commit_being_landed(
    context: &GitContext,
    git_dir: &Path,
) {
    let began: std::time::Instant = std::time::Instant::now();
    let (settled, _damaged) = held_commit_settle::all(context, git_dir, Clearing::Never);
    for (held, outcome) in &settled {
        let Settled::WaitsForLocks(standing) = outcome else {
            continue;
        };
        let index_lock: std::path::PathBuf = lock_path_of(held.index.as_path());
        let only_the_index: bool = standing.len() == 1 && standing[0] == index_lock;
        if !only_the_index {
            continue;
        }
        // Only the commit service's own live hold on the index is landing this commit; a foreign lock is never waited for.
        let service_holds: bool = matches!(
            marker_of(index_lock.as_path()),
            Some(marked) if holder_is_running(marked.holder.as_ref())
        );
        if !service_holds {
            continue;
        }
        let remaining: std::time::Duration =
            LIVE_GIT_LOCK_LOOK_AGAIN_BOUND.saturating_sub(began.elapsed());
        if remaining.is_zero() {
            return;
        }
        let watch: Option<Watch> = index_lock.parent().and_then(Watch::on);
        let name: &std::ffi::OsStr = index_lock.file_name().unwrap_or_default();
        match watch.as_ref() {
            Some(active) => {
                let _released: bool = active.wait(remaining, name);
            }
            None => std::thread::sleep(remaining),
        }
        return;
    }
}

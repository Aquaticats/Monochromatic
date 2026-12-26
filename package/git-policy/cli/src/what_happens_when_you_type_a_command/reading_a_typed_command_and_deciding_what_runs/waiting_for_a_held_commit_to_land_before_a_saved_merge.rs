//! What:
//!  Wait while a held commit whose reference lock is gone is being landed by another program,
//!  before a saved merge is made again or installed.
//! Why:
//!  The service lands the held commit as soon as its lock goes;
//!  a saved merge made or installed before that names a head the branch has left,
//!  and its install meets the files the held commit is still writing.
//!  A lock that still stands is not waited for:
//!  the saved merge waits behind it with the held commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! while (heldLandingInAnotherProcess()) await sleep(HELD_LOCK_POLL_FIRST);
//! ```

use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_settling::HELD_LOCK_POLL_FIRST;
use std::path::Path;

/// What:
///  Wait while a held commit whose reference lock is gone is being landed by another program,
///  before a saved merge is made again or installed.
/// Why:
///  The service lands the held commit as soon as the lock goes;
///  a saved merge made or installed before that names a head the branch has left,
///  and its install meets the files the held commit is still writing.
///  A lock that still stands is not waited for:
///  the saved merge waits behind it with the held commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (heldLandingInAnotherProcess()) await sleep(HELD_LOCK_POLL_FIRST);
/// ```
pub(crate) fn wait_for_a_held_commit_being_landed(
    context: &GitContext,
    git_dir: &Path,
) {
    let began: std::time::Instant = std::time::Instant::now();
    'waiting: loop {
        let (settled, _damaged) = held_commit_settle::all(context, git_dir, Clearing::Never);
        for (held, outcome) in &settled {
            if let Settled::WaitsForLocks(standing) = outcome {
                let index_lock: std::path::PathBuf = lock_path_of(held.index.as_path());
                let only_the_index: bool = standing.len() == 1 && standing[0] == index_lock;
                let reference_stands: bool = !only_the_index;
                if !reference_stands {
                    if began.elapsed() >= MERGE_LOCK_CEILING {
                        return;
                    }
                    std::thread::sleep(HELD_LOCK_POLL_FIRST);
                    continue 'waiting;
                }
            }
        }
        return;
    }
}

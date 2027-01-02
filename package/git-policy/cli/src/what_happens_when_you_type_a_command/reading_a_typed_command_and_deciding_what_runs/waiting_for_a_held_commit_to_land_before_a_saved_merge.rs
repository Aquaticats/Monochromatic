//! What:
//!  Wait while the commit service's own live hold on `index.lock`
//!  is landing a held commit whose reference lock is gone,
//!  before a saved merge is made again or installed,
//!  and settle that commit once the lock goes.
//! Why:
//!  The service lands the held commit as soon as its lock goes;
//!  a saved merge made or installed before that names a head the branch has left,
//!  and its install meets the files the held commit is still writing.
//!  A lock any other program holds is not waited for,
//!  and the wait ends at the merge ceiling:
//!  the saved merge then waits behind it with the held commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleWhileTheServiceHoldsTheIndex(MERGE_LOCK_CEILING);
//! ```

use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_waits_for_locks::settle_a_held_commit_while_the_service_holds_the_index;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// What:
///  Wait while the commit service's own live hold on `index.lock`
///  is landing a held commit whose reference lock is gone,
///  before a saved merge is made again or installed,
///  and settle that commit once the lock goes.
/// Why:
///  The service lands the held commit as soon as its lock goes;
///  a saved merge made or installed before that names a head the branch has left,
///  and its install meets the files the held commit is still writing.
///  A lock any other program holds is not waited for,
///  and the wait ends at the merge ceiling:
///  the saved merge then waits behind it with the held commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleWhileTheServiceHoldsTheIndex(MERGE_LOCK_CEILING);
/// ```
pub(crate) fn wait_for_a_held_commit_being_landed(
    context: &GitContext,
    git_dir: &Path,
) {
    settle_a_held_commit_while_the_service_holds_the_index(
        context,
        git_dir,
        crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_waits_for_locks::WhatTheWaitIsFor::TheServicesLanding,
    );
}

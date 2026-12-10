//! What:
//!  The one value the wrapper's forwarded removal path needs from this folder:
//!  the account's answer to a removal that a holder stopped.
//! Why:
//!  The answer lives in `cancelling_a_zfs_clone_removal`,
//!  and the forwarded command path lives in `worktree_copying`,
//!  which may not name that folder:
//!  the crate's layout allow list tolerates the uses it has today and may only
//!  shrink,
//!  so a new use by the forwarded path is a finding no line may record
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!  This folder is one the forwarded path already uses and one that may name
//!  the cancellation,
//!  so the value is handed over here and the removal order takes it as a seam
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam`).
//!  It decides nothing:
//!  the stop points and the reversal belong to the order and to the cancel
//!  folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cancelling = theRemovalsCancelling();
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_self_cancelling_answer::TheSelfCancellingAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheRemovalCancelling;

/// The one answer,
/// made once so a removal's stop points share the value.
static THE_ANSWER: TheSelfCancellingAnswer = TheSelfCancellingAnswer;

/// What:
///  The account's answer to a removal that a holder stopped.
/// Why:
///  The removal order asks it at each stop point it reaches,
///  and it owns every write that puts the clone back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cancelling = theRemovalsCancelling();
/// ```
pub fn the_removals_cancelling() -> &'static dyn TheRemovalCancelling {
    return &THE_ANSWER;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_removals_cancelling_tests.rs"]
mod tests;

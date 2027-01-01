//! What:
//!  The named fence answers the rung choice hands to the target-tree skip check.
//! Why:
//!  `skip_reason_for_the_target_tree` asks a named type rather than a capturing closure,
//!  and each fence answer carries only the fence it reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FirstWrittenChangeOfFence { first(changed) { return firstWrittenChange(this.fence, changed); } }
//! class FirstChangeOfTheCloneFence { first(changed) { return this.fence.firstChangeItCannotServe(changed); } }
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::CloneFence;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence;

/// What:
///  Answer the first changed path the beside-the-clone fence cannot serve.
/// Why:
///  `skip_reason_for_the_target_tree` asks a named type rather than a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FirstWrittenChangeOfFence { first(changed) { return firstWrittenChange(this.fence, changed); } }
/// ```
pub(super) struct FirstWrittenChangeOfFence<'fence> {
    pub(super) fence: &'fence Fence,
}

impl crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_target_tree_skip::TheFirstChangeNotServed for FirstWrittenChangeOfFence<'_> {
    fn first(&self, changed: &[Vec<u8>]) -> Option<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_change_a_rung_cannot_serve::ChangeNotServed> {
        return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::first_written_change(self.fence, changed);
    }
}

/// What:
///  Answer the first changed path the chosen clone fence cannot serve.
/// Why:
///  `skip_reason_for_the_target_tree` asks a named type rather than a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FirstChangeOfTheCloneFence { first(changed) { return firstChange(this.fence, changed); } }
/// ```
pub(super) struct FirstChangeOfTheCloneFence<'fence> {
    pub(super) fence: &'fence CloneFence,
}

impl crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_target_tree_skip::TheFirstChangeNotServed for FirstChangeOfTheCloneFence<'_> {
    fn first(&self, changed: &[Vec<u8>]) -> Option<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_change_a_rung_cannot_serve::ChangeNotServed> {
        return match self.fence {
            CloneFence::Beside(read) => read.first_change_it_cannot_serve(changed),
            #[cfg(feature = "measurement-routes")]
            CloneFence::BeforeTheClone(decided) => {
                crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::first_written_change(
                    decided, changed,
                )
            }
        };
    }
}

//! What:
//!  The cheap-worktree ladder around one `git worktree add`:
//! what runs before real Git and after it,
//! on Linux;
//! on other
//!  systems the ladder does nothing and Git's own checkout stands.
//! Why:
//!  `doc/planning/cli-git-btrfs-worktree.md` designs the ladder and measures it:
//! a snapshot of a clean subvolume
//!  worktree,
//! then clones of its tracked files,
//! then Git's own checkout.
//! The lifecycle of the copy
//!  (`worktree_copy.rs`) calls this one module,
//! so the rungs stay out of its settlement and recovery code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ladder = beginLadder(plan, context, identity);
//! const git = await runGit(ladder.firstStep());
//! const { git: status, carried } = await ladder.finish(git, ...);
//! ```

/// What:
///  The ladder on a system without btrfs subvolumes and snapshots:
/// nothing is prepared and nothing is settled.
/// Why:
///   Git's own checkout stands there,
/// and the lifecycle calls the same four names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ladder = beginLadder(plan, context, identity); // does nothing
/// ```
#[cfg(not(target_os = "linux"))]
mod other {
    use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
    use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
        GitRunner,
        GitStatus,
        GitStep,
    };
    use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
    use std::io::Write;
    use std::path::PathBuf;

    /// The ladder that does nothing.
    pub struct Ladder;

    /// What the ladder tells the lifecycle after Git.
    pub struct LadderResult {
        /// Git's status for the person.
        pub git: GitStatus,
        /// The destination that received the source's ignored state with the snapshot.
        pub carried: Option<PathBuf>,
        /// The object that destination names now,
        /// when a rung put its own there.
        pub placed: Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId>,
    }

    /// Prepare nothing.
    pub fn begin_ladder(
        _plan: Option<&AddPlan>,
        _context: &GitContext,
        _identity: &WorktreeIdentity,
    ) -> Ladder {
        return Ladder;
    }

    /// Prepare nothing,
    /// and leave the caller's record to the copy.
    pub fn begin_ladder_holding(
        _plan: Option<&AddPlan>,
        _held: &mut Option<StageClaim>,
        _context: &GitContext,
        _identity: &WorktreeIdentity,
    ) -> Ladder {
        return Ladder;
    }

    impl Ladder {
        /// No destination was made before real Git on this system,
        /// so the lifecycle reserves its own.
        pub fn destination_identity(
            &self
        ) -> Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId>{
            return None;
        }

        /// The person's arguments.
        pub fn first_step(&self) -> GitStep<'static> {
            return GitStep::Person;
        }

        /// Settle nothing.
        pub fn finish(
            self,
            git: GitStatus,
            __run_git: &mut dyn GitRunner,
            _context: &GitContext,
            _out: &mut dyn Write,
        ) -> LadderResult {
            return LadderResult {
                git,
                carried: None,
                placed: None,
                claim: None,
            };
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub use other::{
    Ladder,
    LadderResult,
    begin_ladder,
    begin_ladder_holding,
};

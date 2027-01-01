//! What:
//!  Git's own reading of the files at a worktree a removal would destroy,
//!  as the one seam a host control answers without a person's files.
//! Why:
//!  Git's removal runs its cleanliness proof only while the command carries no force,
//!  and it refuses a worktree that holds a change with "use --force to delete it"
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`).
//!  The proof it runs is `git status --porcelain --ignore-submodules=none` at the worktree and nothing else
//!  (`check_clean_worktree`,
//!  `builtin/worktree.c:1372` to `:1407` at Git `v2.56.1`),
//!  so a staged change,
//!  a staged deletion,
//!  a modified file,
//!  an untracked file
//!  and a populated submodule each refuse it.
//!  Measured on 2026-11-28 with Git 2.56.1 on this host:
//!  each of the four the arms use ends `fatal: '<path>' contains modified or untracked files, use
//!  --force to delete it` at exit `128`,
//!  and `builtin/worktree.c` reads the same way from `v2.35.0` to `v2.56.1`.
//!  This route answers a bound slot before Git runs,
//!  so the same reading has to be made here or a removal would destroy files Git would have kept.
//!  The coordinator's pick of 2026-11-28,
//!  with the owner's veto open,
//!  is Git's own gradation:
//!  no force refuses and names `--force`,
//!  one force passes,
//!  two pass everything.
//!  The proof itself is the crate's own
//!  (`worktree_clean_a_removals_proof::check_clean_for_a_removal_by_content_counting`),
//!  so this file adds a name and no second cleanliness rule.
//!  That proof reads through the four marks and heads Git's own removal deletes without a force
//!  (`SPEC.md`,
//!  "Which states a removal passes without a force"),
//!  so a slot holding a bisect,
//!  a rebase stopped on a clean tree,
//!  an unborn `HEAD` or a `HEAD` in a reftable store is removed without one
//!  where its files are clean.
//!  Which index a command at a slot writes is the registration's:
//!  a real add exchanges the clone's copied Git administration for the saved
//!  pointer (`making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange`),
//!  so `<slot>/.git` is a file naming `<common>/worktrees/<slot>` and
//!  `git -C <slot> add` writes that registration's index,
//!  the one this reading reads (issue 6674).
//!  A fixture that leaves the copied administration at the slot has two indexes
//!  and reads this one as untouched,
//!  so its words about a staged change describe the copy and not Git's rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const clean = liveCleanliness.theSlotIsClean({ slot, registration, commonDir }); // throws the reason
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::{
    TheWorktreeToProve,
    check_clean_for_a_removal_by_content_counting,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal;
use std::path::Path;

/// What:
///  The three places one cleanliness reading needs.
/// Why:
///  A removal knows the worktree it would delete,
///  the registration whose index and `HEAD` the tracked proof reads,
///  and the repository both belong to,
///  and no caller may pass one where another belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotToCheck = { slot; registration; commonDir };
/// ```
pub struct TheSlotToCheck<'a> {
    /// The worktree the command names.
    pub slot: &'a Path,
    /// The registration directory Git keeps for it.
    pub registration: &'a Path,
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
}

/// What:
///  Whether the worktree at one slot holds changes Git would refuse to delete.
/// Why:
///  A host control may not read a person's files,
///  and a release answers with the crate's own proof,
///  so the decision above the seam is the same code in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheSlotsCleanliness { theSlotIsClean(places): void; }
/// ```
pub trait TheSlotsCleanliness {
    /// The refusal the proof answered:
    /// the kind of state that stopped it and its own words for what it found.
    ///
    /// # Errors
    /// The first state the proof found,
    /// as the crate's cleanliness reading names it.
    fn the_slot_is_clean(
        &self,
        places: &TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal>;

    /// What:
    ///  How this reading starts Git,
    ///  or nothing when it reads no Git worktree.
    /// Why:
    ///  The check under a wait asks what Git work the removal would destroy,
    ///  and the live cleanliness reading already carries the command's Git context.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gitContext(): GitContext | undefined
    /// ```
    fn git_context(&self) -> Option<&GitContext> {
        return None;
    }
}

/// What:
///  The release answer:
///  the crate's own cleanliness proof that settles an entry its stat data cannot vouch for by reading the file,
///  run through this process's Git.
/// Why:
///  The proof reads the index in process and asks Git one question about untracked files,
///  so it needs the real Git's path and the overlay a forwarded command carries,
///  and nothing else of the command.
///  The content-settling form is the one Git's own removal meets:
///  a worktree `git worktree add` has just written holds entries as new as the index,
///  and Git hashes those before it decides,
///  so a proof that refused them would refuse every fresh clone a person removes at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cleanliness = new TheLiveCleanliness(context);
/// ```
pub struct TheLiveCleanliness<'a> {
    /// The Git the proof starts for its untracked scan.
    pub context: &'a GitContext,
}

impl TheSlotsCleanliness for TheLiveCleanliness<'_> {
    fn git_context(&self) -> Option<&GitContext> {
        return Some(self.context);
    }

    fn the_slot_is_clean(
        &self,
        places: &TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        return match check_clean_for_a_removal_by_content_counting(
            self.context,
            &TheWorktreeToProve {
                root: places.slot,
                git_dir: places.registration,
                common_dir: places.common_dir,
            },
            // This route answers before Git runs, so nobody would prove what a bound left unread.
            None,
        ) {
            Ok(_files_read) => Ok(()),
            Err(refusal) => Err(refusal),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_slots_cleanliness_tests.rs"]
mod tests;

//! What:
//!  Whether a registered worktree is an add that was cut off before its index was written,
//!  and the reason a guard keeps it when only part of that state holds.
//! Why:
//!  Git's own removal compares the tree of `HEAD` with the index,
//!  so a worktree whose add was cut off before its checkout has no index and Git refuses it as if every tracked file
//!  were deleted (issue 7002).
//!  The exact state that may go is narrow:
//!  the registration holds no index,
//!  the folder holds nothing but its own plain `.git` file,
//!  no add is still at work on it,
//!  and no operation is recorded in its own Git directory.
//!  A file beside its pointer,
//!  a live add claim,
//!  or a recorded operation such as a merge or a rebase is answered as a refusal that keeps the folder,
//!  so each guard names what it found.
//!  It is its own file because `worktree_removal_hidden_edits.rs` is at the crate's code-line limit,
//!  and because this question decides whether the removal route serves the worktree at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cutOff = theWorktreeIsAnAddCutOffBeforeItsIndex(worktree, admin, commonDir); // true | false; throws the reason a guard keeps it
//! ```

// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_hidden_edits::hidden_edits_of_an_index_that_is_absent;`
//           imports the reading of the folder and the add claims of a worktree whose index is absent.
// Why:      The folder that holds only its own plain `.git` file and the liveness of a ZFS clone slot claim or an
//           ordinary add claim are answered there, and this question must read them the same way the hidden-edits
//           question does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hiddenEditsOfAnIndexThatIsAbsent } from './worktree_removal_hidden_edits';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_hidden_edits::hidden_edits_of_an_index_that_is_absent;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::operation_in_progress;`
//           imports the reading of the marks an unfinished merge, rebase, cherry-pick, revert, sequence or held index
//           lock leaves in a worktree's own Git directory.
// Why:      A merge or a rebase recorded in the registration must keep the worktree, and the names of those marks are
//           Git's own and are read in one place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { operationInProgress } from '../worktree_clean_state';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::operation_in_progress;
// What:     `use std::path::Path;` imports the borrowed path type.
// Why:      The worktree, its registration and the common Git directory are lent to this question, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  Whether this registered worktree is an add cut off before its index was written,
///  or the sentence naming the guard that keeps it.
/// Why:
///  `Ok(false)` is every other state,
///  including a worktree that already has an index and one whose folder is gone,
///  so the removal keeps its ordinary route for those.
///  `Err` is a state a guard keeps:
///  an unreadable index or folder,
///  a file beside the pointer or a live add claim,
///  or an unfinished operation recorded in the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cutOff = theWorktreeIsAnAddCutOffBeforeItsIndex(worktree, admin, commonDir); // boolean
/// ```
pub(crate) fn the_worktree_is_an_add_cut_off_before_its_index(
    worktree: &Path,
    admin: &Path,
    common_dir: &Path,
) -> Result<bool, String> {
    match std::fs::symlink_metadata(admin.join("index").as_path()) {
        Ok(_present) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "the index of {} cannot be examined ({error}), so nothing is removed",
                worktree.display()
            ));
        }
    }
    match std::fs::symlink_metadata(worktree) {
        Ok(_folder) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!(
                "the folder {} cannot be examined ({error}), so nothing is removed",
                worktree.display()
            ));
        }
    }
    hidden_edits_of_an_index_that_is_absent(worktree, common_dir)?;
    if let Some(marker) = operation_in_progress(admin, false) {
        return Err(format!(
            "a {marker} stands in {}, so an operation there is unfinished and the worktree is kept",
            admin.display()
        ));
    }
    return Ok(true);
}

/// Controls of the cut-off gate stay out of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_removal_cut_off_add_gate_tests.rs"]
mod tests;

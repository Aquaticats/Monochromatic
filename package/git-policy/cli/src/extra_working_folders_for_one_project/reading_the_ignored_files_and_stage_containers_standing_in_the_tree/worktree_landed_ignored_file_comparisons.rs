//! What:
//!  The comparison the landed sweep asks of a worktree's copied files:
//!  a remembered answer while both files keep their identity,
//!  and a fresh read for a removal.
//! Why:
//!  Reading both files is what a repeated round must avoid,
//!  and the removal must never trust an answer it did not read this time.
//!  The memory itself is in `worktree_landed_ignored_file_memory.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const remembered = new RememberedComparisons(memory, worktree, opener);
//! const equal = remembered.sameBytes(left, right);
//! const fresh = freshComparisons(opener);
//! ```

use super::worktree_landed_ignored_file_memory::FileIdentity;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::{
    ComparesRegularFileBytes,
    OpensRegularFiles,
    OpenRegularFilesComparer,
    regular_file_bytes_equal_with,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use std::cell::Cell;
use std::path::Path;
/// Re-export the memory types a caller reaches through this module's name.
/// What:
///  The memory,
/// its file identity,
/// and the control's identity reading.
/// Why:
///  The sweep imports the memory and the comparison from one module,
///  and a control does the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ComparisonMemory, FileIdentity, identity_of_path, identity_reads } from './worktree_landed_ignored_file_memory';
/// ```
pub(crate) use super::worktree_landed_ignored_file_memory::{
    ComparisonMemory,
    identity_of_path,
};
#[cfg(test)]
pub(crate) use super::worktree_landed_ignored_file_memory::{
    IdentityPin,
    identity_reads,
};

/// What:
///  The comparison the landed sweep asks of a worktree's copied files:
///  a remembered answer while both files keep their identity,
///  and a full read otherwise.
///  It records whether any answer came from the memory,
///  so the removal look knows it must ask again without it.
/// Why:
///  Reading both files is what a repeated round must avoid,
///  and the removal must never trust an answer it did not read this time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RememberedComparisons implements ComparesRegularFileBytes { sameBytes(a, b) { const known = memory.lookup(...); if (known !== undefined) { used = true; return known; } const same = read(a, b); memory.remember(...); return same; } }
/// ```
pub(crate) struct RememberedComparisons<'a> {
    /// The memory the comparison reads and writes.
    memory: &'a ComparisonMemory,
    /// The worktree whose entries these files belong to.
    worktree_root: &'a Path,
    /// The opener that reads a file pair not remembered.
    opener: &'a dyn OpensRegularFiles,
    /// Whether any answer came from the memory.
    used_remembered: Cell<bool>,
}

impl<'a> RememberedComparisons<'a> {
    /// What:
    ///  A comparison for one worktree over one memory and one opener.
    /// Why:
    ///  The sweep creates one for each look,
    ///  and a control creates one to count the opens.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RememberedComparisons(memory, worktreeRoot, opener)
    /// ```
    pub(crate) fn new(
        memory: &'a ComparisonMemory,
        worktree_root: &'a Path,
        opener: &'a dyn OpensRegularFiles,
    ) -> RememberedComparisons<'a> {
        return RememberedComparisons {
            memory,
            worktree_root,
            opener,
            used_remembered: Cell::new(false),
        };
    }

    /// What:
    ///  Whether at least one comparison of this look was answered from the memory.
    /// Why:
    ///  A removal look whose file answer was empty must read again when it trusted any remembered answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comparisons.usedRemembered()
    /// ```
    pub(crate) fn used_remembered(&self) -> bool {
        return self.used_remembered.get();
    }
}

impl ComparesRegularFileBytes for RememberedComparisons<'_> {
    fn same_bytes(
        &self,
        left: &Path,
        right: &Path,
    ) -> Result<bool, WorktreeCopyError> {
        let before_left: Option<FileIdentity> = identity_of_path(left);
        let before_right: Option<FileIdentity> = identity_of_path(right);
        if let (Some(left_identity), Some(right_identity)) = (before_left, before_right)
            && let Some(same) = self.memory.lookup(
                self.worktree_root,
                left,
                right,
                left_identity,
                right_identity,
            )
        {
            self.used_remembered.set(true);
            return Ok(same);
        }
        let same: bool = regular_file_bytes_equal_with(left, right, self.opener)?;
        let after_left: Option<FileIdentity> = identity_of_path(left);
        let after_right: Option<FileIdentity> = identity_of_path(right);
        if let (Some(left_identity), Some(right_identity)) = (before_left, before_right)
            && before_left == after_left
            && before_right == after_right
        {
            self.memory.remember(
                self.worktree_root,
                left,
                right,
                left_identity,
                right_identity,
                same,
            );
        } else {
            self.memory.forget_pair(self.worktree_root, left, right);
        }
        return Ok(same);
    }
}

/// What:
///  The comparison a removal look makes:
///  both files are read every time,
///  never the memory.
/// Why:
///  A remembered answer never decides that a worktree may be removed,
///  because a file changed after it was remembered could be deleted with the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fresh = new OpenRegularFilesComparer(controls.opener);
/// ```
pub(crate) fn fresh_comparisons(opener: &dyn OpensRegularFiles) -> OpenRegularFilesComparer<'_> {
    return OpenRegularFilesComparer {
        opener,
    };
}

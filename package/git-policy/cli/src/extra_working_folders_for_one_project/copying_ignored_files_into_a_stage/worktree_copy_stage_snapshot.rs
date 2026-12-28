//! What:
//!  The validated private snapshot of one source,
//!  ready to install.
//! Why:
//!  The stage fills it and the journal writes it down before the installation begins,
//!  so the shape a staged copy is handed to the installation and to the journal lives below both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type StagedWorktreeSnapshot = { entries; selectedRoots; sourceRoot; stageContainer; stageRoot };
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    EntryKind,
    WorktreeCopyEntry,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::filesystem_path;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The validated private snapshot of one source,
/// ready to install.
/// Why:
///   Installation needs the entries it will create,
/// the roots they came from and the stage to copy from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedWorktreeSnapshot = { entries; selectedRoots; sourceRoot; stageContainer; stageRoot };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedSnapshot {
    /// Parent-first manifest that was staged and verified.
    pub entries: Vec<WorktreeCopyEntry>,
    /// Git-selected ignored roots that the manifest walked.
    pub selected_roots: Vec<Vec<u8>>,
    /// Canonical source worktree.
    pub source_root: PathBuf,
    /// Private container holding the payload;
    /// removed after installation.
    pub stage_container: PathBuf,
    /// Payload root mirroring the source's repository paths.
    pub stage_root: PathBuf,
    /// Repository paths the user could not read,
    /// left out of the stage;
    ///  empty for a stage rebuilt from a journal.
    pub unreadable: Vec<Vec<u8>>,
    /// Repository paths no worktree can hold (sockets,
    /// named pipes and device nodes),
    /// left out of the stage;
    ///  empty for a stage rebuilt from a journal.
    pub uncopiable: Vec<Vec<u8>>,
    /// Repository paths that kept changing under the copy and were left in their source;
    ///  empty for a stage rebuilt from a journal.
    pub unsettled: Vec<Vec<u8>>,
    /// Repository paths that stand on a file system other than the source checkout's own,
    /// such as the mount point of another dataset inside it,
    /// left out of the stage;
    ///  empty for a stage rebuilt from a journal.
    pub(crate) other_file_system: Vec<Vec<u8>>,
    /// Repository paths the walk left out because this machine's mount table could not be read,
    /// so it could not tell whether they stand on another file system;
    ///  empty for a stage rebuilt from a journal.
    pub(crate) mount_table_unreadable: Vec<Vec<u8>>,
}

/// What:
///  The number of regular files and bytes a staged manifest holds.
/// Why:
///   A slow add's timing record explains itself with the size of what copyIgnored copied.
pub(crate) fn staged_files_and_bytes(
    stage_root: &Path,
    entries: &[WorktreeCopyEntry],
) -> Result<(u64, u64), WorktreeCopyError> {
    let mut copied_files: u64 = 0;
    let mut copied_bytes: u64 = 0;
    for entry in entries {
        if entry.kind != EntryKind::File {
            continue;
        }
        let staged_path: PathBuf = filesystem_path(stage_root, entry.relative_path.as_slice())?;
        if let Ok(metadata) = std::fs::symlink_metadata(staged_path.as_path()) {
            copied_files += 1;
            copied_bytes += metadata.len();
        }
    }
    return Ok((copied_files, copied_bytes));
}

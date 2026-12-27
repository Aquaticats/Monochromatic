//! What:
//!  Whether a journal's private stage and payload still exist,
//!  and the check that proves they are private directories.
//! Why:
//!  Installation reads the payload,
//!  so a missing payload ends recovery with a notice instead,
//!  and a planted or replaced stage must never be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type StagePresence = 'stage-intact' | 'stage-missing';
//! async function validateJournalStage(record): Promise<StagePresence>;
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::PendingJournal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_private_path::{
    Role,
    assert_private_path,
};
use std::path::Path;

/// What:
///  Whether a journal's private stage and payload still exist.
/// Why:
///   Installation reads the payload,
/// so a missing payload ends recovery with a notice instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagePresence = 'stage-intact' | 'stage-missing';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StagePresence {
    /// The container and payload exist and are private.
    Intact,
    /// The container or payload is gone.
    Missing,
}

/// What:
///  Checks that a journal's stage container and payload are private directories,
/// or that they are gone.
/// Why:
///   Installation copies from the payload,
/// so a planted or replaced stage must never be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function validateJournalStage(record): Promise<StagePresence>;
/// ```
pub fn validate_stage(pending: &PendingJournal) -> Result<StagePresence, WorktreeCopyError> {
    let container: &Path = pending.journal.stage_container.as_path();
    let payload: &Path = pending.journal.stage_root.as_path();
    // `match` on the no-follow lookup: an absent path is reported as missing, and any other failure names the destination.
    for path in [&container, &payload] {
        match std::fs::symlink_metadata(path) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(StagePresence::Missing);
            }
            Err(error) => {
                let message: String = format!(
                    "monochromatic-git-policy-cli: could not validate worktree-copy recovery state for {}.",
                    quote(pending.journal.destination_root.to_string_lossy().as_ref())
                );
                return Err(failure_with_cause(message.as_str(), Some(&error)));
            }
        }
        assert_private_path(path, Role::PrivateStage)?;
    }
    return Ok(StagePresence::Intact);
}

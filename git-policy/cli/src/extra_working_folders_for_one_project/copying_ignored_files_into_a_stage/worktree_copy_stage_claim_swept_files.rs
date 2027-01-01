//! What:
//!  The two sweeps of the journal root that remove files rather than stages:
//! the temporaries dead writers left,
//! and the records of stage objects that no claim names.
//! Why:
//!  Both read a listing of the private journal root and remove only names a live writer never holds,
//! and both answer whether they removed anything,
//! because the sweep that runs them flushes the directory only when one of them changed it.
//! They live beside the reaping because that file was over the line limit before this change
//! (`worktree_copy_stage_claim_reaping.rs`,
//! which re-exports both).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const temporaries = await removeDeadTemporaries(root, verdicts);
//! const records = await removeRecordsNothingClaims(root);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_file_and_say;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_owner_verdicts::StageVerdicts;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_made_object::MADE_SUFFIX;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_maker_record::MAKER_SUFFIX;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Removes the temporaries that dead writers left in the journal root.
/// Why:
///   A write cut off before its rename leaves a file nothing else names.
/// The writer is in the file's name,
/// so the sweep
///  removes only what a dead process left and can never delete a temporary a live writer is about to rename.
///
/// The answer says whether anything was removed,
/// so the caller flushes the directory only when one was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of await readdir(root)) if (name.endsWith('.tmp') && ownerIsDead(writerOf(name))) await rm(join(root, name), { force: true });
/// ```
pub fn remove_dead_temporaries(
    root: &Path,
    verdicts: &StageVerdicts,
) -> Result<bool, WorktreeCopyError> {
    let mut removed: bool = false;
    for name in verdicts.dead_temporary_names() {
        removed |= remove_file_and_say(root.join(name).as_path())?;
    }
    return Ok(removed);
}

/// What:
///  Removes every record of a stage's object,
/// and every record of the process that made one,
/// that no claim beside it names.
/// Why:
///   A claim is released with its records,
/// but a kill between the two removals leaves them,
/// and so does a claim another command reaped;
/// a record nothing claims proves nothing about any folder and no later command reads it,
/// so it would stay for ever.
/// The sweep names only records,
/// leaves every other file of the journal root alone,
/// and a file a live writer is renaming is never touched,
/// because a write publishes its record with one rename and no temporary of that name is listed.
///
/// The answer says whether anything was removed,
/// so the caller flushes the directory only when one was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of list(root).filter((name) => name.endsWith(MADE_SUFFIX) || name.endsWith(MAKER_SUFFIX))) if (!exists(claimOf(name))) await rm(join(root, name));
/// ```
pub(crate) fn remove_records_nothing_claims(root: &Path) -> Result<bool, WorktreeCopyError> {
    // `match` treats an absent root as holding no records, and every other failure as fatal.
    let listing = match std::fs::read_dir(root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(raw_failure(&error)),
    };
    let mut unclaimed: Vec<PathBuf> = Vec::new();
    for listed in listing {
        let path: PathBuf = listed.map_err(raw_failure_of)?.path();
        let name: String = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let Some(identifier) = (match name.strip_suffix(MADE_SUFFIX) {
            Some(identifier) => Some(identifier),
            None => name.strip_suffix(MAKER_SUFFIX),
        }) else {
            continue;
        };
        // A claim is absent only when the filesystem says it is not there: a lookup this account may not make proves
        // nothing about the claim, and a record that protects one is never removed on a failure.
        match std::fs::symlink_metadata(root.join(format!("{identifier}.stage"))) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => unclaimed.push(path),
            Ok(_) => {}
            Err(_unreadable) => {}
        }
    }
    let mut removed: bool = false;
    for path in unclaimed {
        removed |= remove_file_and_say(path.as_path())?;
    }
    return Ok(removed);
}

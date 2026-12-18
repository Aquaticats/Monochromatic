//! What:
//!  Where the worktree one record names stands now,
//!  and which records still describe a worktree that is there.
//! Why:
//!   `git worktree move` renames the worktree's directory and keeps its object,
//!  so the path a record wrote names nothing from then on while the worktree still stands;
//!  the identity the record captured is the proof that names it either way,
//!  and the path it stands at now is the one every line and command about it must name.
//!   A record whose object stands nowhere describes a worktree that is gone or was replaced,
//!  and one whose registration cannot be read describes a worktree nobody has proven gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = await standingRecordOf(commonDir, destination); // undefined when no record describes it
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::{
    read_unfilled,
    unfilled_names,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::UnfilledCopy;
use std::path::Path;
use std::path::PathBuf;

/// What:
///  One record still standing,
/// with the file it was read from.
/// Why:
///   A caller that judges the owner's liveness needs the record's own file,
/// and the worktree it names is what a caller asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandingRecord = { path: string; destination: string; identity: ObjectId; owner?: string };
/// ```
pub struct StandingRecord {
    /// The file the record was read from.
    pub path: PathBuf,
    /// The worktree the copy did not fill,
    /// at the path it stands at now.
    pub destination: PathBuf,
    /// The object the record captured,
    /// which is the worktree's identity wherever Git has moved it.
    pub identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    /// The owner token the record names,
    /// when it names one.
    pub owner: Option<String>,
}

/// What:
///  Where the worktree a record names stands,
///  or why that cannot be told.
/// Why:
///   `git worktree move` renames the worktree's directory and keeps its object,
/// so the recorded path names nothing from then on while the worktree still stands;
/// the identity the record captured is the proof that names it either way,
/// and the path it stands at now is the one every line and command about it must name.
///   A record whose object stands nowhere describes a worktree that is gone or was replaced,
/// and one whose registration cannot be read describes a worktree nobody has proven gone,
/// so the answer that proves nothing is kept apart from the answer that proves absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Standing = { path: string } | 'nowhere' | 'unproven';
/// ```
pub(crate) enum Standing {
    /// The worktree stands at this path.
    At(PathBuf),
    /// The worktree is gone or was replaced.
    Nowhere,
    /// A registration that could name the worktree cannot be read,
    /// so where it stands is unknown.
    Unproven,
}

/// What:
///  Where the worktree a record names stands now:
///  the path the record wrote while the object it recorded is there,
///  else the root of the registration of this repository that is that object.
/// Why:
///   `git worktree move` renames the worktree's directory and keeps its object,
/// so the recorded path names nothing from then on while the worktree still stands;
/// the identity the record captured is the proof that names it either way,
/// and the path it stands at now is the one every line and command about it must name.
///   A record whose object stands nowhere describes a worktree that is gone or was replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingAt = (commonDir, copy) => identityAt(copy.destination) === copy.destinationIdentity ? { path: copy.destination } : registeredObject(commonDir, copy.destinationIdentity);
/// ```
pub(crate) fn standing_at(
    common_dir: &Path,
    copy: &UnfilledCopy,
) -> Standing {
    // The recorded path answers for every worktree that was never moved, so no registration is read then.
    if crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
        copy.destination.as_path(),
    ) == Some(copy.destination_identity)
    {
        return Standing::At(copy.destination.clone());
    }
    return match crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::registered_object(
        common_dir,
        copy.destination_identity,
    ) {
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::RegisteredObject::Root(
            root,
        ) => Standing::At(root),
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::RegisteredObject::None => {
            Standing::Nowhere
        }
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::RegisteredObject::Unknown => {
            Standing::Unproven
        }
    };
}

/// What:
///  Every record of one worktree a copy ended in,
///  while the worktree it names still stands,
///  whichever path it stands at now,
///  in record-name order.
/// Why:
///   One worktree can hold several records,
/// and a record's name begins with a random identifier,
/// so the name that sorts first says nothing about which copy wrote it,
/// and whether a copy still runs in that worktree is a question about every record of it,
/// not about the first one a directory lists.
///   A record whose worktree is gone or was replaced describes nothing that stands,
/// so it holds no copy back and its own command settles it;
/// the object the record captured is what the caller's worktree is compared with,
/// so the worktree Git moved is the one the record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = standingRecords(commonDir).filter(
///   (record) => record.identity === identityAt(destination),
/// );
/// ```
pub(crate) fn standing_records_of(
    common_dir: &Path,
    destination: &Path,
) -> Result<Vec<StandingRecord>, WorktreeCopyError> {
    // What: the worktree's own identity, which is what every record of it captured.
    // Why: a worktree removed and made again at the same path is another object,
    // so the path alone cannot match it.
    let Some(asked) =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination)
    else {
        return Ok(Vec::new());
    };
    // What: every standing record of that object, in record-name order.
    // Why: the caller's answer is taken over all of them, so none may be dropped here.
    let mut found: Vec<StandingRecord> = Vec::new();
    for record in standing_records(common_dir)? {
        if record.identity == asked {
            found.push(record);
        }
    }
    return Ok(found);
}

/// What:
///  Every record whose worktree is still the object it names.
/// Why:
///   The proof is the one every reader of these records takes:
/// the object the record captured is the object of the worktree that stands,
/// at the path the record wrote or at the path a registration of this repository gives it,
/// so a record of a worktree that was removed or replaced describes nothing that stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of unfilledNames(root)) { const copy = await readUnfilled(root/name); if (copy && standingAt(commonDir, copy)) yield copy }
/// ```
fn standing_records(common_dir: &Path) -> Result<Vec<StandingRecord>, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    let mut standing: Vec<StandingRecord> = Vec::new();
    for name in unfilled_names(root.as_path())? {
        let path: PathBuf = root.join(name.as_str());
        let Some(copy) = read_unfilled(path.as_path())? else {
            continue;
        };
        // Only a worktree that is still the object the record captured is one it describes: one that was removed or
        // replaced settles the record instead, and one Git moved is still described, at the path it stands at now.
        // A record nobody has proven either way is not one this caller can hold a copy back with, and it is not settled.
        let Some(destination) = (match standing_at(common_dir, &copy) {
            Standing::At(destination) => Some(destination),
            Standing::Nowhere | Standing::Unproven => None,
        }) else {
            continue;
        };
        standing.push(StandingRecord {
            path,
            destination,
            identity: copy.destination_identity,
            owner: copy.owner,
        });
    }
    return Ok(standing);
}

//! What:
//!  The evidence a command records before it makes a snapshot:
//! the source subvolume the snapshot is taken from,
//! and the last transaction a snapshot made before the journal write could have used.
//! Why:
//!  An object's identity cannot be read before the object exists,
//! so a kill between the creation of a snapshot and the record of its identity
//!  leaves a record that names no object.
//! A btrfs subvolume root is the shape that creation makes,
//! and it is the shape a snapshot another party took
//!  before this record has too,
//! with every entry below the recorded instant and none of the wrapper's own,
//! so the shape alone let a reaping delete a person's
//!  snapshot and the only copy of a file it held.
//! The filesystem writes two facts of its own into every subvolume,
//! which no other party can forge at will:
//!  the subvolume it is a snapshot of,
//! and the transaction that created it.
//! The binding write before the snapshot can be durable through the Btrfs log while the
//! journal subvolume still advertises an older tree generation.
//! A snapshot commits its creation transaction.
//! Consequently a snapshot already created before that write must precede the write's
//! change transaction,
//! while our own snapshot can commit in that very transaction.
//! Keep the committed tree generation as a second lower bound if it has caught up.
//! These bounds apply to one Btrfs filesystem.
//! A linked worktree can have a Git directory
//! and journal on a separate filesystem with independent transaction numbers.
//! Another party can still take a snapshot after our observation and move it onto this name.
//! This check proves parentage and order,
//! never who made it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const origin = originOfTheSource(sourceRoot, commonDir); // { filesystem, parent, after } | undefined
//! proveCreatedAfterTheRecord(container, origin); // ok, or the reason a person reads
//! ```

#[cfg(target_os = "linux")]
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::SubvolumeInfo;
use std::path::Path;

/// What:
///  The source a snapshot is about to be taken from,
/// and the transaction after which it must have been created to be this command's.
/// Why:
///   The record holds it before the object exists,
/// so a later command compares what the filesystem wrote with what this command knew before it wrote anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotOrigin = { filesystem: Uint8Array; parent: Uint8Array /* 16 bytes of UUID */; after: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotOrigin {
    /// Btrfs filesystem shared by the source and journal when the binding was made.
    pub(crate) filesystem: [u8; 16],
    /// The UUID of the source subvolume the snapshot is taken from.
    pub parent: [u8; 16],
    /// A snapshot already present before the binding write was created no later than this.
    pub after: u64,
}

/// What:
///  The transaction bound supplied by a journal that shares the source's filesystem.
/// Why:
///  Ordering on a different filesystem says nothing about this source's snapshots.
///  Withhold proof if either filesystem ID is absent or the journal has no change to date.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (empty(source.filesystem) || !equal(source.filesystem, journal.filesystem)) return undefined;
/// if (!change) return undefined;
/// return { filesystem: source.filesystem, parent: source.uuid, after: max(journal.generation, change - 1n) };
/// ```
#[cfg(target_os = "linux")]
fn origin_on_one_filesystem(
    source: &SubvolumeInfo,
    journal: &SubvolumeInfo,
    change: u64,
) -> Option<SnapshotOrigin> {
    if source.filesystem == [0; 16] || source.filesystem != journal.filesystem {
        return None;
    }
    return Some(SnapshotOrigin {
        filesystem: source.filesystem,
        parent: source.uuid,
        after: journal.generation.max(change.checked_sub(1)?),
    });
}

/// What:
///  What the filesystem says about the source and the journal's directory,
/// or nothing where it cannot be read.
/// Why:
///   A source that is no btrfs subvolume cannot be snapshotted,
/// and a journal directory that cannot be read answers no transaction;
/// the record then names no origin,
/// and a folder a kill leaves is
///  reported instead of removed,
/// which is the safe direction.
/// A source that is itself a nested subvolume reads like any other:
/// the request answers 1 for it,
/// or 0 when its backref search ends at a leaf boundary,
/// and either answer fills the record this reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journal = subvolumeInfo(journalRoot(commonDir));
/// return originOnOneFilesystem(subvolumeInfo(sourceRoot), journal, journal.transidAtChange);
/// ```
#[cfg(target_os = "linux")]
pub fn origin_of_the_source(
    source_root: &Path,
    common_dir: &Path,
) -> Option<SnapshotOrigin> {
    let source: SubvolumeInfo =
        crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info(source_root).ok()?;
    let (journal, change) =
        crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info_and_change(
            crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common_dir).as_path(),
        )
        .ok()?;
    return origin_on_one_filesystem(&source, &journal, change);
}

/// `origin_of_the_source` where btrfs ioctls are not built.
#[cfg(not(target_os = "linux"))]
pub fn origin_of_the_source(
    _source_root: &Path,
    _common_dir: &Path,
) -> Option<SnapshotOrigin> {
    return None;
}

/// What:
///  The reason a person reads when the folder's own record cannot be read.
/// Why:
///  A look that failed is not an answer of absence:
/// the folder is kept and the sentence names what could not be read,
/// and one named function keeps the words where a reader looks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsForAnUnreadableSnapshot = (error) => `nothing shows when the snapshot there was made (${error})`;
/// ```
fn words_for_an_unreadable_snapshot(
    error: crate::linux_file_and_disk_calls::the_failure_of_one_linux_filesystem_call::fs_primitive_error::PrimitiveError
) -> String {
    return format!("nothing shows when the snapshot there was made ({error})");
}

/// What:
///  Whether the snapshot standing at the container's name is one the filesystem says this source made after the
/// recorded transaction,
/// or the reason a person reads when it is not.
/// Why:
///   This is the proof for the record a command writes before its snapshot exists,
/// which names no object:
/// the folder must be a subvolume root,
/// on the recorded filesystem,
/// taken from the recorded source,
/// and created in a later transaction than the one the record holds.
/// A manual directory answers with the subvolume that holds it,
/// which is not a snapshot of that source;
/// another party's snapshot answers with its own creation transaction,
/// which is at or
///  below the recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isSubvolumeRoot(container)) throw '...';
/// const made = subvolumeInfo(container);
/// if (!equal(made.filesystem, origin.filesystem)) throw '...';
/// if (!equal(made.parentUuid, origin.parent)) throw '...';
/// if (made.transidAtCreation <= origin.after) throw '...';
/// ```
#[cfg(target_os = "linux")]
pub fn proved_created_after_the_record(
    container: &Path,
    origin: &SnapshotOrigin,
) -> Result<(), String> {
    if !crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root(container).unwrap_or(false) {
        return Err(String::from(
            "the folder there now is not a btrfs subvolume root, and the record of the object its creation made names no object",
        ));
    }
    let made: SubvolumeInfo =
        crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info(container)
            .map_err(words_for_an_unreadable_snapshot)?;
    if made.filesystem != origin.filesystem {
        return Err(String::from(
            "the snapshot and the recorded journal are on different Btrfs filesystems, so their transaction numbers cannot show which came first",
        ));
    }
    if made.parent_uuid != origin.parent {
        return Err(String::from(
            "the snapshot there now was not taken from the source this command copied, and the record of the object its creation made names no object",
        ));
    }
    if made.transid_at_creation <= origin.after {
        return Err(format!(
            "the snapshot there now was made in transaction {} or before, and the record of the object its creation made names transaction {} as the one it followed, so this is not the snapshot that creation made",
            made.transid_at_creation, origin.after
        ));
    }
    return Ok(());
}

/// `proved_created_after_the_record` where btrfs ioctls are not built.
#[cfg(not(target_os = "linux"))]
pub fn proved_created_after_the_record(
    _container: &Path,
    _origin: &SnapshotOrigin,
) -> Result<(), String> {
    return Err(String::from(
        "this build cannot read when the folder was made, so nothing in it was removed",
    ));
}

/// Snapshot origin controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_snapshot_origin_tests.rs"]
mod tests;

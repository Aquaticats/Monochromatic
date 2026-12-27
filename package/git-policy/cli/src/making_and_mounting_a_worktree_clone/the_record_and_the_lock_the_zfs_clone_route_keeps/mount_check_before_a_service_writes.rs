//! What:
//!  Whether a service write into a worktree may run there,
//!  or whether the worktree is a filled ZFS clone whose clone is not mounted,
//!  so the work is left whole and pending for a later round.
//! Why:
//!  The commit service and its detached helpers write worktree files and refresh the index from them
//!  without going through the typed-command path.
//!  A filled clone that is unmounted leaves the bare underlay folder at the worktree path,
//!  so a write there would land in the bare folder and be hidden by the next mount.
//!  A worktree outside `.claude/worktrees` and a worktree with no binding record cost no mount read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = standingBeforeAServiceWrite(worktree);
//! ```

use super::binding_record::BindingRecord;
use super::binding_words::Phase;
use super::record_publication::read_binding;
use super::registration_home::{
    home_folder,
    slot_of,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    CloneMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What a service write into one worktree may do now.
/// Why:
///  The caller either goes on,
///  or leaves its work whole and pending with one line for the service journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Standing = { kind: 'writable' } | { kind: 'unmounted-clone'; cloneDataset: string } | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WorktreeWriteStanding {
    /// Not a filled managed clone,
    /// or its clone is mounted at its slot.
    Writable,
    /// A filled managed clone whose clone is not mounted at its slot.
    UnmountedClone {
        /// The clone dataset the record names.
        clone_dataset: String,
    },
    /// The mount or the record could not be read,
    /// so the write must not go on.
    Unreadable {
        /// Why the standing could not be proved.
        reason: String,
    },
}

/// The slot folder of one worktree path under `.claude/worktrees`,
/// its slot name and the repository's common Git directory.
fn slot_of_path(worktree: &Path) -> Option<(PathBuf, String, PathBuf)> {
    for ancestor in worktree.ancestors() {
        let Some(worktrees) = ancestor.parent() else {
            continue;
        };
        if worktrees.file_name() != Some(std::ffi::OsStr::new("worktrees")) {
            continue;
        }
        let Some(claude) = worktrees.parent() else {
            continue;
        };
        if claude.file_name() != Some(std::ffi::OsStr::new(".claude")) {
            continue;
        }
        let Some(root) = claude.parent() else {
            continue;
        };
        let common: PathBuf = root.join(".git");
        if !common.is_dir() {
            continue;
        }
        let slot: String = match slot_of(ancestor) {
            Ok(slot) => slot,
            Err(_not_a_slot) => return None,
        };
        return Some((ancestor.to_path_buf(), slot, common));
    }
    return None;
}

/// What:
///  Whether a service write into `worktree` may run now.
/// Why:
///  Only a filled record whose path is this worktree makes the worktree wait for its mount;
///  every other path is writable as before.
pub(crate) fn standing_before_a_service_write(worktree: &Path) -> WorktreeWriteStanding {
    let Some((slot_path, slot, common)) = slot_of_path(worktree) else {
        return WorktreeWriteStanding::Writable;
    };
    let record: BindingRecord =
        match read_binding(home_folder(common.as_path()).as_path(), slot.as_str()) {
            Ok(record) => record,
            Err(_missing_or_unreadable) => return WorktreeWriteStanding::Writable,
        };
    if record.phase != Phase::Filled {
        return WorktreeWriteStanding::Writable;
    }
    let Some(recorded_slot) = record.slot_path() else {
        return WorktreeWriteStanding::Writable;
    };
    let same: bool = recorded_slot == slot_path
        || match (
            std::fs::canonicalize(recorded_slot.as_path()),
            std::fs::canonicalize(slot_path.as_path()),
        ) {
            (Ok(left), Ok(right)) => left == right,
            _other => false,
        };
    if !same {
        return WorktreeWriteStanding::Writable;
    }
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let standing: CloneMount = clone_mount_of(
        &read_mount_rows(&mounts),
        &slot_mount_of(&mounts, slot_path.as_path()),
        record.clone_dataset.as_str(),
        slot_path.as_path(),
    );
    return match standing {
        CloneMount::AtItsSlot => WorktreeWriteStanding::Writable,
        CloneMount::Nowhere => WorktreeWriteStanding::UnmountedClone {
            clone_dataset: record.clone_dataset,
        },
        CloneMount::Unreadable {
            reason,
        } => WorktreeWriteStanding::Unreadable {
            reason,
        },
        CloneMount::Elsewhere {
            described,
        }
        | CloneMount::AtTheStagingFolder {
            described,
        }
        | CloneMount::SomethingElseAtTheSlot {
            described,
        } => WorktreeWriteStanding::Unreadable {
            reason: described,
        },
    };
}

/// What:
///  The line to log when a service write into `worktree` has to wait,
///  and nothing when it may go on.
/// Why:
///  Every service writer asks the same question and needs the same sentence,
///  so the match over the three standings lives here once.
pub(crate) fn wait_line_before_a_service_write(worktree: &Path) -> Option<String> {
    return match standing_before_a_service_write(worktree) {
        WorktreeWriteStanding::Writable => None,
        WorktreeWriteStanding::UnmountedClone {
            clone_dataset,
        } => Some(pending_line(worktree, clone_dataset.as_str())),
        WorktreeWriteStanding::Unreadable {
            reason,
        } => Some(unreadable_line(worktree, reason.as_str())),
    };
}

/// What:
///  The one journal line a service writes when its work waits for a clone's mount.
/// Why:
///  The line names the worktree and the clone dataset,
///  says the work is left whole and pending,
///  and says it goes on once the clone is mounted again.
pub(crate) fn pending_line(
    worktree: &Path,
    clone_dataset: &str,
) -> String {
    return format!(
        "the worktree {} is a ZFS clone that is not mounted (dataset {clone_dataset}), so this work was left whole and pending; it goes on once the clone is mounted at its slot again",
        worktree.display()
    );
}

/// The line for a standing that cannot be proved.
pub(crate) fn unreadable_line(
    worktree: &Path,
    reason: &str,
) -> String {
    return format!(
        "whether the worktree {} is a mounted ZFS clone cannot be decided ({reason}), so this work was left whole and pending; it goes on once the slot's mount can be read",
        worktree.display()
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "mount_check_before_a_service_writes_tests.rs"]
mod tests;

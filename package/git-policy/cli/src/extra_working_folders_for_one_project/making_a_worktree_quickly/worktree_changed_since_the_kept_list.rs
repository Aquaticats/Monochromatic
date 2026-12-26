//! What:
//!  What changed between the snapshot a kept list was made from and the snapshot an add reads,
//!  as paths,
//!  objects,
//!  kinds and folder modes.
//! Why:
//!  ZFS names object numbers first and each object's path and mode second,
//!  so the change set has to carry both and say when it does not know whether a path is a folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ChangedPath = { kind: 'created' | 'modified' | 'removed' | 'renamed'; path: string; from?: string; folder: boolean | null; object: number; generation: number; mode: number };
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::mode_is_folder;

/// What happened to one path between two snapshots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ChangeKind {
    /// The path did not exist in the earlier snapshot.
    Created,
    /// The path existed and its object or its parent's contents changed.
    Modified,
    /// The path exists in the earlier snapshot and not in the later one.
    Removed,
    /// The object moved from `renamed_from` to `relative`.
    Renamed,
}

/// One path the difference between two snapshots names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ChangedPath {
    /// The path in the later snapshot,
    /// or the old path for a removal.
    pub(crate) relative: Vec<u8>,
    /// Which change this is.
    pub(crate) kind: ChangeKind,
    /// The old path when `kind` is `Renamed`.
    pub(crate) renamed_from: Option<Vec<u8>>,
    /// Whether the object is a folder;
    /// `None` when the source cannot tell and the caller must walk.
    pub(crate) folder: Option<bool>,
    /// The object number at the later path,
    /// or the old one for a removal.
    pub(crate) object: u64,
    /// The generation that proves the object is not a reused number.
    pub(crate) generation: u64,
    /// The mode bits of the object.
    pub(crate) mode: u32,
}

/// What reading the difference cost,
/// counted rather than timed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct DifferenceWork {
    /// Requests sent to the pool's device.
    pub(crate) pool_requests: usize,
    /// Bytes the pool wrote into the caller's file.
    pub(crate) bytes_read: usize,
    /// Path bytes the object facts answers carried.
    pub(crate) path_bytes_read: usize,
    /// Object facts asked for,
    /// one per object in the rewritten ranges.
    pub(crate) objects_asked: usize,
}

/// The changed paths and what reading them cost.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SnapshotChanges {
    /// The paths that changed,
    /// in the order the source reported them.
    pub(crate) changes: Vec<ChangedPath>,
    /// The cost.
    pub(crate) work: DifferenceWork,
}

impl ChangedPath {
    /// Build a change from an object's mode,
    /// saying whether it is a folder.
    pub(crate) fn with_mode(
        relative: Vec<u8>,
        kind: ChangeKind,
        renamed_from: Option<Vec<u8>>,
        object: u64,
        generation: u64,
        mode: u32,
    ) -> ChangedPath {
        return ChangedPath {
            relative,
            kind,
            renamed_from,
            folder: Some(mode_is_folder(mode)),
            object,
            generation,
            mode,
        };
    }
}

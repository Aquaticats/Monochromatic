//! What:
//!  Cloning one directory tree for a build folder copy:
//! every file cloned (or copied when the filesystem cannot clone),
//! every directory recreated with its mode,
//! every link recreated with its exact target,
//! modes and times kept.
//! Why:
//!  Cargo keeps its build state outside a worktree when the person's configuration says so,
//! so a copy of the worktree's ignored files does not carry it.
//! The state is reused by the new worktree's registry and git dependencies,
//! and Cargo decides what is fresh from file times,
//! so the clone keeps them.
//! The destination must not exist:
//! nothing is overwritten.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cloned = cloneTree({ source, destination, workers });
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `tree_clone_entries_and_places.rs`:
//!   what a walk of the source finds,
//!   what a clone made,
//!   and which places its steps take.
//! - `tree_clone_walk.rs`:
//!   the walk,
//!   the destination's directories,
//!   and the modes they take last.
//! - `tree_clone_placing.rs`:
//!   placing one entry and one slice of entries.

use crate::copying_a_build_folder::tree_clone_entries_and_places::Cloned;
use crate::copying_a_build_folder::tree_clone_entries_and_places::Entry;
use crate::copying_a_build_folder::tree_clone_entries_and_places::Kind;
use crate::copying_a_build_folder::tree_clone_entries_and_places::PARALLEL_MIN_ENTRIES;
use crate::copying_a_build_folder::tree_clone_entries_and_places::SlicePlaced;
use crate::copying_a_build_folder::tree_clone_placing::CopyFileExclusively;
use crate::copying_a_build_folder::tree_clone_placing::ThePlacing;
use crate::copying_a_build_folder::tree_clone_placing::place_slices;
use crate::copying_a_build_folder::tree_clone_walk::TheWalk;
use crate::copying_a_build_folder::tree_clone_walk::set_the_modes_of;
use crate::copying_a_build_folder::tree_clone_walk::walk_and_make_of;
/// Import which folders a filling's clone leaves out before it clones them.
use crate::copying_a_build_folder::what_the_clone_leaves_out::WhatTheCloneLeavesOut;
/// Import the borrowed filesystem path a clone names.
use std::path::Path;
/// Import the shared entry list the slices read from.
use std::sync::Arc;

/// What:
///  Clone `source` into the new directory `destination` with its modes,
///  times and links,
///  leaving out what the filter names.
/// Why:
///   The walk makes the destination's directories before any file is placed,
///  the slices place files and links side by side,
///  and modes go last so a read-only directory does not stop its own contents from being placed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cloneTreeWithFilter(source: string, destination: string, workers: number, copy: CopyFileExclusively, notCloned?: WhatTheCloneLeavesOut): Cloned;
/// ```
pub fn clone_tree_with_filter(
    source: &Path,
    destination: &Path,
    workers: usize,
    copy: CopyFileExclusively,
    not_cloned: Option<WhatTheCloneLeavesOut>,
) -> Result<Cloned, String> {
    let walked: Result<TheWalk, String> =
        walk_and_make_of((source.to_path_buf(), destination.to_path_buf(), not_cloned));
    let TheWalk {
        entries,
        mut left_out,
        directories,
        root_mode,
    }: TheWalk = match walked {
        Ok(found) => found,
        // The walk itself failed and named the entry it could not read; nothing of the clone was made.
        Err(reason) => return Err(reason),
    };
    let mut leaves: Vec<usize> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        if entry.kind != Kind::Directory {
            leaves.push(index);
        }
    }
    let used: usize = if leaves.len() < PARALLEL_MIN_ENTRIES {
        1
    } else {
        workers.max(1)
    };
    let slice_length: usize = leaves.len().div_ceil(used).max(1);
    let slices: Vec<Vec<usize>> = leaves.chunks(slice_length).map(<[usize]>::to_vec).collect();
    let shared: Arc<[Entry]> = Arc::from(entries);
    let placing: ThePlacing = ThePlacing {
        entries: Arc::clone(&shared),
        source: source.to_path_buf(),
        destination: destination.to_path_buf(),
        copy,
    };
    let outcomes: Vec<Result<SlicePlaced, String>> = place_slices(placing, slices);
    let mut bytes: u64 = 0;
    for outcome in outcomes {
        let placed: SlicePlaced = outcome?;
        left_out.extend(placed.skipped);
        bytes += placed.bytes;
    }
    left_out.sort();
    // Modes last, so a read-only directory does not stop its own contents from being placed.
    let modes: Result<(), String> = set_the_modes_of((
        source.to_path_buf(),
        destination.to_path_buf(),
        Arc::clone(&shared),
        directories,
        root_mode,
    ));
    match modes {
        Ok(()) => {}
        // A directory or the destination could not take its mode, and the message names which.
        Err(reason) => return Err(reason),
    }
    let mut skipped_files: usize = 0;
    for entry in shared.iter() {
        if entry.kind != Kind::Directory && left_out.contains(&entry.relative) {
            skipped_files += 1;
        }
    }
    return Ok(Cloned {
        made: shared.len() - skipped_files,
        left_out,
        bytes,
    });
}

/// What:
///  Clone `source` into the new directory `destination`.
/// Why:
///   The count of entries made is returned for the log;
/// a failure names the entry that could not be made,
/// and leaves what was made in place for the person to remove with the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cloneTree(args: { source: string; destination: string; workers: number; copy: CopyFileExclusively }): Cloned;
/// ```
pub fn clone_tree(
    source: &Path,
    destination: &Path,
    workers: usize,
    copy: CopyFileExclusively,
) -> Result<Cloned, String> {
    // What: `None` is the absent value of an optional, like `undefined`.
    // Why:  this face leaves nothing out; only a filling knows what a new worktree cannot use.
    return clone_tree_with_filter(source, destination, workers, copy, None);
}

/// What:
///  `clone_tree_with_filter` for a caller that awaits it on an async task.
/// Why:
///  The wrapper's prewarm filling awaits the tree clone on its runtime,
///  and the work is synchronous,
///  so this face calls the same clone and answers at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cloneTreeAwaiting(source: string, destination: string, workers: number, copy: CopyFileExclusively, notCloned?: WhatTheCloneLeavesOut): Promise<Cloned>;
/// ```
pub async fn clone_tree_awaiting(
    source: &Path,
    destination: &Path,
    workers: usize,
    copy: CopyFileExclusively,
    not_cloned: Option<WhatTheCloneLeavesOut>,
) -> Result<Cloned, String> {
    return clone_tree_with_filter(source, destination, workers, copy, not_cloned);
}

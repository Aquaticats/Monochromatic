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

/// Import what a finished clone made.
use crate::copying_a_build_folder::tree_clone_entries_and_places::Cloned;
/// Import one entry a walk found.
use crate::copying_a_build_folder::tree_clone_entries_and_places::Entry;
/// Import what an entry is.
use crate::copying_a_build_folder::tree_clone_entries_and_places::Kind;
/// Import the break-even count of leaves for a parallel clone.
use crate::copying_a_build_folder::tree_clone_entries_and_places::PARALLEL_MIN_ENTRIES;
/// Import what one slice of a clone placed.
use crate::copying_a_build_folder::tree_clone_entries_and_places::SlicePlaced;
/// Import the copy of one file a caller hands the clone.
use crate::copying_a_build_folder::tree_clone_placing::CopyFileExclusively;
/// Import the entries and folders one clone places between.
use crate::copying_a_build_folder::tree_clone_placing::ThePlacing;
/// Import placing every slice of one clone.
use crate::copying_a_build_folder::tree_clone_placing::place_slices;
/// Import what a walk of the source found.
use crate::copying_a_build_folder::tree_clone_walk::TheWalk;
/// Import setting the directories' modes after their contents are placed.
use crate::copying_a_build_folder::tree_clone_walk::set_the_modes_of;
/// Import walking the source and making the destination's directories.
use crate::copying_a_build_folder::tree_clone_walk::walk_and_make_of;
/// Import which folders a filling's clone leaves out before it clones them.
use crate::copying_a_build_folder::what_the_clone_leaves_out::WhatTheCloneLeavesOut;
/// Import the process runtime a synchronous clone enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the runners that hold the process's places for slow work and for every job.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::{
    run_a_job_or_in_turn,
    run_a_slow_job_or_in_turn,
};
/// Import the borrowed and owned filesystem paths a clone names.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared entry list the slices read from.
use std::sync::Arc;

/// What:
///  What a clone reads between the thread that starts it and the job that runs it.
/// Why:
///  A job of the blocking pool is a function and the state it reads,
///  never a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneState = [string, string, number, CopyFileExclusively, WhatTheCloneLeavesOut | undefined];
/// ```
type CloneState = (
    PathBuf,
    PathBuf,
    usize,
    CopyFileExclusively,
    Option<WhatTheCloneLeavesOut>,
);

/// What:
///  Clone `source` into the new directory `destination` with its modes,
///  times and links,
///  leaving out what the filter names.
/// Why:
///   The walk makes the destination's directories before any file is placed,
///  the slices place files and links side by side,
///  and modes go last so a read-only directory does not stop its own contents from being placed.
///  This is the work itself.
///  It runs on the thread that runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cloneTreeOnThisThread(source: string, destination: string, workers: number, copy: CopyFileExclusively, notCloned?: WhatTheCloneLeavesOut): Cloned;
/// ```
fn clone_tree_on_this_thread(
    (source, destination, workers, copy, not_cloned): CloneState
) -> Result<Cloned, String> {
    let walked: Result<TheWalk, String> =
        walk_and_make_of((source.clone(), destination.clone(), not_cloned));
    // What: `?` hands the walk's refusal on to this function's caller.
    // Why:  the walk named the entry it could not read, and nothing of the clone was made.
    let TheWalk {
        entries,
        mut left_out,
        directories,
        root_mode,
    }: TheWalk = walked?;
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
        source.clone(),
        destination.clone(),
        Arc::clone(&shared),
        directories,
        root_mode,
    ));
    // What: `?` hands the mode's refusal on to this function's caller.
    // Why:  a directory or the destination could not take its mode, and the message names which.
    modes?;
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
///  Clone one tree with what it leaves out,
///  holding a place slow work may take for the whole clone.
/// Why:
///  The prewarm of a new worktree is slow work nobody waits for,
///  so its clone takes the places slow work may take and leaves one place free for the work a person waits for.
///  A synchronous caller enters the process runtime for it;
///  a task awaits `clone_tree_awaiting` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = [source, destination, workers, copy, notCloned];
/// ```
fn clone_tree_state(
    source: &Path,
    destination: &Path,
    workers: usize,
    copy: CopyFileExclusively,
    not_cloned: Option<WhatTheCloneLeavesOut>,
) -> CloneState {
    return (
        source.to_path_buf(),
        destination.to_path_buf(),
        workers,
        copy,
        not_cloned,
    );
}

/// What:
///  Clone `source` into the new directory `destination` with its modes,
///  times and links,
///  leaving out what the filter names,
///  with a place slow work may take held for the clone.
/// Why:
///   A filling clones a source build folder as slow work nobody waits for,
///  and a synchronous caller enters the process runtime for the wait.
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
    let state: CloneState = clone_tree_state(source, destination, workers, copy, not_cloned);
    return match run_on_runtime(async move {
        return run_a_slow_job_or_in_turn(state, clone_tree_on_this_thread).await;
    }) {
        Ok(Ok(cloned)) => cloned,
        Ok(Err(refused)) => Err(format!(
            "{} could not be cloned ({refused})",
            source.display()
        )),
        Err(refusal) => Err(format!(
            "{} could not be cloned ({refusal})",
            source.display()
        )),
    };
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
    let state: CloneState = clone_tree_state(source, destination, workers, copy, None);
    return match run_on_runtime(async move {
        return run_a_job_or_in_turn(state, clone_tree_on_this_thread).await;
    }) {
        Ok(Ok(cloned)) => cloned,
        Ok(Err(refused)) => Err(format!(
            "{} could not be cloned ({refused})",
            source.display()
        )),
        Err(refusal) => Err(format!(
            "{} could not be cloned ({refusal})",
            source.display()
        )),
    };
}

/// What:
///  `clone_tree_with_filter` for a caller that awaits it on an async task,
///  with a place slow work may take held for the clone.
/// Why:
///  The wrapper's prewarm filling awaits the tree clone on its runtime,
///  and the clone takes slow work's places so the places a person's work needs stay free.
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
    let state: CloneState = clone_tree_state(source, destination, workers, copy, not_cloned);
    return match run_a_slow_job_or_in_turn(state, clone_tree_on_this_thread).await {
        Ok(cloned) => cloned,
        Err(refused) => Err(format!(
            "{} could not be cloned ({refused})",
            source.display()
        )),
    };
}

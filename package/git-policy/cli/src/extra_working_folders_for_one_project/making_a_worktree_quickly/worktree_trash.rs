//! What:
//!  The leave-out step of a snapshot of the main checkout:
//! set aside the nested worktrees that are ordinary directories,
//!  the other checkouts,
//! the caches and the run records that the main-checkout rule leaves out,
//! into a trash directory inside the new subvolume,
//! and write down what was made and moved;
//! and,
//! once the worktree is in place,
//! hand the trash to the commit service as a work item that empties it (`worktree_trash_dispose.rs`).
//! Why:
//!  A snapshot carries everything,
//! so the leave-out is a removal.
//! Unlinking about 495 thousand entries takes 14 s,
//! which the person should not wait for;
//! renaming 480 directories into one trash directory takes 1.6 s,
//! 1.2 s of which is the walk.
//!  The rename keeps the new worktree final at once.
//! The `.git` pointer of a nested worktree that was copied names another worktree's administrative directory,
//! so it is unlinked before anything else and before the add returns.
//! Nothing the main checkout tracks is ever moved,
//! and every move and removal names one plain entry below a held directory handle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { count, trash } = await pruneSnapshot({ stage, source }); // before the swap
//! await handOverTrash({ context, destination, commonDir, trash, notices }); // after it, without waiting
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::subject_failure;
/// Import the writer of the add's timing record.
/// What:
///     `note` adds one named value to the record of the add in progress,
/// and does nothing outside an add.
/// Why:
///     The leave-out says how many folders it listed and moved,
/// and how long each took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { note } from './addTimingSteps';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders::worktree_folders;
/// Import the counts of the walk.
/// What:
///     `WalkWork` is this crate's own record of three counts.
/// Why:
///     `Pruned` carries them to its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WalkWork } from './worktreeTrashLeaveOutCounts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_counts::WalkWork;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;

#[path = "../the_trash_a_worktree_removal_sets_aside/worktree_trash_set_aside_entries.rs"]
mod set_aside_entries;

/// The parallel inspection of whole worktrees.
#[path = "worktree_trash_copied_worktrees.rs"]
mod copied_worktrees;

// What:     the walk lives in its own top-level module so the list notes can call it.
// Why:      The listing runs on several threads and this file keeps the moves.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as leaveOutWalk from './worktreeTrashLeaveOutWalk';
// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_walk;

/// The tracked paths and the nested worktrees the leave-out must protect.
#[path = "worktree_trash_protected_paths.rs"]
mod protected_paths;

use protected_paths::{
    protected_nested_copies,
    tracked_paths,
};

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_shared::Pruned;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_shared::path_is_at_or_below;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::Trash;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::make_trash;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::reopen_trash;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;

use set_aside_entries::{
    Aside,
    inherited_trash_entries,
    unlink_pointer,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeTrash";

/// Whether `relative` is one of `nested` or lies below one.
fn under_a_nested_copy(
    relative: &[u8],
    nested: &[Vec<u8>],
) -> bool {
    for copy in nested {
        if path_is_at_or_below(relative, copy.as_slice()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Set aside,
/// inside a fresh snapshot of the main checkout,
/// everything the main-checkout rule leaves out;
/// return how many directories were set aside and what was made and moved.
/// Why:
///   The order matters:
/// what the index tracks is worked out first,
/// and a registered nested worktree that holds or is tracked
///  content refuses the whole leave-out before anything is touched;
/// then the `.git` pointer of every copied nested worktree
///  and of every other checkout goes,
/// because a Git command run inside such a copy would read and write another worktree's administrative directory;
/// then the directories move into the trash.
/// A directory above a tracked file,
/// or a tracked gitlink,
/// is never moved,
/// whatever its name.
/// Names are kept as bytes,
/// so a name that is not text is never taken for another.
/// A linked worktree has no cache or run-record rule of its own,
/// and it hands over everything it ignores,
/// so only another command's stage container is left out,
/// because that container holds another worktree's ignored state (credentials
///  included) and no rule of any source makes it state of this one.
/// A btrfs stand-in holds nothing and btrfs refuses to rename it,
/// so the walk leaves it where it is and the
///  snapshot's stand-in sweep removes it as an empty directory (`worktree_snapshot_placeholders.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { count, trash } = await pruneSnapshot({ stage, source }); // throws the reason; the caller destroys the stage
/// ```
pub fn prune_snapshot(
    stage: &Path,
    source: &SnapshotSource,
) -> Result<Pruned, String> {
    return prune_snapshot_beside_destination(stage, source, source.root.as_path());
}

/// What:
///  The same leave-out for one add whose destination is `destination`.
/// Why:
///   A stage container stands beside the destination of the add it serves,
/// so the folders a source's copied worktrees can hold one in are the parents of
///  this add's destination and of every registered worktree inside the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { count, trash } = await pruneSnapshotBesideDestination({ stage, source, destination });
/// ```
pub(crate) fn prune_snapshot_beside_destination(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
) -> Result<Pruned, String> {
    return prune_snapshot_with(stage, source, destination, None, None);
}

/// What:
///  The same leave-out with chromapm's answer for this source's package and build state.
/// Why:
///  A snapshot route asks chromapm before it prunes,
///  and a test without an answer leaves out only what the wrapper names itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { count, trash } = pruneSnapshotBesideDestinationWith({ stage, source, destination, packageLeaveOuts });
/// ```
pub(crate) fn prune_snapshot_beside_destination_with(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
    package_leave_outs: Option<Arc<PackageLeaveOuts>>,
) -> Result<Pruned, String> {
    return prune_snapshot_with(stage, source, destination, package_leave_outs, None);
}

/// What:
///  The same leave-out with the folders the walk may begin at named by the caller.
/// Why:
///   The clone holds what Git names now,
///  so a folder made after the source's own status is still found;
///  nothing reads a folder that holds only tracked files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { count, trash } = await pruneSnapshotBesideDestinationWithCandidates({ stage, source, destination, packageLeaveOuts, candidates });
/// ```
pub(crate) fn prune_snapshot_beside_destination_with_candidates(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
    package_leave_outs: Option<Arc<PackageLeaveOuts>>,
    candidates: Option<&[Vec<u8>]>,
) -> Result<Pruned, String> {
    return prune_snapshot_with(stage, source, destination, package_leave_outs, candidates);
}

/// The kept trash a previous attempt of this add left in the snapshot,
/// when one stands.
/// Why:
///  Its manifest says the trash stays until the worktree is removed,
///  so a repeated add reuses it rather than taking it over as inherited,
///  where the service would delete it while the worktree lives.
fn kept_trash_of(
    stage: &Path,
    source_root: &Path,
) -> Option<TrashManifest> {
    let mut chosen: Option<TrashManifest> = None;
    for manifest in worktree_trash_own_manifest::all_below(stage) {
        if !manifest.kept
            || source_root
                .join(TRASH_PARENT)
                .join(manifest.name.as_str())
                .exists()
        {
            continue;
        }
        let better: bool = match &chosen {
            None => true,
            Some(was) => match (manifest.copied_git.is_some(), was.copied_git.is_some()) {
                (false, true) => true,
                (true, false) => false,
                _ => manifest.name.as_str() < was.name.as_str(),
            },
        };
        if better {
            chosen = Some(manifest);
        }
    }
    return chosen;
}

/// The one leave-out body.
fn prune_snapshot_with(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
    package_leave_outs: Option<Arc<PackageLeaveOuts>>,
    candidates: Option<&[Vec<u8>]>,
) -> Result<Pruned, String> {
    // A linked or bare source hands over everything it ignores, so the main checkout's cache and run-record rule is not its own;
    //  the stage-container exclusion is, because such a container is never state of any source.
    let mut prune: Prune = if source.git_dir == source.common_dir {
        Prune::main_checkout()
    } else {
        Prune::never()
    };
    if let Some(leave_outs) = package_leave_outs {
        prune = prune.with_package_leave_outs(leave_outs);
    }
    let tracked: HashSet<Vec<u8>> = tracked_paths(source)?;
    let nested_copies: Vec<PathBuf> =
        protected_nested_copies(source, stage, destination, &tracked)?;
    let root: File = subject_failure(
        open_root(stage),
        &format!("the snapshot {}", stage.display()),
        "cannot be opened",
    )?;
    // What:     `Instant::now()` reads a monotonic clock.
    // Why:      The add's timing record says how the step divides between finding and moving.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const walkBegan = performance.now();
    // ```
    let walk_began: std::time::Instant = std::time::Instant::now();
    // What: `candidate_set` is the folders Git named as one lookup set.
    // Why:  each child of the walk asks whether its folder can hold a left-out path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidateSet = candidates ? new Set(candidates) : undefined;
    // ```
    let candidate_set: Option<HashSet<Vec<u8>>> =
        candidates.map(|folders| return folders.iter().cloned().collect());
    let found = worktree_trash_leave_out_walk::walk_for_left_out(
        stage,
        &tracked,
        prune,
        candidate_set.as_ref(),
    )?;
    let mut left_out_found: Vec<worktree_trash_leave_out_walk::LeftOut> = found.left_out;
    let walked: WalkWork = found.work;
    let walk_ms: u64 = walk_began.elapsed().as_millis() as u64;
    // The nested copies are set aside by name before the leave-out moves anything.
    let mut nested_bytes: Vec<Vec<u8>> = Vec::new();
    for nested in &nested_copies {
        nested_bytes.push(nested.as_os_str().as_bytes().to_vec());
    }
    let mut kept_left_out: Vec<worktree_trash_leave_out_walk::LeftOut> = Vec::new();
    for entry in left_out_found {
        if !under_a_nested_copy(entry.relative.as_slice(), nested_bytes.as_slice()) {
            kept_left_out.push(entry);
        }
    }
    left_out_found = kept_left_out;
    note("leaveOutWalkMs", &walk_ms.to_string());
    note("leaveOutFoldersListed", &walked.folders_listed.to_string());
    note("leaveOutEntriesListed", &walked.entries_listed.to_string());
    note("leaveOutEntryLookups", &walked.entry_lookups.to_string());
    let existing: Option<TrashManifest> = if source.trash_ignored {
        kept_trash_of(stage, source.root.as_path())
    } else {
        None
    };
    let previous: Option<TrashManifest> = existing.clone();
    let trash: Option<Trash> = if source.trash_ignored {
        let opened: Result<Trash, String> = match existing {
            Some(manifest) => reopen_trash(&root, &manifest),
            None => make_trash(&root),
        };
        match opened {
            Ok(made) => Some(made),
            Err(reason) => {
                debug(
                    TAG,
                    format!("{reason}; the left-out directories are removed in place instead")
                        .as_str(),
                );
                None
            }
        }
    } else {
        None
    };
    let mut worktree_folder_paths: Vec<PathBuf> = Vec::new();
    for folder in worktree_folders(source.nested.as_slice(), destination, source.root.as_path()) {
        let Ok(relative) = folder.strip_prefix(source.root.as_path()) else {
            continue;
        };
        worktree_folder_paths.push(relative.to_path_buf());
    }
    let initial_entries = match &previous {
        Some(manifest) => manifest.entries.clone(),
        None => Vec::new(),
    };
    let mut aside: Aside = Aside {
        root,
        stage: stage.to_path_buf(),
        trash,
        entries: initial_entries,
        count: 0,
        worktree_folders: worktree_folder_paths,
    };
    // A trash an earlier add left that its own manifest proves is not this add's, and nothing would ever empty it once the
    //  snapshot became a worktree: the disposal is handed only this add's manifest. It goes into this add's trash, so the
    //  emptying that runs before this command returns covers it and no snapshot carries a proved trash forward; a trash
    //  nothing proves stays as it is.
    let mut taken_over: usize = 0;
    let mut inherited_into_trash: usize = 0;
    for inherited in inherited_trash_entries(stage, source.root.as_path(), &aside)? {
        if tracked.contains(inherited.as_os_str().as_bytes()) {
            continue;
        }
        let before: usize = aside.entries.len();
        aside.put(inherited.as_path())?;
        if aside.entries.len() > before {
            inherited_into_trash += 1;
        }
        taken_over += 1;
    }
    copied_worktrees::set_aside_nested(&mut aside, &nested_copies)?;
    let moving_began: std::time::Instant = std::time::Instant::now();
    for left_out in left_out_found {
        // What:     `from_bytes` reads the stored bytes as a path, copying nothing.
        // Why:      The mover takes a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = leftOut.relative;
        // ```
        let relative: &Path = Path::new(OsStr::from_bytes(left_out.relative.as_slice()));
        let shown: PathBuf = stage.join(relative);
        // An entry the clone no longer has was already left out before this walk or list.
        match std::fs::symlink_metadata(shown.as_path()) {
            Ok(_present) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!("{} cannot be examined ({error})", shown.display()));
            }
        }
        // A directory that is another checkout is set aside whole, its pointer first.
        if left_out.checkout {
            unlink_pointer(shown.as_path())?;
        }
        // `?`: a move that fails ends the add, as before.
        aside.put(relative)?;
    }
    note(
        "leaveOutMoveMs",
        &moving_began.elapsed().as_millis().to_string(),
    );
    note("leaveOutMoves", &aside.count.to_string());
    let count: usize = aside.count;
    let discard_when_empty: bool = previous.is_none();
    let manifest: Option<TrashManifest> = match aside.trash {
        Some(made) => match made.finish(aside.entries, discard_when_empty) {
            Some(mut finished) => {
                match &previous {
                    Some(was) => {
                        finished.kept = was.kept;
                        finished.copied_git = was.copied_git;
                        // What: the written entry indices go on with the entries they name.
                        // Why:  the repeated add appends behind the entries it reopened, so each recorded index still names its writer's file.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // finished.writtenIndices = was.writtenIndices;
                        // ```
                        finished.written_indices = was.written_indices.clone();
                        finished.inherited = if was.inherited == was.entries.len() {
                            was.inherited.saturating_add(inherited_into_trash)
                        } else {
                            was.inherited
                        };
                    }
                    None => {
                        finished.inherited = inherited_into_trash;
                    }
                }
                Some(finished)
            }
            None => None,
        },
        None => None,
    };
    debug(
        TAG,
        format!(
            "{count} directories set aside in {} ({})",
            stage.display(),
            if manifest.is_some() {
                "into the trash"
            } else {
                "removed in place"
            }
        )
        .as_str(),
    );
    return Ok(Pruned {
        count,
        trash: manifest,
        taken_over,
        walked,
    });
}

/// Trash controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_trash_tests.rs"]
mod tests;

// What:     attaches the tests of the walk and the measurement of its time, in test builds only.
// Why:      The tests count the walk's work; the measurement is run by hand on a guest.
//
// In TS you'd write (pseudocode):
// ```ts
// import './worktree_trash_leave_out_walk.test';
// ```
#[cfg(test)]
#[path = "worktree_trash_leave_out_walk_tests.rs"]
mod leave_out_walk_tests;

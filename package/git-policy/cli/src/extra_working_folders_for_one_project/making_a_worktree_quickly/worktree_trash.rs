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
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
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
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    KeptLeftOut,
    KeptList,
    LEAVE_OUT_RULES_VERSION,
    leave_out_list_file_name,
    tracked_dirs_digest,
    write_kept_list_atomically,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_follow_a_list::{
    Followed,
    ZfsLeaveOutRoute,
    follow_an_earlier_list,
    note_the_list_route,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    LeaveOutAnswer,
    LeaveOutWork,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_mounted_tree::MountedSnapshotTree;
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

#[path = "../the_trash_a_worktree_removal_sets_aside/worktree_trash_set_aside_entries.rs"]
mod set_aside_entries;

/// The parallel inspection of whole worktrees.
#[path = "worktree_trash_copied_worktrees.rs"]
mod copied_worktrees;

// What:     attaches the file that walks the snapshot and finds what to set aside.
// Why:      The listing runs on several threads and this file keeps the moves.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as leaveOutWalk from './worktreeTrashLeaveOutWalk';
// ```
#[path = "worktree_trash_leave_out_walk.rs"]
mod leave_out_walk;

use set_aside_entries::{
    Aside,
    inherited_trash_entries,
    unlink_pointer,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeTrash";

/// The line a snapshot of the main checkout adds to what Git prints,
/// unless `--quiet` was given.
/// Why:
/// a snapshot carries the whole ignored state itself,
/// so no copy summary appears;
/// this says what happened instead.
pub const MAIN_SNAPSHOT_NOTE: &str = "monochromatic-git-policy-cli: made the worktree as a snapshot of the main checkout; nested worktrees, caches, run records and the stage containers of other commands were left out.\n";

/// The mode bits that say an index entry is a directory (a tree) or a gitlink.
const DIRECTORY_MODES: &[u32] = &[0o040_000, 0o160_000];

/// The mode bits that carry the type of an index entry.
const TYPE_MASK: u32 = 0o170_000;

/// What the leave-out made and moved,
/// how many directories it set aside,
/// and how many of them an earlier add had left in the trash parent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pruned {
    /// How many directories were set aside,
    /// moved into the trash or removed in place.
    pub count: usize,
    /// The trash directory with the identity of every directory moved into it;
    /// absent when nothing was moved into a trash.
    pub trash: Option<TrashManifest>,
    /// How many of the directories moved into the trash came from an earlier add's trash,
    /// which no other command of this add would ever empty.
    ///  A routine add takes over none:
    /// the stand-ins and the `.git` copy it hands over are its own.
    pub taken_over: usize,
    /// What the walk that found them listed and asked for.
    pub walked: WalkWork,
}
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::Trash;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::make_trash;

/// What:
///  The paths of the snapshot that are never left out,
/// as repository paths:
/// every directory above a tracked file,
/// and every tracked entry that is itself a directory (a gitlink).
/// Why:
///   Whatever the name of such a path,
/// it holds or is tracked content.
/// A gitlink is a directory in the snapshot with no tracked file below it,
/// so only its own path protects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keep = trackedPaths(source); // has 'src', 'src/.cache' and the gitlink 'vendor/lib'
/// ```
fn tracked_paths(source: &SnapshotSource) -> Result<HashSet<Vec<u8>>, String> {
    let Some(entries) = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    ) else {
        return Err(String::from("the index entries have no plain layout"));
    };
    let mut directories: HashSet<Vec<u8>> = HashSet::new();
    for entry in entries {
        if DIRECTORY_MODES.contains(&(entry.mode & TYPE_MASK)) {
            directories.insert(entry.path.clone());
        }
        let mut end: usize = entry.path.len();
        while let Some(at) = entry.path[..end].iter().rposition(is_slash_byte) {
            if !directories.insert(entry.path[..at].to_vec()) {
                break;
            }
            end = at;
        }
    }
    return Ok(directories);
}

/// A tracked path at or below `directory`,
/// to name in a refusal.
/// Whether a byte is a slash.
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Whether the path is a directory itself,
/// not a link to one;
/// a path that cannot be examined is not.
pub(crate) fn is_directory_itself(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.is_dir(),
        Err(_unreadable) => false,
    };
}

fn tracked_below(
    source: &SnapshotSource,
    directory: &[u8],
) -> Option<String> {
    let entries = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    )?;
    for entry in entries {
        if entry.path == directory
            || (entry.path.starts_with(directory) && entry.path.get(directory.len()) == Some(&b'/'))
        {
            return Some(String::from_utf8_lossy(entry.path.as_slice()).into_owned());
        }
    }
    return None;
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

/// The same leave-out for one ZFS add that follows an earlier kept list,
/// or walks when no list can serve.
pub(crate) fn prune_snapshot_for_a_zfs_add(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
    route: &mut ZfsLeaveOutRoute<'_>,
) -> Result<Pruned, String> {
    return prune_snapshot_with(stage, source, destination, Some(route));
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
    return prune_snapshot_with(stage, source, destination, None);
}

/// The one leave-out body,
/// with an optional kept-list route for a ZFS add.
fn prune_snapshot_with(
    stage: &Path,
    source: &SnapshotSource,
    destination: &Path,
    mut route: Option<&mut ZfsLeaveOutRoute<'_>>,
) -> Result<Pruned, String> {
    // A linked or bare source hands over everything it ignores, so the main checkout's cache and run-record rule is not its own;
    //  the stage-container exclusion is, because such a container is never state of any source.
    let prune: Prune = if source.git_dir == source.common_dir {
        Prune::main_checkout()
    } else {
        Prune::Never
    };
    let tracked: HashSet<Vec<u8>> = tracked_paths(source)?;
    let mut nested_copies: Vec<PathBuf> = Vec::new();
    for nested in &source.nested {
        let Ok(relative) = nested.strip_prefix(source.root.as_path()) else {
            continue;
        };
        if is_subvolume_root(nested.as_path()).unwrap_or(false) {
            continue;
        }
        if !is_directory_itself(stage.join(relative).as_path()) {
            continue;
        }
        if tracked.contains(relative.as_os_str().as_bytes()) {
            let inside: String = match tracked_below(source, relative.as_os_str().as_bytes()) {
                Some(found) => found,
                None => relative.display().to_string(),
            };
            return Err(format!(
                "{} is a registered worktree, but the main checkout tracks {inside} in it, so the snapshot cannot leave it out",
                relative.display()
            ));
        }
        nested_copies.push(relative.to_path_buf());
    }
    let root: File = subject_failure(
        open_root(stage),
        &format!("the snapshot {}", stage.display()),
        "cannot be opened",
    )?;
    let trash: Option<Trash> = if source.trash_ignored {
        match make_trash(&root) {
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
    let mut aside: Aside = Aside {
        root,
        stage: stage.to_path_buf(),
        trash,
        entries: Vec::new(),
        count: 0,
        worktree_folders: worktree_folder_paths,
    };
    // A trash an earlier add left is not this add's, and nothing would ever empty it once the snapshot became a worktree: the
    //  disposal is handed only this add's manifest. Its directories go into this add's trash, so the emptying that runs before
    //  this command returns covers them and no snapshot carries a trash folder forward.
    let mut taken_over: usize = 0;
    let mut inherited_into_trash: usize = 0;
    for inherited in inherited_trash_entries(stage, &aside)? {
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
    // What:     `Instant::now()` reads a monotonic clock.
    // Why:      The add's timing record says how the step divides between finding and moving.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const walkBegan = performance.now();
    // ```
    let (left_out_found, walked, walk_ms, list_to_save): (Vec<leave_out_walk::LeftOut>, WalkWork, u64, Option<KeptList>) =
        if let Some(route_ref) = route.as_mut() {
            let route: &mut ZfsLeaveOutRoute<'_> = &mut **route_ref;
            let mut tree = MountedSnapshotTree::new(stage, route.origin_snapshot);
            let now_seconds: u64 = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let followed: Followed = follow_an_earlier_list(
                route.home,
                route.origin_identity,
                route.origin_snapshot,
                &tracked,
                prune,
                &mut tree,
                route.pool,
                route.clock,
                now_seconds,
            );
            note_the_list_route(&followed);
            match followed.answer {
                LeaveOutAnswer::FromList(from) => {
                    let left_out: Vec<leave_out_walk::LeftOut> = from
                        .left_out
                        .into_iter()
                        .map(|entry| return leave_out_walk::LeftOut {
                            relative: entry.relative,
                            checkout: entry.checkout,
                        })
                        .collect();
                    let walked: WalkWork = WalkWork {
                        folders_listed: from.work.folders_listed,
                        entries_listed: from.work.entries_listed,
                        entry_lookups: from.work.identity_lookups,
                    };
                    (left_out, walked, 0, Some(from.list))
                }
                LeaveOutAnswer::Walk(reason) => {
                    note("leaveOutListWalkReason", &reason);
                    let walk_began: std::time::Instant = std::time::Instant::now();
                    let found = leave_out_walk::walk_for_left_out(stage, &tracked, prune)?;
                    let walk_ms: u64 = walk_began.elapsed().as_millis() as u64;
                    let mut entries: Vec<KeptLeftOut> = Vec::with_capacity(found.left_out.len());
                    for left in &found.left_out {
                        let identity = tree.identity_of(left.relative.as_slice())?;
                        entries.push(KeptLeftOut {
                            relative: left.relative.clone(),
                            checkout: left.checkout,
                            identity,
                        });
                    }
                    let list: KeptList = KeptList {
                        snapshot: route.origin_identity,
                        rules_version: LEAVE_OUT_RULES_VERSION,
                        folders_walked: found.work.folders_listed as u64,
                        walk_ms,
                        walked_at_seconds: now_seconds,
                        tracked_dirs_digest: tracked_dirs_digest(&tracked),
                        entries,
                    };
                    (found.left_out, found.work, walk_ms, Some(list))
                }
            }
        } else {
            let walk_began: std::time::Instant = std::time::Instant::now();
            let found = leave_out_walk::walk_for_left_out(stage, &tracked, prune)?;
            (found.left_out, found.work, walk_began.elapsed().as_millis() as u64, None)
        };
    if let (Some(route_ref), Some(list)) = (route.as_deref(), list_to_save.as_ref()) {
        let path: PathBuf = route_ref
            .home
            .join(leave_out_list_file_name(route_ref.slot, route_ref.origin_identity));
        if let Err(error) = write_kept_list_atomically(path.as_path(), list) {
            debug(
                TAG,
                format!("the leave-out list {} cannot be written ({error})", path.display()).as_str(),
            );
        }
    }
    let walked_leave_out: LeaveOutWork = LeaveOutWork {
        folders_listed: walked.folders_listed,
        entries_listed: walked.entries_listed,
        identity_lookups: walked.entry_lookups,
    };
    let _ = walked_leave_out;
    note(
        "leaveOutWalkMs",
        &walk_ms.to_string(),
    );
    note("leaveOutFoldersListed", &walked.folders_listed.to_string());
    note("leaveOutEntriesListed", &walked.entries_listed.to_string());
    note("leaveOutEntryLookups", &walked.entry_lookups.to_string());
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
        // A directory that is another checkout is set aside whole, its pointer first.
        if left_out.checkout {
            unlink_pointer(stage.join(relative).as_path())?;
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
    let manifest: Option<TrashManifest> = match aside.trash {
        Some(made) => match made.finish(aside.entries) {
            Some(mut finished) => {
                finished.inherited = inherited_into_trash;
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

//! What:
//!  The walk that finds what the leave-out sets aside:
//!  it lists the folders of a snapshot,
//!  several at once,
//!  and moves nothing.
//! Why:
//!  On a fresh clone almost every listing is a read from the disk,
//!  and one thread waits for each read in turn.
//!  The moves happen afterwards on one thread,
//!  in `worktree_trash.rs`,
//!  so a folder that cannot be listed stops the add before anything the walk found is moved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { leftOut, work } = await walkForLeftOut(stage, tracked, prune);
//! ```

/// Import the counts the walk fills.
/// What:
///     `WalkWork` holds how many folders,
/// names and inode numbers a walk read.
///     it is declared in a file of its own.
/// Why:
///     `Pruned` carries them to its caller,
/// so the type stands beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WalkWork } from './worktreeTrashLeaveOutCounts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_counts::WalkWork;
/// Import the marker the leave-out rules need from one folder's listing and its rules.
/// What:
///     `Prune` is this crate's own type naming which leave-out rules apply.
/// Why:
///     Each listed folder is asked whether it,
/// or a folder in it,
/// is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Prune } from './worktreeCopyPrune';
/// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
/// Import the error sentence a failed step on a path gets.
/// What:
///     `path_failure` turns a failed filesystem call into a message naming the path.
/// Why:
///     A folder that cannot be listed stops the walk with that message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathFailure } from './messageWhenAStepOnAPathFails';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::path_failure;
/// Import the place a worktree's trashes stand.
/// What:
///     `TRASH_PARENT` is a repository path as text.
/// Why:
///     The walk must not go into the trash it is filling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TRASH_PARENT } from './theNamesAndTheManifestOfTheTrash';
/// ```
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
/// Import the inode number btrfs gives a folder that stands in for a nested subvolume.
/// What:
///     `BTRFS_STAND_IN_INODE` is a number every such empty folder has.
/// Why:
///     Those folders are neither walked nor set aside here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTRFS_STAND_IN_INODE } from './whichKindOfDiskAFolderIsOn';
/// ```
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::BTRFS_STAND_IN_INODE;
/// Import the count of workers this host can run at once.
/// What:
///     `HostResources` is a reading of the processors and memory free now,
///     and `sliced_workers` turns it and a number of items into a number of threads.
/// Why:
///     The walk starts no more readers than the host has room for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { availableParallelism } from 'node:os';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    sliced_workers,
};
/// Import the runner that starts one thread per job and waits for all of them.
/// What:
///     `run_all_side_by_side` returns one answer per job,
/// in the jobs' order.
/// Why:
///     The folders of one depth are listed by several threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = await Promise.allSettled(jobs);
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_all_side_by_side;
/// Import the set type used for the tracked directories.
/// What:
///     `HashSet` is a set with constant-time lookup.
/// Why:
///     A tracked directory is never set aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set<string>(); // built in, nothing to import
/// ```
use std::collections::HashSet;
/// Import the trait that lets a file name be read as bytes.
/// What:
///     `OsStrExt` adds `as_bytes` to a file name on Unix.
/// Why:
///     Repository paths are compared byte for byte,
/// and a name need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(name); // built in
/// ```
use std::os::unix::ffi::OsStrExt as _;
/// Import the trait that reads a file's inode number.
/// What:
///     `MetadataExt` adds `ino` to the facts about a file on Unix.
/// Why:
///     A stand-in folder is known by that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.lstatSync(path).ino; // built in
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the shared counter the readers take their next folder from.
/// What:
///     `AtomicUsize` is a number several threads may add to safely,
///     and `Ordering` says how strictly the addition is ordered against other memory.
/// Why:
///     Each folder is taken by exactly one reader,
/// with no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let next = 0; // one thread, so nothing to import
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path,
/// and `PathBuf` the owned one.
/// Why:
///     The snapshot's folder is only read here,
/// so it is borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `const` is a value fixed when the program is built;
///     `usize` is an unsigned count
///     (not `u32` or `i64`,
///     because thread counts and lengths are `usize`).
/// Why:
///     The same ceiling as the walk that watches a clone's folders
///     (`add_proof_watching_every_folder.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WALK_MAX_WORKERS = 8;
/// ```
const WALK_MAX_WORKERS: usize = 8;

/// One folder the walk found that a new worktree does not get.
/// `Vec<u8>` is an owned list of bytes (not `String`,
/// a repository path need not be UTF-8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LeftOut {
    /// Its repository path.
    pub(crate) relative: Vec<u8>,
    /// Whether it is another checkout,
    /// whose `.git` pointer is unlinked before it moves.
    pub(crate) checkout: bool,
}

/// What one walk found and what it cost.
#[derive(Debug, Default)]
pub(super) struct Walk {
    /// Every folder to set aside,
    /// sorted by path.
    pub(super) left_out: Vec<LeftOut>,
    /// The repository paths of the folders one depth further down.
    deeper: Vec<Vec<u8>>,
    /// The counts.
    pub(super) work: WalkWork,
}

/// What:
///     What one reader thread is given.
///     `&'a` marks a loan:
///     the thread borrows these from the caller,
///     and `'a` names how long the loan lasts.
///     `Copy` lets one value be handed to every thread.
/// Why:
///     Every reader of one depth gets the same list and the same counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Share = { stage: string; tracked: Set<string>; prune: Prune; folders: string[]; next: { value: number } };
/// ```
#[derive(Clone, Copy)]
struct Share<'a> {
    /// The snapshot.
    stage: &'a Path,
    /// The directories the index tracks something in.
    tracked: &'a HashSet<Vec<u8>>,
    /// The leave-out rules.
    prune: &'a Prune,
    /// The untracked and ignored folders Git named,
    /// or none to read every folder.
    candidates: Option<&'a HashSet<Vec<u8>>>,
    /// The folders above a named folder,
    /// which must be read to reach it.
    ancestors: Option<&'a HashSet<Vec<u8>>>,
    /// The folders of this depth.
    folders: &'a [Vec<u8>],
    /// The index of the next folder nobody has taken.
    next: &'a AtomicUsize,
}

/// What:
///     Lists one folder and adds what it holds to `found`,
///     which is lent for writing (`&mut`).
///     `Result<(), String>` is success with nothing,
///     or a failure message.
/// Why:
///     One folder's decisions need all of its names:
///     a `.git` among them makes it another checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneFolder(share: Share, relative: string, found: Walk): void // throws
/// ```
fn read_one_folder(
    share: Share<'_>,
    relative: &[u8],
    found: &mut Walk,
) -> Result<(), String> {
    // What:     `from_bytes` reads the bytes as a path without copying; `join` makes the owned full path.
    //           An empty relative path is the snapshot itself.
    // Why:      The listing needs the full path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = relative ? join(stage, relative) : stage;
    // ```
    let directory = if relative.is_empty() {
        share.stage.to_path_buf()
    } else {
        share.stage.join(std::ffi::OsStr::from_bytes(relative))
    };
    // What:     `read_dir` opens a listing; the trailing `?` returns the failure to the caller at once.
    // Why:      A folder that cannot be listed stops the walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = readdirSync(directory, { withFileTypes: true }); // throws
    // ```
    let listing = path_failure(
        std::fs::read_dir(&directory),
        directory.as_path(),
        "cannot be listed",
    )?;
    let mut entries: Vec<std::fs::DirEntry> = Vec::new();
    for listed in listing {
        // `?` again: one unreadable entry stops the walk.
        entries.push(path_failure(
            listed,
            directory.as_path(),
            "cannot be listed",
        )?);
    }
    found.work.folders_listed += 1;
    found.work.entries_listed += entries.len();
    let mut names: Vec<Vec<u8>> = Vec::with_capacity(entries.len());
    for entry in &entries {
        // `to_vec` copies the borrowed bytes of the name into an owned list.
        names.push(entry.file_name().as_bytes().to_vec());
    }
    // What:     `contains` takes a borrowed key.
    // Why:      A checkout inside the snapshot is left out whole, unless the index tracks something in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (relative && prune.skipsCheckout(names) && !tracked.has(relative)) { leftOut.push(..); return; }
    // ```
    if !relative.is_empty()
        && share.prune.skips_checkout(names.as_slice())
        && !share.tracked.contains(relative)
    {
        found.left_out.push(LeftOut {
            relative: relative.to_vec(),
            checkout: true,
        });
        return Ok(());
    }
    // `zip` walks the two lists together, entry and name.
    for (entry, name) in entries.iter().zip(names) {
        // What:     `file_type` comes with the listing and costs no further call;
        //           `is_ok_and` is true only for a success whose value passes the test, here `is_dir`.
        // Why:      Only folders are walked or set aside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!entry.isDirectory()) continue;
        // ```
        if !entry.file_type().is_ok_and(is_a_folder) {
            continue;
        }
        let child: Vec<u8> = if relative.is_empty() {
            name
        } else {
            [relative, b"/", name.as_slice()].concat()
        };
        if child == b".git" || child == TRASH_PARENT.as_bytes() {
            continue;
        }
        found.work.entry_lookups += 1;
        // What:     `metadata` asks for the entry's facts through the open listing, following no link.
        // Why:      A btrfs stand-in of a nested subvolume is neither walked nor moved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lstatSync(path).ino === BTRFS_STAND_IN_INODE) continue;
        // ```
        if entry.metadata().is_ok_and(is_a_stand_in) {
            continue;
        }
        if !share.tracked.contains(child.as_slice()) && share.prune.skips_path(child.as_slice()) {
            found.left_out.push(LeftOut {
                relative: child,
                checkout: false,
            });
        } else if needed_in_walk(child.as_slice(), share.candidates, share.ancestors) {
            found.deeper.push(child);
        }
    }
    // What:     `Ok(())` is success carrying no value; `()` is Rust's "nothing".
    // Why:      The findings are already in `found`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Orders two findings by their repository paths.
/// `Ordering` here is written in full,
/// because this file imports another type of that name.
fn by_path(
    first: &LeftOut,
    second: &LeftOut,
) -> std::cmp::Ordering {
    return first.relative.cmp(&second.relative);
}

/// Whether a listed kind is a folder.
fn is_a_folder(kind: std::fs::FileType) -> bool {
    return kind.is_dir();
}

/// Whether the facts are those of a btrfs stand-in folder.
fn is_a_stand_in(facts: std::fs::Metadata) -> bool {
    return facts.ino() == BTRFS_STAND_IN_INODE;
}

/// Whether the walk must read `folder`:
/// every folder when Git named none,
/// otherwise the named folders,
/// their ancestors and the folders below them.
fn needed_in_walk(
    folder: &[u8],
    candidates: Option<&HashSet<Vec<u8>>>,
    ancestors: Option<&HashSet<Vec<u8>>>,
) -> bool {
    let Some(candidates) = candidates else {
        return true;
    };
    if candidates.contains(folder) || ancestors.is_some_and(|known| return known.contains(folder)) {
        return true;
    }
    let mut end: usize = folder.len();
    while let Some(at) = folder[..end].iter().rposition(|byte| return *byte == b'/') {
        if candidates.contains(&folder[..at]) {
            return true;
        }
        end = at;
    }
    return false;
}

/// One reader thread:
/// takes folders of this depth until none is left.
/// `fetch_add` hands out each index once;
/// `Relaxed` is enough because nothing else is ordered by it.
fn read_a_share(share: Share<'_>) -> Result<Walk, String> {
    let mut found = Walk::default();
    while let Some(relative) = share
        .folders
        .get(share.next.fetch_add(1, Ordering::Relaxed))
    {
        read_one_folder(share, relative, &mut found)?;
    }
    return Ok(found);
}

/// Walk the snapshot at `stage`,
/// one depth after another,
/// and say what to set aside.
pub(super) fn walk_for_left_out(
    stage: &Path,
    tracked: &HashSet<Vec<u8>>,
    prune: Prune,
    candidates: Option<&HashSet<Vec<u8>>>,
) -> Result<Walk, String> {
    let mut ancestors: HashSet<Vec<u8>> = HashSet::new();
    if let Some(candidates) = candidates {
        for candidate in candidates {
            let mut end: usize = candidate.len();
            while let Some(at) = candidate[..end]
                .iter()
                .rposition(|byte| return *byte == b'/')
            {
                if at > 0 {
                    ancestors.insert(candidate[..at].to_vec());
                }
                end = at;
            }
        }
    }
    let ancestors_tied: Option<&HashSet<Vec<u8>>> = if candidates.is_some() {
        Some(&ancestors)
    } else {
        None
    };
    let host: HostResources = HostResources::read();
    let mut walk = Walk::default();
    let mut depth: Vec<Vec<u8>> = vec![Vec::new()];
    while !depth.is_empty() {
        let workers: usize = sliced_workers(depth.len(), WALK_MAX_WORKERS, &host).max(1);
        let next: AtomicUsize = AtomicUsize::new(0);
        let shares: Vec<Share<'_>> = vec![
            Share {
                stage,
                tracked,
                prune: &prune,
                candidates,
                ancestors: ancestors_tied,
                folders: depth.as_slice(),
                next: &next,
            };
            workers
        ];
        let mut deeper: Vec<Vec<u8>> = Vec::new();
        for answer in run_all_side_by_side(shares, read_a_share) {
            // What:     `let Ok(read) = answer else` takes the value of a thread that finished,
            //           and runs the block for a thread that panicked.
            // Why:      A panic of one reader is this add's failure, not the service's end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer.status === 'rejected') throw new Error(...);
            // ```
            let Ok(read) = answer else {
                return Err(format!(
                    "a reader of the snapshot {} panicked",
                    stage.display()
                ));
            };
            // `?` hands a reader's failure on.
            let found: Walk = read?;
            walk.left_out.extend(found.left_out);
            deeper.extend(found.deeper);
            walk.work.folders_listed += found.work.folders_listed;
            walk.work.entries_listed += found.work.entries_listed;
            walk.work.entry_lookups += found.work.entry_lookups;
        }
        depth = deeper;
    }
    // What:     `sort_by` orders the list with the comparison function given.
    // Why:      Which reader found a folder first is chance; the trash numbers its entries in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // leftOut.sort((a, b) => compareBytes(a.relative, b.relative));
    // ```
    walk.left_out.sort_by(by_path);
    return Ok(walk);
}

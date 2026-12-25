//! What:
//!  The LFS objects a push introduces,
//! found in process:
//! the pointer blobs that the commits to be pushed add.
//! Why:
//!  `git-lfs push` starts a scanner (`git rev-list`,
//! `git cat-file`,
//! `git ls-remote`) and,
//! when it finds anything,
//! asks the LFS server about it;
//! most pushes add no pointer at all,
//! so the wrapper reads the commits itself with the
//!  in-process readers and starts `git-lfs` only when a pointer is found.
//! The commits are those reachable from the pushed
//!  tips and not reached before a known-good tip (the remote's tracking refs,
//! when they describe the destination).
//! Every commit is compared with each of its parents,
//! so a pointer added in one commit and removed in the next is still found.
//!  Anything the readers do not fully understand,
//! and any walk that grows past its limits,
//! returns `None`,
//! so the caller asks `git-lfs`.
//! What one scan reads and remembers,
//! and the committer time it keeps,
//! are in `lfs_pointer_scan_object_reads.rs`,
//! beside this file so that each file passes the package's length limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const oids = newPointerObjects(odb, format, includeTips, stopTips, limits); // undefined: ask git-lfs
//! ```

#![cfg(unix)]

use crate::uploading_large_files::reading_what_a_push_would_upload::is_a_blob_a_large_file_pointer::{
    BLOB_SIZE_CUTOFF,
    Verdict,
    decode_pointer,
};
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_pointer_scan_object_reads::Scan;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::ObjectKind;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_no_further_than_a_short_object::ShortObject;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::CommitFields;
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};
use std::time::{
    Duration,
    Instant,
};

/// The most commits one scan visits before it gives the question to `git-lfs`.
pub const MAX_COMMITS: usize = 100_000;

/// How long one scan runs before it says how many commits it still looks through;
/// it goes on to its end rather than falling back to `git-lfs push --all`.
pub const SCAN_BUDGET: Duration = Duration::from_secs(3);

/// The test-only switch that makes one scan take the given milliseconds.
pub(crate) const LFS_SCAN_MILLISECONDS_SWITCH: &str = "CLI_GIT_TEST_ONLY_LFS_SCAN_MILLISECONDS";

/// Whether the test-only slow window of the scan is open.
#[cfg(test)]
pub(crate) static SCAN_IS_SLOW: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Slow one scan down when a control armed `LFS_SCAN_MILLISECONDS_SWITCH`.
fn slow_down_for_a_control() {
    let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(
        LFS_SCAN_MILLISECONDS_SWITCH,
    ) else {
        return;
    };
    let Ok(milliseconds) = text.parse::<u64>() else {
        return;
    };
    #[cfg(test)]
    SCAN_IS_SLOW.store(true, std::sync::atomic::Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(milliseconds));
    #[cfg(test)]
    SCAN_IS_SLOW.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// How many commits are still popped after only known commits remain queued,
/// because committer times can run backwards.
const CLOCK_SKEW_SLOP: usize = 5;

/// The queue of a date-ordered walk,
/// with each commit marked as known to the destination or not.
struct Walk {
    /// Commits waiting to be read,
    /// newest first.
    queue: std::collections::BinaryHeap<(i64, Vec<u8>)>,
    /// Whether each commit seen is known to the destination (`true`) or to be pushed (`false`).
    known: HashMap<Vec<u8>, bool>,
    /// Commits in the queue.
    queued: HashSet<Vec<u8>>,
    /// How many queued commits are not known to the destination.
    unknown_queued: usize,
    /// Commits whose parents have been followed.
    expanded: HashSet<Vec<u8>>,
}

impl Walk {
    /// Note that `name` is known (or unknown) to the destination,
    /// queueing it the first time and,
    /// when a commit already followed turns out to be known,
    /// marking everything behind it as known too.
    fn mark(
        &mut self,
        scan: &mut Scan<'_>,
        name: &[u8],
        known: bool,
    ) -> Option<()> {
        let mut pending: Vec<Vec<u8>> = vec![name.to_vec()];
        while let Some(current) = pending.pop() {
            match self.known.get(current.as_slice()).copied() {
                None => {
                    scan.commit(current.as_slice())?;
                    self.known.insert(current.clone(), known);
                    self.queue
                        .push((scan.time(current.as_slice()), current.clone()));
                    self.queued.insert(current);
                    if !known {
                        self.unknown_queued += 1;
                    }
                }
                Some(false) if known => {
                    self.known.insert(current.clone(), true);
                    if self.queued.contains(current.as_slice()) {
                        self.unknown_queued -= 1;
                    } else if self.expanded.contains(current.as_slice()) {
                        pending.extend(scan.commit(current.as_slice())?.parents);
                    }
                }
                Some(_) => {}
            }
        }
        return Some(());
    }
}

/// What:
///  The commits reachable from `include` and not from `stop`,
/// found by a walk ordered by committer time as `git rev-list` orders it.
/// Why:
///   A commit behind a known tip is known,
/// even when it is reached first through another branch,
/// so a merge of an old side branch does not drag the already-pushed history behind it into the scan.
/// The walk ends once only known commits are queued,
/// after a few more pops for clock skew;
/// a wrong order can only keep a known commit in the answer,
/// never drop a new one,
/// because only a real parent chain from a known tip marks a commit known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newCommits(scan, include, stop): Uint8Array[] | undefined;
/// ```
fn new_commits(
    scan: &mut Scan<'_>,
    include: &[Vec<u8>],
    stop: &[Vec<u8>],
) -> Option<Vec<Vec<u8>>> {
    let mut walk: Walk = Walk {
        queue: std::collections::BinaryHeap::new(),
        known: HashMap::new(),
        queued: HashSet::new(),
        unknown_queued: 0,
        expanded: HashSet::new(),
    };
    // A confirmed tip whose commit this clone no longer stores is still known to the destination:
    //  the destination reported that commit, so it holds it and everything behind it.
    //  Recording it as known without queuing it bounds what its history reaches instead of declining the scan.
    for name in stop {
        match scan.commit(name.as_slice()) {
            Some(_) => walk.mark(scan, name.as_slice(), true)?,
            None => {
                walk.known.insert(name.clone(), true);
            }
        }
    }
    for name in include {
        walk.mark(scan, name.as_slice(), false)?;
    }
    let mut listed: Vec<Vec<u8>> = Vec::new();
    let mut slop: usize = 0;
    let mut popped: usize = 0;
    while let Some((_, name)) = walk.queue.pop() {
        walk.queued.remove(name.as_slice());
        let known: bool = walk.known.get(name.as_slice()).copied().unwrap_or(true);
        if !known {
            walk.unknown_queued -= 1;
            listed.push(name.clone());
        }
        popped += 1;
        if popped > MAX_COMMITS {
            return None;
        }
        let _over: bool = scan.over_budget(walk.unknown_queued);
        let parents: Vec<Vec<u8>> = scan.commit(name.as_slice())?.parents;
        walk.expanded.insert(name);
        for parent in &parents {
            walk.mark(scan, parent.as_slice(), known)?;
        }
        if walk.unknown_queued == 0 {
            slop += 1;
            if slop > CLOCK_SKEW_SLOP {
                break;
            }
        } else {
            slop = 0;
        }
    }
    let mut unknown: Vec<Vec<u8>> = Vec::new();
    for name in listed {
        if !walk.known.get(name.as_slice()).copied().unwrap_or(false) {
            unknown.push(name);
        }
    }
    return Some(unknown);
}

/// What:
///  The names of the LFS objects that the commits reachable from `include` and not from `stop` introduce,
/// sorted,
/// or `None` when the readers cannot answer.
/// Why:
///   The walk follows parents from the tips and does not cross a commit named in `stop`.
/// A pointer counts when its blob is not what a parent holds at the same path,
/// for every parent of a merge,
/// so an object that exists anywhere in the pushed history is found once.
/// A root commit is compared with an empty tree.
/// Every blob read is decoded like `git-lfs` decodes it (`lfs_pointer`);
/// a read that fails,
/// a malformed tree,
/// a missing parent (a shallow clone) or a walk past [`MAX_COMMITS`] declines.
/// A walk past [`SCAN_BUDGET`] goes on to its end and says what it still looks through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newPointerObjects(odb, format, include: Uint8Array[], stop: Uint8Array[]): string[] | undefined;
/// ```
pub fn new_pointer_objects(
    database: &ObjectDatabase,
    format: ObjectFormat,
    include: &[Vec<u8>],
    stop: &[Vec<u8>],
    budget: Duration,
) -> Option<Vec<String>> {
    let began: Instant = Instant::now();
    let mut elapsed = move || {
        return began.elapsed();
    };
    return new_pointer_objects_measured(database, format, include, stop, budget, &mut elapsed).0;
}

/// What:
///  The same scan with spent time read through `elapsed`.
/// Why:
///   A control crosses the budget without sleeping and proves the scan continues to the same objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newPointerObjectsMeasured(database, format, include, stop, budget, elapsed);
/// ```
pub fn new_pointer_objects_measured(
    database: &ObjectDatabase,
    format: ObjectFormat,
    include: &[Vec<u8>],
    stop: &[Vec<u8>],
    budget: Duration,
    elapsed: &mut dyn FnMut() -> Duration,
) -> (Option<Vec<String>>, bool) {
    let mut scan: Scan<'_> = Scan::of_measured(database, format, budget, elapsed);
    let found: Option<Vec<String>> = objects_from_scan(&mut scan, include, stop);
    return (found, scan.ran_past_budget());
}

/// Run one scan over the commits `include` reaches and `stop` does not.
fn objects_from_scan(
    scan: &mut Scan<'_>,
    include: &[Vec<u8>],
    stop: &[Vec<u8>],
) -> Option<Vec<String>> {
    let names: Vec<Vec<u8>> = new_commits(scan, include, stop)?;
    return objects_from_names(scan, names.as_slice());
}

/// What:
///  The scan over commit names Git already listed,
///  such as `rev-list <tips> --not <tracking refs>`.
/// Why:
///   Git's commit-graph finds the stops in one pass;
///  the in-process walk expands every tracking tip newer than an old branch commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newPointerObjectsOfCommits(database, format, commitNames, budget, elapsed);
/// ```
pub(crate) fn new_pointer_objects_of_commits(
    database: &ObjectDatabase,
    format: ObjectFormat,
    commits: &[Vec<u8>],
    budget: Duration,
    elapsed: &mut dyn FnMut() -> Duration,
) -> (Option<Vec<String>>, bool) {
    let mut scan: Scan<'_> = Scan::of_measured(database, format, budget, elapsed);
    let found: Option<Vec<String>> = objects_from_names(&mut scan, commits);
    return (found, scan.ran_past_budget());
}

/// Compare each commit with its parents and decode the candidate pointers.
fn objects_from_names(
    scan: &mut Scan<'_>,
    commits: &[Vec<u8>],
) -> Option<Vec<String>> {
    slow_down_for_a_control();
    for name in commits {
        let commit: CommitFields = scan.commit(name.as_slice())?;
        let mut parent_trees: Vec<Vec<u8>> = Vec::with_capacity(commit.parents.len());
        for parent in &commit.parents {
            parent_trees.push(scan.commit(parent.as_slice())?.tree);
        }
        scan.compare(commit.tree.as_slice(), parent_trees.as_slice())?;
    }
    let mut objects: BTreeSet<String> = BTreeSet::new();
    let candidate_count: usize = scan.candidates().len();
    let _over: bool = scan.over_budget(candidate_count);
    for candidate in scan.candidates() {
        // A blob is read only as far as a pointer can be long; a longer one is no pointer, whatever it holds.
        let blob = match scan
            .object_database()
            .read_no_longer_than(candidate.as_slice(), BLOB_SIZE_CUTOFF - 1)?
        {
            ShortObject::Whole(read) => read,
            ShortObject::Longer(ObjectKind::Blob) => continue,
            // A file's entry that names a long commit, tree or tag is damage.
            ShortObject::Longer(_) => return None,
        };
        if blob.kind != ObjectKind::Blob {
            return None;
        }
        match decode_pointer(blob.bytes.as_slice()) {
            Verdict::NotUploadable => {}
            Verdict::Pointer(name) => {
                objects.insert(name);
            }
            Verdict::Decline => return None,
        }
    }
    return Some(objects.into_iter().collect());
}

/// The scan is controlled in the test module.
#[cfg(test)]
#[path = "large_files_found_in_the_commits_to_push_tests.rs"]
mod tests;

/// The controls of the scan beside large files and at the length a pointer ends.
#[cfg(test)]
#[path = "large_files_found_beside_large_ordinary_files_tests.rs"]
pub(crate) mod tests_beside_large_ordinary_files;

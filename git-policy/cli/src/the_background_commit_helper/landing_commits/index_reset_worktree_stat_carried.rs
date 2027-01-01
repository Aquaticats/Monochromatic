//! What:
//!  The stat data a landing may carry from the index the commit was staged through,
//!  in place of the proof that opens,
//!  reads and hashes the file inside the landing's index lock.
//! Why:
//!  The index the commit was staged through already holds,
//!  for every path it staged,
//!  the object name and the stat data of the file whose bytes it hashed,
//!  so a landing that finds the same object name in the landed commit and the same file
//!  still standing at the path can write that record without reading the file.
//!  What it saves is one open,
//!  one read and one hash a path,
//!  and at most `CONTENT_LIMIT` bytes of reading for a whole landing
//!  (`index_reset_worktree_stat.rs`).
//!  The record is written only when all of these hold:
//!
//! - The staged entry's object name is the landed commit's for that path,
//!   Git's own condition for a single tree merge (`git-read-tree(1)`,
//!   "Single Tree Merge"),
//!   which refuses every path a replay landed other bytes for than the staging index hashed.
//! - The staged entry's mode is the mode the entry is written with,
//!   so a path whose file kind or executable bit changed after it was staged is refused.
//! - The file's `lstat` now equals the stat data the staged entry recorded in every field the entry records,
//!   which is this package's own addition:
//!   Git does not compare the staging index's stat data with the file when it reads a single tree.
//! - The file's change time carries nanoseconds
//!   (`stamp_proves_one_version` in `index_reset_worktree_stat_proofs.rs`),
//!   because a same-size rewrite whose modification time is put back inside the recorded second leaves every field
//!   equal on a file system that stores whole seconds,
//!   and the wrapper's own staleness walk applies no racy test of its own.
//! - The staged stat data is older than the index file being written,
//!   compared to the nanosecond as Git's `is_racy_stat` compares them,
//!   which is the rule the proof beside this one applies to the file it read:
//!   an entry as new as the index is racily clean,
//!   and the landing leaves such an index to Git's own `reset`.
//!
//!  That rule is applied once,
//!  against the copy's own date,
//!  and never against the staging index's own date,
//!  because the staging index carries the live index's times
//!  (`commit_index_bytes.rs`'s `write_index_bytes`),
//!  so a second application would refuse every file the person edited since that index was written
//!  and the carry would reach almost nothing.
//!  What the one application leaves uncovered is this package's own staleness question,
//!  `matches_recorded` in `commit_index_stat_staleness_worktree_file.rs`,
//!  which applies no racy test of its own
//!  and so reads a same-size rewrite inside one timestamp tick as no change;
//!  Git's own commit tests each entry against the installed index's date,
//!  and that is the backstop.
//!
//!  Every other path keeps what the landing does today:
//!  the proof with its five conditions,
//!  or the all-zero value where the proof cannot vouch.
//!  So a request from a release that names no staging index,
//!  a restarted service whose staging index is gone,
//!  a replay whose landed blob differs from the staged one,
//!  and a route that stages nothing all end in the proof.
//!
//!  The staging index is read only when the change list is long enough for that read to pay for itself:
//!  one path for every `INDEX_ENTRIES_PER_PROVEN_PATH` entries of the index being written,
//!  because that read is the same work for one path as for a thousand
//!  and what a carried record spares grows by a path at a time.
//!  A shorter landing keeps the proof and reads no whole index under the lock.
//!
//!  The `lstat` is taken by path from the worktree's root,
//!  as Git takes it:
//!  a swap of an ancestor can make the path name another inode,
//!  and every field the entry records would then have to equal the staged record for the carry to happen,
//!  which pins the one inode the staging index hashed.
//!  The record written is always the staged one and never a fresh `lstat`,
//!  so a file that changes after the look only makes the entry disagree with the file,
//!  which both Git and this package's staleness walk see as a change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const carried: StatData | undefined = carriedStat({ staged, landed, stamp, file });
//! ```

/// The entry the staging index holds for a path,
/// and the stat data it recorded.
use super::index_reset_file_reading::read_index;
/// The one file-kind test the entry's mode is read with.
use super::index_reset_worktree_stat_proofs::{
    mode_agrees,
    stamp_proves_one_version,
    stat_of,
};
/// Where the proof this one stands in front of comes from.
use super::index_reset_worktree_stat_source::WorktreeStatSource;
/// The stat fields an index entry records,
/// and the date of the index file being written.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::{
    IndexStamp,
    StatData,
};
/// The object hash the staged index is read in.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// A path's bytes,
/// which the index spells `/` separated.
use std::os::unix::ffi::OsStrExt;
/// The worktree's top level and the path one entry names.
use std::path::Path;

/// What:
///  The entries of the staging index whose read costs about what proving one path costs.
/// Why:
///  The carry reads,
///  checksums and parses the whole staging index once inside the landing's index lock,
///  which is the same work for a commit of one path as for a commit of a thousand,
///  and what it spares is one open,
///  one read and one hash of each path the landing writes.
///  Measured on 2026-12-02 on one rented `c3-16-flex` machine in three rounds
///  over a fixture of 34,036 tracked files whose index is 5.5 MiB:
///  that read cost 9.3 to 16.2 ms whatever the change list's length,
///  and one path's proof cost 88 to 130 microseconds,
///  so the read pays for itself at 76 to 142 paths,
///  which is one path for every 239 to 448 entries of an index that size.
///  This stands below all of them,
///  so the read starts at 266 paths for an index of that size.
///  The landing-level arms cannot separate an effect that size on this machine,
///  so the read's own figure is the one this rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_ENTRIES_PER_PROVEN_PATH = 128;
/// ```
pub(super) const INDEX_ENTRIES_PER_PROVEN_PATH: usize = 128;

/// The stat data one staged entry recorded,
/// beside the object name it was recorded with.
struct StagedEntry {
    /// The path,
    /// as the index spells it.
    path: Vec<u8>,
    /// The object name the staged index records for the path.
    id: Vec<u8>,
    /// The mode the staged index records for the path.
    mode: u32,
    /// The stat data the staged index recorded for the file it hashed.
    stat: StatData,
}

/// What:
///  The stat data a landing may record for one path,
///  asked of one entry's facts.
/// Why:
///   The five conditions are asked here and nowhere else,
///  so a control can hand in the facts of a file system that stores whole seconds,
///  or of a landed commit whose blob is not the staged one,
///  and read the same answer the landing reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Carried = { stagedId, landedId, stagedMode, landedMode, staged, file, stamp };
/// ```
pub(super) struct Carried<'a> {
    /// The object name the staged entry recorded.
    pub(super) staged_id: &'a [u8],
    /// The object name the landed commit records for the same path.
    pub(super) landed_id: &'a [u8],
    /// The mode the staged entry recorded.
    pub(super) staged_mode: u32,
    /// The mode the entry is written with.
    pub(super) landed_mode: u32,
    /// The stat data the staged entry recorded.
    pub(super) staged: StatData,
    /// The stat data the file has now.
    pub(super) file: StatData,
    /// The date of the index file the entry is written into.
    pub(super) stamp: IndexStamp,
}

/// What:
///  The stat data a carried entry records,
///  or nothing when the staged record cannot vouch for the file.
/// Why:
///   `recorded` below asks this before the proof,
///  and every doubt keeps the proof's answer:
///  recording stat data that does not describe the file hides the person's edit from the next commit and from
///  `git status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carriedStat = (asked) => asked.stagedId === asked.landedId && asked.stagedMode === asked.landedMode
///   && asked.staged === asked.file && !isRacy(asked.stamp, asked.staged)
///   && asked.staged.ctimeNsec !== 0 ? asked.staged : undefined;
/// ```
pub(super) fn carried_stat(asked: &Carried<'_>) -> Option<StatData> {
    if asked.staged_id != asked.landed_id {
        return None;
    }
    if asked.staged_mode != asked.landed_mode {
        return None;
    }
    if asked.staged != asked.file {
        return None;
    }
    if asked.stamp.is_racy(&asked.staged) {
        return None;
    }
    if !stamp_proves_one_version((
        i64::from(asked.staged.ctime_sec),
        i64::from(asked.staged.ctime_nsec),
    )) {
        return None;
    }
    // What: the staged stat data, handed back as the entry's own.
    // Why: it is the record the staging index took from the file, and the conditions above proved it still describes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return asked.staged;
    // ```
    return Some(asked.staged);
}

/// What:
///  The entries the index a commit was staged through holds,
///  in the order the file writes them,
///  and nothing when that file cannot be read as an index.
/// Why:
///   A landing reads the staged entries once,
///  before the reset writes any,
///  and every path of the change list then asks the same list;
///  a file that is gone (a restart whose client removed its tree),
///  a file whose checksum does not match,
///  and an index form this crate does not read all answer nothing,
///  which leaves every path to the proof.
///  A path that is not found costs the proof and nothing else,
///  so a file the writer left out of order can only make carrying cheaper than it could be,
///  never wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = stagedEntries(indexPath, format); // StagedEntry[]
/// ```
fn staged_entries(
    file: &Path,
    format: ObjectFormat,
) -> Vec<StagedEntry> {
    let Some((index, _stamp)) = read_index(file, format) else {
        return Vec::new();
    };
    let mut entries: Vec<StagedEntry> = Vec::new();
    for entry in index.entries.iter() {
        // An unmerged stage is not the entry a landing writes, and one resolved path has one entry.
        if entry.stage() != 0 {
            continue;
        }
        entries.push(StagedEntry {
            path: entry.path.clone(),
            id: entry.id.clone(),
            mode: entry.mode,
            stat: entry.stat,
        });
    }
    return entries;
}

/// What:
///  The staged entry for one path,
///  looked up by the order the staged entries were written in.
/// Why:
///   Every path of a landing's change list asks this once,
///  and the entries are sorted,
///  so a path costs a comparison chain and no walk of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = staged.filter((entry) => entry.path === path)[0];
/// ```
fn staged_entry<'a>(
    entries: &'a [StagedEntry],
    path: &[u8],
) -> Option<&'a StagedEntry> {
    let (mut low, mut high): (usize, usize) = (0, entries.len());
    while low < high {
        let middle: usize = low + (high - low) / 2;
        match entries[middle].path.as_slice().cmp(path) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return entries.get(middle),
        }
    }
    return None;
}

/// What:
///  The source a landing names when it names the index the commit was staged through:
///  the stat data that index recorded where it can vouch for the file,
///  and the proof where it cannot.
/// Why:
///   `index_reset.rs` asks one source for every entry it writes,
///  so carrying and the proof are one answer to one question,
///  and a caller that names no staging index asks the proof alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = new CarriedStat({ worktreeRoot, staged, stamp, proof });
/// const stat = source.recorded(path, blob, mode);
/// ```
pub(super) struct CarriedStat<'a> {
    /// The worktree's top level,
    /// whose files the staged entries describe.
    root: &'a Path,
    /// The entries the staging index holds.
    staged: Vec<StagedEntry>,
    /// The date of the index file the entries are written into.
    stamp: IndexStamp,
    /// Where the stat data comes from when no staged entry can vouch for the file.
    proof: &'a dyn WorktreeStatSource,
}

impl<'a> CarriedStat<'a> {
    /// The source that carries what `staging` recorded,
    /// over the files below `root`,
    /// and asks `proof` for every other path.
    pub(crate) fn new(
        root: &'a Path,
        staging: Option<&Path>,
        format: ObjectFormat,
        stamp: IndexStamp,
        proof: &'a dyn WorktreeStatSource,
    ) -> CarriedStat<'a> {
        let staged: Vec<StagedEntry> = match staging {
            Some(file) => staged_entries(file, format),
            None => Vec::new(),
        };
        return CarriedStat {
            root,
            staged,
            stamp,
            proof,
        };
    }

    /// What:
    ///  The stat data the staged entry for `path` can vouch for,
    ///  or nothing when there is no such entry or it cannot.
    /// Why:
    ///   The look is the only part carrying adds to a landing,
    ///  and it is charged to no read bound because it reads no file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const carried = (path, blob, mode) => { const staged = entryFor(path); const file = lstat(join(root, path)); return staged && file ? carriedStat({...}) : undefined; };
    /// ```
    fn carried(
        &self,
        path: &[u8],
        blob: &[u8],
        mode: u32,
    ) -> Option<StatData> {
        let staged: &StagedEntry = staged_entry(self.staged.as_slice(), path)?;
        let name: &std::path::Path = Path::new(std::ffi::OsStr::from_bytes(path));
        let file: std::fs::Metadata = std::fs::symlink_metadata(self.root.join(name)).ok()?;
        // The mode the entry is written with records a regular file's executable bit, which the stat data does not hold.
        if !mode_agrees(mode, &file) {
            return None;
        }
        let asked: Carried<'_> = Carried {
            staged_id: staged.id.as_slice(),
            landed_id: blob,
            staged_mode: staged.mode,
            landed_mode: mode,
            staged: staged.stat,
            file: stat_of(&file),
            stamp: self.stamp,
        };
        return carried_stat(&asked);
    }
}

impl WorktreeStatSource for CarriedStat<'_> {
    fn recorded(
        &self,
        path: &[u8],
        blob: &[u8],
        mode: u32,
    ) -> Option<StatData> {
        // What: the staged record where it can vouch for the file, and the proof's answer everywhere else.
        // Why: a path no staging index describes keeps exactly what the landing wrote before this source existed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.carried(path, blob, mode) ?? this.proof.recorded(path, blob, mode);
        // ```
        if let Some(carried) = self.carried(path, blob, mode) {
            return Some(carried);
        }
        return self.proof.recorded(path, blob, mode);
    }
}

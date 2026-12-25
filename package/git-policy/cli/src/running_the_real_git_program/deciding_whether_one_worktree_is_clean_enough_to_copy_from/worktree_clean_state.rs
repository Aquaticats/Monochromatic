//! What:
//!  What a clean check reads before it judges:
//! the entries of a Git directory that mean an operation is in progress,
//! what `HEAD` names,
//! the tracked files of the index with their recorded stat fields,
//! the commit's flattened tree,
//! and the refusal each unreadable step words.
//! Why:
//!  The judgement of cleanliness and the snapshot of a worktree that is not clean start from the same reading,
//! so every shape the readers do not know is one refusal of kind `Unreadable` here
//! and the caller takes Git's own answer.
//! One open file gives both the index bytes and the time,
//! so the time belongs to the bytes that were proven.
//! A merge,
//! a rebase or a held index lock means the index is not the committed state yet,
//! and the lock a caller holds itself does not.
//! The index is read apart from `HEAD` because a worktree whose `HEAD` names no commit has one still,
//! and a proof that cannot compare it with a tree can still judge its entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const state = readState(gitDir, commonDir); // throws a CleanRefusal
//! const source = state.intoSource(indexBytes);
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::{
    IndexEntry,
    parse_index,
};
// What: A function of the object reader's file that says why a database did not open.
// Why:  A refusal names the reason that applies, such as a shallow history, instead of a general sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whyNoObjectDatabase } from './why-the-object-reader-stands-down';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::why_the_object_reader_stands_down::why_no_object_database;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::{
    RefValue,
    Refs,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    flatten_tree,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::parse_commit;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_bytes::{
    be32,
    walk_entries,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StoredStat;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    StatEntry,
};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The entries of a Git directory that mean an operation is in progress and the index or tree is not a plain state.
/// Why a bisect has two of them:
///  `git bisect start` writes `BISECT_START`,
/// then `BISECT_NAMES`,
///  and opens `BISECT_LOG` only after both
///  (measured with Git 2.56 under `strace`),
///  so a process killed between those writes leaves a bisect whose mark is a file written before the kill,
///  and a list that knew only the log proved a worktree clean with that bisect still unfinished there.
const IN_PROGRESS: &[&str] = &[
    "index.lock",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "BISECT_START",
    "BISECT_LOG",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];

/// What:
///  What a clean worktree's `HEAD` names.
/// Why:
///   The two-tree update that follows a snapshot starts from this tree,
/// so a caller needs not read it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CleanSource = { headCommit: string; headTree: Uint8Array; tracked: number; indexSeconds: number; hashLength: number; indexBytes: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CleanSource {
    /// The commit `HEAD` resolves to,
    /// as hexadecimal.
    pub head_commit: String,
    /// The root tree of that commit,
    /// as a raw object name.
    pub head_tree: Vec<u8>,
    /// The number of tracked files.
    pub tracked: usize,
    /// The whole seconds of the index file's modification time,
    /// against which racy entries were judged.
    pub index_seconds: u32,
    /// The hash length of the repository in bytes.
    pub hash_length: usize,
    /// The `.gitattributes` files of the tree of `HEAD` as path and object name.
    pub attribute_blobs: Vec<(Vec<u8>, Vec<u8>)>,
    /// The bytes of the index file that were proven equal to the tree of `HEAD` and to the files.
    /// Every later step uses these bytes,
    /// never a second read of the file,
    /// so what was proven is what is installed.
    pub index_bytes: Vec<u8>,
}

/// What:
///  A refusal that the index or the Git data could not be read,
/// when `found` holds nothing.
/// Why:
///   Every read of the repository's own files refuses in the same way,
/// saying which read failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// found ?? throw unreadable(reason)
/// ```
fn or_unreadable<T>(
    found: Option<T>,
    reason: &'static str,
) -> Result<T, CleanRefusal> {
    return match found {
        Some(value) => Ok(value),
        None => Err(CleanRefusal::unreadable(reason)),
    };
}

/// What:
///  A refusal that the index file could not be opened,
/// examined or read.
/// Why:
///   Three steps of reading the index word their failure the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unreadable(`the index is unreadable (${error})`)
/// ```
fn index_unreadable(error: std::io::Error) -> CleanRefusal {
    return CleanRefusal::unreadable(format!("the index is unreadable ({error})"));
}

/// What:
///  The first entry of the Git directory that marks an operation in progress,
/// other than the names `accounted_for` holds,
/// if any.
/// Why:
///   The marks are read in one place and their order is Git's own,
/// so a caller that knows why one mark is not this worktree's state names it here
/// and every other mark still stops the reading exactly as before.
///  A caller that accounts for nothing gets the first mark the directory holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFirstMarkOtherThan(gitDir: string, accountedFor: string[]): string | undefined;
/// ```
fn the_first_mark_other_than(
    git_dir: &Path,
    accounted_for: &[&'static str],
) -> Option<&'static str> {
    for name in IN_PROGRESS.iter().copied() {
        if accounted_for.contains(&name) {
            continue;
        }
        if git_dir.join(name).symlink_metadata().is_ok() {
            return Some(name);
        }
    }
    return None;
}

/// What:
///  The first entry of the Git directory that marks an operation in progress,
/// if any.
/// Why:
///   A merge,
/// a rebase or a held index lock means the index is not the committed state yet;
/// the lock a caller holds itself
///  (`owned_index_lock`) does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operationInProgress(gitDir: string): string | undefined;
/// ```
pub(crate) fn operation_in_progress(
    git_dir: &Path,
    owned_index_lock: bool,
) -> Option<&'static str> {
    return the_first_mark_other_than(
        git_dir,
        if owned_index_lock {
            THE_INDEX_LOCK
        } else {
            &[]
        },
    );
}

/// What:
///  The first entry of the Git directory that marks an operation in progress,
/// other than the four marks of a bisect and a rebase,
/// if any.
/// Why:
///   A bisect writes its two marks and a stopped rebase keeps its own directory,
/// and neither changes an index entry or a file of the worktree,
/// so a removal whose proof reads every other mark refuses exactly the states Git's own removal refuses and no others
///  (`builtin/worktree.c`'s `check_clean_worktree` at Git `v2.56.1`,
/// which asks `git status --porcelain` and nothing about these marks).
///  A merge,
/// a cherry-pick,
/// a revert,
/// a sequence and a held index lock still stop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOperationARemovalReadsThrough(gitDir: string): string | undefined;
/// ```
pub(crate) fn the_operation_a_removal_reads_through(git_dir: &Path) -> Option<&'static str> {
    return the_first_mark_other_than(git_dir, MARKS_A_REMOVAL_READS_THROUGH);
}

/// The one mark a caller's own index lock stands for.
const THE_INDEX_LOCK: &[&str] = &["index.lock"];

/// The marks a removal's proof reads through,
/// and the four states the owner's answer of 2026-11-29 lets a removal pass.
/// Why a bisect has two:
///  `git bisect start` writes `BISECT_START` and then `BISECT_LOG`,
/// and a process killed between them leaves a bisect whose mark is the first.
/// Why a rebase has two:
///  `rebase-merge` is the interactive and merge backend's directory and `rebase-apply` is the patch backend's,
///  and a rebase stopped at an `edit` or an `exec` step with a clean tree holds one of them.
///  What neither mark does is touch the index or a file of the worktree,
/// so the proof that follows still judges every one of those.
pub(crate) const MARKS_A_REMOVAL_READS_THROUGH: &[&str] =
    &["BISECT_START", "BISECT_LOG", "rebase-merge", "rebase-apply"];

/// What:
///  The commit `HEAD` resolves to,
/// read from the plain ref files.
/// Why:
///   An unusual ref storage answers "unknown",
/// which declines the shortcut rather than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headCommit(gitDir: string, commonDir: string, format: ObjectFormat): string | undefined;
/// ```
pub fn head_commit(
    git_dir: &Path,
    common_dir: &Path,
    format: ObjectFormat,
) -> Option<String> {
    let refs: Refs = Refs::new(common_dir, format.hex_length());
    return match refs.lookup_head(git_dir)? {
        RefValue::Direct(object) => Some(object),
        RefValue::Symbolic(name) => refs.resolve(name.as_str()),
    };
}

/// What:
///  The tracked files of the index paired with their recorded stat fields,
/// or nothing when the layout is not plain.
/// Why:
///   The comparison with `lstat` needs the fields `parse_index` leaves out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedStats(bytes: Uint8Array, hashLength: number): { path: Uint8Array; flags: number; mode: number; stored: StoredStat }[] | undefined;
/// ```
pub fn stored_stats(
    bytes: &[u8],
    hash_length: usize,
) -> Option<Vec<StatEntry>> {
    let (entries, _end) = walk_entries(bytes, hash_length)?;
    let mut found: Vec<StatEntry> = Vec::with_capacity(entries.len());
    for entry in entries {
        let stored: StoredStat = StoredStat {
            ctime_seconds: be32(bytes, entry.start)?,
            ctime_nanos: be32(bytes, entry.start + 4)?,
            mtime_seconds: be32(bytes, entry.start + 8)?,
            mtime_nanos: be32(bytes, entry.start + 12)?,
            ino: be32(bytes, entry.start + 20)?,
            uid: be32(bytes, entry.start + 28)?,
            gid: be32(bytes, entry.start + 32)?,
            size: be32(bytes, entry.start + 36)?,
        };
        found.push(StatEntry {
            path: entry.path,
            flags: entry.flags,
            mode: entry.mode,
            stored,
        });
    }
    return Some(found);
}

/// What the checks read before they judge:
/// the index with its stat data,
/// the commit `HEAD` names and its flattened tree.
pub(crate) struct State {
    /// The bytes of the index file.
    pub(crate) bytes: Vec<u8>,
    /// The whole seconds of the index file's modification time.
    pub(crate) index_seconds: u32,
    /// The nanoseconds of the original index timestamp used during removal.
    pub(crate) index_nanos: u32,
    /// The hash length of the repository in bytes.
    hash_length: usize,
    /// The object format.
    pub(crate) format: ObjectFormat,
    /// The parsed index entries.
    pub(crate) entries: Vec<IndexEntry>,
    /// The stat fields of the entries.
    pub(crate) stats: Vec<StatEntry>,
    /// The commit `HEAD` names.
    commit: String,
    /// The root tree of that commit.
    tree_id: Vec<u8>,
    /// The flattened tree.
    pub(crate) tree: Vec<FlatEntry>,
}

impl State {
    /// The `.gitattributes` files of the tree as path and object name.
    fn attribute_blobs(&self) -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut blobs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        for entry in &self.tree {
            if entry.path == b".gitattributes" || entry.path.ends_with(b"/.gitattributes") {
                blobs.push((entry.path.clone(), entry.id.clone()));
            }
        }
        return blobs;
    }

    /// What `HEAD` names,
    /// with the index bytes the caller proved (or none,
    /// for a worktree that is not clean).
    pub(crate) fn into_source(
        self,
        index_bytes: Vec<u8>,
    ) -> CleanSource {
        let attribute_blobs: Vec<(Vec<u8>, Vec<u8>)> = self.attribute_blobs();
        return CleanSource {
            head_commit: self.commit,
            head_tree: self.tree_id,
            tracked: self.entries.len(),
            index_seconds: self.index_seconds,
            hash_length: self.hash_length,
            attribute_blobs,
            index_bytes,
        };
    }
}

/// What:
///  The index of one worktree as its own file holds it:
///  its bytes,
///  its modification time including nanoseconds,
///  the hash length of the repository,
///  its object format,
///  and its entries with the stat fields they recorded.
/// Why:
///   Two proofs start from this reading and stop at different places:
/// a proof that compares the index with the tree of `HEAD`,
///  and one that cannot read that tree at all and asks Git whether the index equals it.
///  A shape either of them does not know is a refusal of kind `Unreadable` here,
/// so no caller judges an index this reader could not read.
///  One open file gives both the bytes and the time,
/// so the time belongs to the bytes that were proven.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheIndexOfAWorktree = { bytes: Uint8Array; indexSeconds: number; indexNanos: number; hashLength: number; format: ObjectFormat; entries: IndexEntry[]; stats: StatEntry[] };
/// ```
pub(crate) struct TheIndexOfAWorktree {
    /// The bytes of the index file.
    pub(crate) bytes: Vec<u8>,
    /// The whole seconds of the index file's modification time.
    pub(crate) index_seconds: u32,
    /// The nanoseconds of the original index timestamp used during removal.
    pub(crate) index_nanos: u32,
    /// The hash length of the repository in bytes.
    pub(crate) hash_length: usize,
    /// The object format.
    pub(crate) format: ObjectFormat,
    /// The parsed index entries.
    pub(crate) entries: Vec<IndexEntry>,
    /// The stat fields of the entries.
    pub(crate) stats: Vec<StatEntry>,
}

/// What:
///  Read the index of a worktree and the stat fields its entries recorded,
/// in process.
/// Why:
///   The proof that compares the index with the tree of `HEAD` and the one that cannot read that tree
///  read the same index,
/// so neither reads a second file nor judges a shape the other refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheIndex(gitDir: string, commonDir: string): TheIndexOfAWorktree; // throws a CleanRefusal
/// ```
pub(crate) fn read_the_index(
    git_dir: &Path,
    common_dir: &Path,
) -> Result<TheIndexOfAWorktree, CleanRefusal> {
    let hash_length: usize = or_unreadable(
        repository_hash_length(common_dir),
        "the repository configuration is unreadable",
    )?;
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    // One open file gives both the bytes and the time, so the time belongs to the bytes that were proven.
    let index_path = git_dir.join("index");
    let mut index_file: std::fs::File =
        std::fs::File::open(index_path.as_path()).map_err(index_unreadable)?;
    let metadata: std::fs::Metadata = index_file.metadata().map_err(index_unreadable)?;
    let index_seconds: u32 = metadata.mtime() as u32;
    let index_nanos: u32 = metadata.mtime_nsec() as u32;
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut index_file, &mut bytes).map_err(index_unreadable)?;
    let entries: Vec<IndexEntry> = or_unreadable(
        parse_index(bytes.as_slice(), format),
        "the index has a layout the reader does not know",
    )?;
    let stats = or_unreadable(
        stored_stats(bytes.as_slice(), hash_length),
        "the index entries have no plain layout",
    )?;
    return Ok(TheIndexOfAWorktree {
        bytes,
        index_seconds,
        index_nanos,
        hash_length,
        format,
        entries,
        stats,
    });
}

/// What:
///  Whether the worktree's Git directory holds no index file at all,
/// which is how Git leaves one it adds `--orphan`.
/// Why:
///  `git worktree add --orphan` runs `git symbolic-ref HEAD <branch>` and checks nothing out
///  (`make_worktree_orphan` in `builtin/worktree.c` at Git `v2.56.1`),
/// so the worktree it makes has no index to read,
///  and a reading that refused that absence would refuse every unborn worktree Git adds.
///  The operating system's own answer is what tells an absent file from one it could not read,
///  and only its `NotFound` is an absence;
///  every other answer refuses,
///  with the reason the open gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theIndexIsAbsent(gitDir: string): boolean; // throws a CleanRefusal
/// ```
pub(crate) fn the_index_is_absent(git_dir: &Path) -> Result<bool, CleanRefusal> {
    return match std::fs::symlink_metadata(git_dir.join("index").as_path()) {
        Ok(_present) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(index_unreadable(error)),
    };
}

/// What:
///  Read the index and the tree of `HEAD` of a worktree,
/// in process,
///  from the repository's own store.
/// Why:
///   The judgement of cleanliness and the snapshot of a worktree that is not clean start from the same reading;
/// every shape the readers do not know is a refusal of kind `Unreadable`.
///  The question this answers is about this worktree's own files and its own index,
/// so it reads the repository's own store,
/// as `main`'s reader did,
///  and a store or a base a command's environment names does not move that reading:
/// the objects it asks for are this repository's,
/// and their names are their bytes.
/// Where the repository's own store lacks them,
/// the proof refuses as `main` refused,
/// and the caller takes Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readState(gitDir: string, commonDir: string): State; // throws a CleanRefusal
/// ```
pub(crate) fn read_state(
    git_dir: &Path,
    common_dir: &Path,
) -> Result<State, CleanRefusal> {
    let index: TheIndexOfAWorktree = read_the_index(git_dir, common_dir)?;
    let bytes: Vec<u8> = index.bytes;
    let index_seconds: u32 = index.index_seconds;
    let index_nanos: u32 = index.index_nanos;
    let hash_length: usize = index.hash_length;
    let format: ObjectFormat = index.format;
    let entries: Vec<IndexEntry> = index.entries;
    let stats = index.stats;
    let commit: String = or_unreadable(
        head_commit(git_dir, common_dir, format),
        "HEAD is not a plain ref to a commit",
    )?;
    let opened: Option<ObjectDatabase> =
        ObjectDatabase::open_of_the_repository_alone(common_dir, None, format);
    // `let Some(..) = .. else` takes the database or returns the reason it did not open.
    let Some(database) = opened else {
        return Err(CleanRefusal::unreadable(why_no_object_database(common_dir)));
    };
    let commit_name: Vec<u8> = or_unreadable(
        crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex(commit.as_bytes(), format),
        "HEAD names no object",
    )?;
    let Some(commit_object) = database.read(commit_name.as_slice()) else {
        return Err(CleanRefusal::unreadable(
            database.unreadable_words("the commit of HEAD"),
        ));
    };
    let commit_fields = or_unreadable(
        parse_commit(commit_object.bytes.as_slice(), format),
        "the commit of HEAD has a layout the reader does not know",
    )?;
    let Some(tree) = flatten_tree(&database, commit_fields.tree.as_slice(), format) else {
        return Err(CleanRefusal::unreadable(
            database.unreadable_words("the tree of HEAD"),
        ));
    };
    return Ok(State {
        bytes,
        index_seconds,
        index_nanos,
        hash_length,
        format,
        entries,
        stats,
        commit,
        tree_id: commit_fields.tree,
        tree,
    });
}

/// Controls for the words of a missing object stay out of the release executable.
#[cfg(test)]
#[path = "worktree_clean_state_missing_object_tests.rs"]
mod missing_object_tests;

//! What:
//!  The source's index,
//! the tree of its `HEAD`,
//! the paths Git writes,
//! and the stat fields the new index records,
//! which a partial clone reads and decides before it copies anything.
//! Why:
//!  The split compares three things (the index entry,
//! the tree entry and the file),
//! and the index build takes the tree,
//! so one reading answers both;
//! the written paths and the recorded stats are what that reading decides,
//! and they live here so `worktree_clone_partial.rs` stays under the file-size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tracked = readTracked(source); // throws the reason
//! const written = theWrittenPaths(split, decided);
//! const recorded = theRecordedStats(made, split, entries, written);
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
// What: A function of the object reader's file that says why a database did not open.
// Why:  A refusal names the reason that applies, such as a shallow history, instead of a general sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whyNoObjectDatabase } from './why-the-object-reader-stands-down';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::why_the_object_reader_stands_down::why_no_object_database;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    flatten_tree,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_partial_index::fields_the_source_recorded;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_partial_split::Split;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::collections::{
    HashMap,
    HashSet,
};

/// The mode bits that say an entry is a link rather than a file.
const MODE_SYMLINK: u32 = 0o120_000;

/// The type bits of an entry's mode.
const MODE_TYPE: u32 = 0o170_000;

/// What:
///  The tracked paths the source's index and the tree of the source's `HEAD` name,
/// and the tree itself.
/// Why:
///   The split compares three things (the index entry,
/// the tree entry and the file),
/// and the index build takes the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tracked = { entries: StatEntry[]; indexed: IndexEntry[]; tree: FlatEntry[] };
/// ```
pub(crate) struct Tracked {
    /// The index's entries with their recorded stat data.
    pub entries: Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry>,
    /// The same entries as the plain index reader gives them,
    /// with their stage and extended flags.
    pub indexed: Vec<crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry>,
    /// The flattened tree of the source's `HEAD`.
    pub tree: Vec<FlatEntry>,
}

/// What:
///  Read the source's index and the tree of its `HEAD`.
/// Why:
///   The split judges every tree path against the index entry and the file,
/// and the index build takes the tree,
/// so one reading answers both,
/// and the tree is the source's `HEAD`'s because that is what the split and the index name;
/// the ladder's `read-tree -m -u` carries a differing new `HEAD` in afterwards.
///
/// The index entries the ladder already read are handed in rather than parsed again.
/// The tree is the source's own,
/// so it comes from the repository's own store and never from a store a command's environment names.
/// `open_of_the_repository_alone` is what the clean check's reader asks for the same reason,
/// and the three controls of `binary_worktree_add_source_proof_tests.rs` fail where this rung asks `open` instead,
/// because a harmless value of `GIT_OBJECT_DIRECTORY`,
/// `GIT_ALTERNATE_OBJECT_DIRECTORIES` or `GIT_REPLACE_REF_BASE` turned a decline this rung states into the
/// reader's refusal of a store the source never named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tracked = readTracked(source, entries); // throws the reason
/// ```
pub(crate) fn read_tracked(
    source: &SnapshotSource,
    known: Option<Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry>>,
) -> Result<Tracked, String> {
    let hash_length: usize = source.clean.hash_length;
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let bytes: &[u8] = source.clean.index_bytes.as_slice();
    let Some(entries) = (match known {
        Some(entries) => Some(entries),
        None => stored_stats(bytes, hash_length),
    }) else {
        return Err(String::from("the source's index changed shape"));
    };
    let Some(indexed) = parse_index(bytes, format) else {
        return Err(String::from(
            "the source's index has a layout the reader does not know",
        ));
    };
    // What: the database of this worktree's own files: `open_of_the_repository_alone` keeps every decline the
    //  repository itself gives and drops the one a command's environment would add.
    // Why: the paths split here are the source's own, and the question is whether they hold their blobs, not where a
    //  command's environment sends a read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const database = openObjectDatabaseOfTheRepositoryAlone({ commonDir, format });
    // ```
    let Some(database) =
        ObjectDatabase::open_of_the_repository_alone(source.common_dir.as_path(), None, format)
    else {
        return Err(why_no_object_database(source.common_dir.as_path()));
    };
    let Some(tree) = flatten_tree(&database, source.clean.head_tree.as_slice(), format) else {
        return Err(database.unreadable_words("the tree of HEAD"));
    };
    return Ok(Tracked {
        entries,
        indexed,
        tree,
    });
}

/// What:
///  The paths Git writes:
/// the paths a change reaches,
/// and the paths the conversion fence takes because a clone would keep bytes Git's checkout would write others for,
/// in path order.
/// Why:
///  Both lists are sorted by path,
/// and the index,
/// the tree and both steps read them in that order;
/// a path on both lists is written once,
/// which is what the fence's own answer for a path a change also reaches needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = [...new Set([...split.writes, ...fence.gitWrites])].sort(compareBytes);
/// ```
pub(crate) fn the_written_paths(
    split: &Split,
    fence: &Fence,
) -> Vec<Vec<u8>> {
    let mut written: HashSet<Vec<u8>> = split.writes.iter().cloned().collect();
    for path in &fence.git_writes {
        written.insert(path.clone());
    }
    let mut ordered: Vec<Vec<u8>> = written.into_iter().collect();
    ordered.sort();
    return ordered;
}

/// What:
///  The stat fields the new index records:
/// those of the files the clones made,
/// with a link's entry keeping the fields its source recorded,
/// and none at all for a path Git writes,
/// so nothing records a path Git has not written.
/// Why:
///   An entry whose stat data matches the file is exactly what makes Git skip it,
/// so a path the index may not vouch for yet keeps the zero stat data the tree's own entry holds;
/// the index then takes the worktree's name only after Git wrote those paths (`worktree_clone_index`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = withoutTheWritten(statsOfTheClones({ made, split, entries }), written);
/// ```
pub(crate) fn the_recorded_stats(
    made: HashMap<Vec<u8>, StatFields>,
    split: &Split,
    entries: &[crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry],
    written: &HashSet<Vec<u8>>,
) -> HashMap<Vec<u8>, StatFields> {
    let mut stats: HashMap<Vec<u8>, StatFields> = made;
    for at in &split.clones {
        let Some(entry) = entries.get(*at) else {
            continue;
        };
        if entry.mode & MODE_TYPE == MODE_SYMLINK {
            stats.insert(entry.path.clone(), fields_the_source_recorded(entry.stored));
        }
    }
    let mut kept: HashMap<Vec<u8>, StatFields> = HashMap::new();
    for (path, fields) in stats.into_iter() {
        if !written.contains(&path) {
            kept.insert(path, fields);
        }
    }
    return kept;
}

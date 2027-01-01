//! What:
//!  The walks that judge a tracked file by its content where the index's stat data cannot vouch for it:
//!  the one that returns the stat fields an index carries,
//!  and the one that names the paths a restore must write.
//! Why:
//!  Git hashes a racily clean entry and an entry whose stat data is stale,
//!  and these walks do the same in process,
//!  so a clean worktree that was copied,
//!  cloned or written in the same second as its index is not refused.
//!  The snapshot rung installs the index it proved,
//!  so the walk that judges the files also returns the stat fields that index carries,
//!  and the conversion reads its proof through the same walk.
//!  This file is one part of the module whose name it carries,
//!  split because that module was over the line limit:
//!  `worktree_clean_tree_walk_held_paths.rs` holds the directory chain and the stat read,
//!  and `worktree_clean_tree_walk.rs` holds the walks that judge by metadata alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fields = treeFieldsByContent(target, entries, indexed, indexSeconds); // or { refused }
//! const paths = pathsWhoseContentDiffers(target, entries, indexed, indexSeconds);
//! ```

use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::{
    coarse_tick_nanos,
    fields_of,
    proven_earlier_in_the_same_second,
    matches_stored_exactly,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content::{
    ContentJudge,
    Place,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
    StatEntry,
    StatVerdict,
    file_changed,
    metadata_verdict,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_held_paths::directory_of;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// What the content decision needs besides the entries:
/// the worktree,
/// its Git directories,
/// the environment and the format.
pub struct ContentTarget<'a> {
    /// The worktree root.
    pub root: &'a Path,
    /// The worktree's Git directory.
    pub git_dir: &'a Path,
    /// The shared Git directory.
    pub common_dir: &'a Path,
    /// The configuration and attribute locations.
    pub environment: &'a ConversionEnvironment,
    /// The object format of the repository.
    pub format: ObjectFormat,
}

/// What:
///  The first reason a tracked file of the worktree differs from its index entry,
/// deciding by content where the stat data cannot vouch for the file.
/// Why:
///   Git hashes a racily clean entry and an entry whose stat data is stale;
/// this does the same in process,
/// so a clean worktree that was copied,
/// cloned or written in the same second as its index is not refused.
/// Every file is reached below a held root with no link followed,
/// so a directory replaced by a link is refused instead of being read through.
/// A file that really differs,
/// or one a content conversion could change,
/// is refused with the reason and the kind that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeDiffersFromIndexByContent(target: ContentTarget, entries: StatEntry[], indexed: IndexEntry[], indexTime: [number, number | undefined]): CleanRefusal | undefined;
/// ```
pub fn tree_differs_from_index_by_content(
    target: &ContentTarget<'_>,
    entries: &[StatEntry],
    indexed: &[IndexEntry],
    index_time: (u32, Option<u32>),
) -> Option<CleanRefusal> {
    return match tree_fields_at_index_time_within(target, entries, indexed, index_time, None) {
        Ok(_fields) => None,
        Err(refusal) => Some(refusal),
    };
}

/// What:
///  The same walk within `read_limit` bytes of content reads in all,
///  answering how many files it read.
/// Why:
///  A removal bounds the bytes its content proof reads;
///  past the bound it refuses so the removal goes to Git instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeDiffersFromIndexByContentWithin(target, entries, indexed, indexTime, readLimit): number; // throws the reason
/// ```
pub(crate) fn tree_differs_from_index_by_content_within(
    target: &ContentTarget<'_>,
    entries: &[StatEntry],
    indexed: &[IndexEntry],
    index_time: (u32, Option<u32>),
    read_limit: Option<u64>,
) -> Result<u64, CleanRefusal> {
    let (_fields, files_read): (Vec<StatFields>, u64) =
        tree_fields_at_index_time_within(target, entries, indexed, index_time, read_limit)?;
    return Ok(files_read);
}

/// What:
///  The first refusal of a tracked file of the worktree against its index entry,
/// settling by content the entries the stat data cannot vouch for,
/// and the stat fields of every file,
/// in one walk.
/// Why:
///   The snapshot rung installs the index it proved,
/// so the walk that judges the files also returns the stat fields that index carries,
///  and a file whose stat data is stale or racy is hashed instead of refused;
/// the conversion reads its proof through the same walk.
/// A file that really differs,
/// or one a content conversion could change,
/// is refused with the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeFieldsByContent(target: ContentTarget, entries: StatEntry[], indexed: IndexEntry[], indexSeconds: number): StatFields[] | { refused };
/// ```
pub fn tree_fields_by_content(
    target: &ContentTarget<'_>,
    entries: &[StatEntry],
    indexed: &[IndexEntry],
    index_seconds: u32,
) -> Result<Vec<StatFields>, CleanRefusal> {
    let (fields, _files_read): (Vec<StatFields>, u64) =
        tree_fields_at_index_time_within(target, entries, indexed, (index_seconds, None), None)?;
    return Ok(fields);
}

/// What:
///  The content walk with the modification time of the held index.
/// Why:
///  A fresh worktree can have its last file and index written in one second.
///  Only the original index can place the file before it within that second.
///  A copied index or a clock whose resolution is unavailable keeps the wider bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = treeFieldsAtIndexTime(target, entries, indexed, [seconds, nanos]);
/// ```
fn tree_fields_at_index_time_within(
    target: &ContentTarget<'_>,
    entries: &[StatEntry],
    indexed: &[IndexEntry],
    index_time: (u32, Option<u32>),
    read_limit: Option<u64>,
) -> Result<(Vec<StatFields>, u64), CleanRefusal> {
    let (index_seconds, index_nanos) = index_time;
    let tick: Option<u64> = match index_nanos {
        Some(_) => coarse_tick_nanos(),
        None => None,
    };
    if entries.len() != indexed.len() {
        return Err(CleanRefusal::unreadable(String::from(
            "the index entries and their stat data are not the same files",
        )));
    }
    let held: std::fs::File = match open_root(target.root) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(CleanRefusal::unreadable(format!(
                "{} cannot be opened without following a link ({error})",
                target.root.display()
            )));
        }
    };
    let mut judge: ContentJudge<'_> = ContentJudge::new(
        &held,
        target.git_dir,
        target.common_dir,
        target.environment,
        target.format,
    );
    let Ok(mut chain) = DirectoryChain::new(&held) else {
        return Err(CleanRefusal::unreadable(format!(
            "{} cannot be examined",
            target.root.display()
        )));
    };
    let mut fields: Vec<StatFields> = Vec::with_capacity(entries.len());
    let mut needed: Vec<(usize, u64)> = Vec::new();
    let mut planned_bytes: u64 = 0;
    for (position, (entry, committed)) in entries.iter().zip(indexed).enumerate() {
        if entry.path != committed.path {
            return Err(CleanRefusal::unreadable(String::from(
                "the index entries and their stat data are not the same files",
            )));
        }
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some(directory) = directory_of(&mut chain, parents) else {
            return Err(file_changed(format!(
                "{shown} is missing from the worktree or reached through a link"
            )));
        };
        let Ok(metadata) = entry_metadata_at(directory, name.as_os_str()) else {
            return Err(file_changed(format!(
                "{shown} is missing from the worktree"
            )));
        };
        let now: StatFields = fields_of(&metadata);
        match metadata_verdict(entry, &metadata, index_seconds) {
            StatVerdict::Agrees => {}
            StatVerdict::Differs(refusal) => return Err(refusal),
            StatVerdict::Unproven(_)
                if proven_earlier_in_the_same_second(&now, &entry.stored, index_time, tick) => {}
            StatVerdict::Unproven(_reason) => {
                let size: u64 = metadata.len();
                // What: whether this entry is read by its large-file pointer rather than whole into memory.
                // Why:  a large file may be larger than the removal's bound and is streamed instead.
                let only_large_file: bool = read_limit.is_some()
                    && match judge.converting_attributes(entry.path.as_slice(), parents) {
                        Ok(found) => {
                            !found.is_empty()
                                && found
                                    .iter()
                                    .all(|(token, _label)| return token == "filter=lfs")
                        }
                        Err(_) => false,
                    };
                if !only_large_file {
                    planned_bytes = planned_bytes.saturating_add(size);
                }
                needed.push((position, size));
            }
        }
        fields.push(now);
    }
    if let Some(limit) = read_limit
        && planned_bytes > limit
    {
        return Err(CleanRefusal::new(
            CleanRefusalKind::ContentUnproven,
            format!(
                "the {} files whose stat fields prove nothing hold {planned_bytes} bytes, more than the {limit}-byte limit of a removal's content proof",
                needed.len()
            ),
        ));
    }
    let mut files_read: u64 = 0;
    for (position, _size) in needed {
        let entry: &StatEntry = &entries[position];
        let committed: &IndexEntry = &indexed[position];
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some(directory) = directory_of(&mut chain, parents) else {
            return Err(file_changed(format!(
                "{shown} is missing from the worktree or reached through a link"
            )));
        };
        let place: Place<'_> = Place {
            directory,
            parents,
            name: name.as_os_str(),
        };
        judge.agrees(&place, entry, committed.id.as_slice(), index_seconds)?;
        files_read += 1;
    }
    return Ok((fields, files_read));
}

/// What:
///  The tracked paths whose files are not the blobs their entries name,
/// and those whose files could not be read to decide,
/// for a restore that must write the commit's bytes where Git's own stat check cannot see the difference.
/// Why:
///   A restore makes a snapshot of a checkout with changes the commit's tree with `git read-tree --reset -u`,
/// and Git rewrites only a path it can see changed:
/// an edit of the same size made in the same second as the entry it was
///  recorded against keeps every field that check compares,
/// so the snapshot's bytes would stay and the proof after the reset would trust the same fields.
/// The restore removes these paths before the reset,
/// which then writes the commit's bytes there.
/// A file whose bytes could not be compared at all is named the same way:
/// removing it costs a write of the commit's content and never publishes bytes the entry does not name.
/// A file whose recorded stat data is its own to the nanosecond is not read at all,
/// even when Git calls the entry racy:
/// such a file is the one instant the index was written at,
/// so its bytes are the entry's,
/// and a checkout whose index is as new as its files costs nothing here.
/// An entry whose recorded nanosecond count is zero is not such data unless the file's own count is zero too:
/// zero is what a Git built without nanosecond support wrote for a time it could not express,
/// and it matches any present count,
/// so that entry's file is read like any other unproven one.
/// A file the worktree does not hold,
/// or a path whose directories a link replaced,
/// is left to the reset:
/// Git writes what is missing and refuses to write through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = pathsWhoseContentDiffers(target, entries, indexed, indexSeconds); // throws the reason the walk could not run
/// ```
pub fn paths_whose_content_differs(
    target: &ContentTarget<'_>,
    entries: &[StatEntry],
    indexed: &[IndexEntry],
    index_seconds: u32,
) -> Result<Vec<Vec<u8>>, CleanRefusal> {
    if entries.len() != indexed.len() {
        return Err(CleanRefusal::unreadable(String::from(
            "the index entries and their stat data are not the same files",
        )));
    }
    let held: std::fs::File = match open_root(target.root) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(CleanRefusal::unreadable(format!(
                "{} cannot be opened without following a link ({error})",
                target.root.display()
            )));
        }
    };
    let mut judge: ContentJudge<'_> = ContentJudge::new(
        &held,
        target.git_dir,
        target.common_dir,
        target.environment,
        target.format,
    );
    let Ok(mut chain) = DirectoryChain::new(&held) else {
        return Err(CleanRefusal::unreadable(format!(
            "{} cannot be examined",
            target.root.display()
        )));
    };
    let mut differing: Vec<Vec<u8>> = Vec::new();
    for (entry, committed) in entries.iter().zip(indexed) {
        if entry.path != committed.path {
            return Err(CleanRefusal::unreadable(String::from(
                "the index entries and their stat data are not the same files",
            )));
        }
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(CleanRefusal::unreadable(format!(
                "{shown} is not a plain path"
            )));
        };
        let Some(directory) = directory_of(&mut chain, parents) else {
            continue;
        };
        let Ok(metadata) = entry_metadata_at(directory, name.as_os_str()) else {
            continue;
        };
        // Git's own check cannot tell an edit from a file whose size, times and inode it recorded, so the recorded
        //  stat data is compared the strict way here: a file that is not the one the entry recorded is read, and one
        //  that is its own to the nanosecond is believed whatever Git calls a racy entry. A recorded count of zero
        //  proves nothing about the bytes unless the file's count is zero too, because zero stands for any present
        //  count, so such an entry's file is read as well.
        if matches_stored_exactly(&fields_of(&metadata), &entry.stored) {
            continue;
        }
        let place: Place<'_> = Place {
            directory,
            parents,
            name: name.as_os_str(),
        };
        if judge
            .agrees(&place, entry, committed.id.as_slice(), index_seconds)
            .is_err()
        {
            differing.push(entry.path.clone());
        }
    }
    return Ok(differing);
}

//! What:
//!  Marks every entry of an explicit-path private commit index that holds the base tree's mode and object as
//!  assume-unchanged,
//!  so neither Git's refresh nor the wrapper's stat walk looks at a file the commit does not name.
//! Why:
//!   The private index starts from the base and stages the named paths,
//!  so every entry that differs from the base is one the commit names,
//!  and every other entry still holds the base's mode and object.
//!  Git's `refresh_cache_ent` returns before its `lstat` for an entry that carries the assume-unchanged bit
//!  (`read-cache.c`),
//!  and this crate's staleness walk skips the same entries,
//!  so the bit removes one file-system question per tracked file the commit does not name.
//!  The bit lives in this command's private index only,
//!  and a command that may open an editor writes none,
//!  so its status template keeps showing worktree changes:
//!  the real index is never written here,
//!  the landing reads only path,
//!  object,
//!  mode and stat data from the staging index (`index_reset_worktree_stat_carried.rs`),
//!  and the policy and listing commands that read the private index answer from its entries and objects,
//!  not from the worktree (`diff-index --cached`,
//! `ls-files --stage`,
//! `write-tree`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const marked: boolean = markBaseEqualEntriesAssumedUnchanged({ context, cwd, index, objectDirectory, baseRevision });
//! ```

/// The layout reader and the pathspec base the named-path reader beside this file uses.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::layout_and_base;
/// The times an index file has,
/// which the rewritten file keeps so Git's racy rule still reads the records as this command wrote them.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_checks::index_file_times;
/// The cached paths the private index lists differently from the base tree.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::list_changed_index_paths;
/// The context a Git start takes.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The one bounded read of a private file.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// The index reader whose refusals this reader shares:
/// a split index,
/// a sparse index or an extension this crate does not read is left to Git.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
/// The whole index in memory and the assume-unchanged bit its entries carry.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    ASSUME_VALID,
    parse_full_index,
};
/// The object-name length of the repository's hash format.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The checksum and writer of a whole index file.
use crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::{
    Trailer,
    checksum_of,
    write_full_index,
};
/// The one publication beside a private file,
/// which renames the new bytes over the old file without a flush.
use crate::the_background_commit_helper::landing_commits::index_reset_publish::publish_unsynced;
/// The set of changed paths the request answers.
use std::collections::HashSet;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The largest index file this reads.
/// Why:
///  Every in-process index reader of this crate bounds the file it reads with one gigabyte,
///  so a damaged or unbounded file is declined rather than read without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_LIMIT_BYTES = 1 << 30;
/// ```
const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What:
///  Marks every stage-zero entry of `index` whose path is not one `base_revision` differs from as assume-unchanged,
///  and answers whether the index was written.
/// Why:
///   An entry the commit did not stage keeps the base's mode and object,
///  and the bit tells Git's refresh and this crate's staleness walk that the worktree need not be asked about it.
///  The paths that differ are read from Git's own cached comparison,
///  so a directory,
///  a pattern or a pathspec mode is resolved by Git exactly as the commit stages it,
///  and no path this reader cannot spell is guessed.
///  A request or an index this reader declines returns `false`,
///  leaving the index of today's path and the full stat walk to the caller.
///  Only this private index is written,
///  with the times it already had,
///  so no bit reaches the real index or the index a landing installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marked = markBaseEqualEntriesAssumedUnchanged({ context, cwd, index, objectDirectory, baseRevision });
/// ```
pub(crate) fn mark_base_equal_entries_assumed_unchanged(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    object_directory: &Path,
    base_revision: &str,
) -> bool {
    let Some((layout, _base)) = layout_and_base(context, cwd) else {
        return false;
    };
    let Ok(bytes) = read_regular_file(index, INDEX_LIMIT_BYTES) else {
        return false;
    };
    // A split index, a sparse index and a required extension this crate does not read are files Git alone may rewrite.
    let Some(_whole) = parse_index(bytes.as_slice(), layout.object_format) else {
        return false;
    };
    let Some(mut whole) = parse_full_index(bytes.as_slice(), name_length(layout.object_format))
    else {
        return false;
    };
    // What: the paths the private index holds differently from the base tree,
    // as the lookup a path needs.
    // Why:  a path the base differs from is one the commit names and must keep without the bit.
    let Ok(changed_paths) =
        list_changed_index_paths(context, cwd, index, base_revision, object_directory)
    else {
        return false;
    };
    let changed: HashSet<Vec<u8>> = changed_paths.into_iter().collect();
    let mut marked: bool = false;
    for entry in whole.entries.iter_mut() {
        if entry.stage() != 0 || changed.contains(entry.path.as_slice()) {
            continue;
        }
        entry.flags |= ASSUME_VALID;
        marked = true;
    }
    if !marked {
        return true;
    }
    let Some(times) = index_file_times(index) else {
        return false;
    };
    let hash: fn(&[u8]) -> Vec<u8> = checksum_of(layout.object_format);
    let Some(written) = write_full_index(&whole, &hash, Trailer::Hashed) else {
        return false;
    };
    return publish_unsynced(index, written.as_slice(), 0, Some(times)).is_ok();
}

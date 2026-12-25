//! What:
//!  The fill's post-restore check:
//!  every path the reset or the conversion write rewrote,
//!  compared with the entry Git recorded for it.
//! Why:
//!  The slot carries a copied `.git` until the exchange,
//!  so a command another session runs there writes the tree the fill proves,
//!  and the write stays because the tree is the future worktree.
//!  Such a command is `git restore .`,
//!  `git checkout .`,
//!  `git stash` or `git reset --hard`,
//!  and the design records the reach as L8 and F40.
//!  Git's own check would not see a same-second rewrite of the same length,
//!  so the paths are compared here,
//!  from each file's own `lstat`,
//!  with the wrapper's exact comparison of `matches_stored_exactly`:
//!  the size,
//!  the inode,
//!  the owner,
//!  the group and both times must be the file's own,
//!  to the nanosecond.
//!  The compared set is the design's own:
//!  the entries of the private index whose object,
//!  mode or stat data differ from the captured index's entry for that path,
//!  which is every path the reset or the conversion write rewrote.
//!  Both index files are in hand while these steps run,
//!  so no Git run is needed to know the set,
//!  and the check costs one `lstat` for each written path.
//!  Content is not read:
//!  a same-length rewrite inside the file's own tick moves no compared field,
//!  which is the design's recorded residual (Y1),
//!  and a conversion makes content undecidable for the written paths (R1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const checked = checkTheWrittenPaths({ adminPath, cloneRoot }, hashLength); // throws the path and the fields that moved
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    INDEX_NAME,
    PENDING_INDEX_NAME,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::{
    matches_stored_exactly,
    stat_fields,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::{
    StatFields,
    StoredStat,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::read_worktree_index;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use std::collections::HashMap;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "addFillPostRestoreCheck";

/// What:
///  Check every path the restore wrote,
///  and answer how many were compared.
/// Why:
///  The seed is the clone's copied index,
///  which the frozen proof proved equal to the capture,
///  and the private index is the one the reset and the conversion write left,
///  so the two files answer which paths the fill wrote with no Git run.
///  The exchange that replaces the copied administration runs after this,
///  so both files are the fill's own while it reads them.
///
/// # Errors
/// An index is unreadable or of a layout this reader does not know,
/// or a written path no longer holds what Git recorded for it.
pub(super) fn check_the_written_paths(
    (admin_path, clone_root): (&Path, &Path),
    hash_length: usize,
) -> Result<usize, String> {
    let seed_path: PathBuf = clone_root.join(".git").join(INDEX_NAME);
    let seed: Vec<u8> = match read_worktree_index(seed_path.as_path()) {
        Ok(seed) => seed,
        Err(error) => {
            return Err(format!(
                "the clone's copied index {} cannot be read for the post-restore check ({error})",
                seed_path.display()
            ));
        }
    };
    let written_path: PathBuf = admin_path.join(PENDING_INDEX_NAME);
    let private: Vec<u8> = match read_worktree_index(written_path.as_path()) {
        Ok(private) => private,
        Err(error) => {
            return Err(format!(
                "the fill's private index {} cannot be read for the post-restore check ({error})",
                written_path.display()
            ));
        }
    };
    let written: Vec<Recorded> = written_entries(seed.as_slice(), private.as_slice(), hash_length)?;
    for entry in &written {
        compare_with_the_tree(clone_root, entry)?;
    }
    debug(
        TAG,
        format!(
            "checked {} paths the restore wrote against the entries Git recorded",
            written.len()
        )
        .as_str(),
    );
    return Ok(written.len());
}

/// What:
///  One path as an index recorded it:
///  its mode,
///  its object name and the stat data it holds.
/// Why:
///  The check needs nothing else of an entry,
///  and the same shape serves both index files the set is read from.
pub(super) struct Recorded {
    /// The path,
    /// `/` separated.
    pub(super) path: Vec<u8>,
    /// The mode with its type bits.
    pub(super) mode: u32,
    /// The object name.
    pub(super) id: Vec<u8>,
    /// The stat data the entry recorded.
    pub(super) stored: StoredStat,
}

/// What:
///  The entries of the private index whose object,
///  mode or stat data differ from the captured index's entry for that path.
/// Why:
///  This is the set the reset and the conversion write rewrote,
///  as the design defines it,
///  and a path the captured index does not carry is one the reset made,
///  so it is in the set too.
///  A path the private index no longer holds has no file to compare,
///  because the reset removed it.
///
/// # Errors
/// An index is of a layout this reader does not know,
/// or its entries and its stat data do not name the same paths.
fn written_entries(
    seed: &[u8],
    private: &[u8],
    hash_length: usize,
) -> Result<Vec<Recorded>, String> {
    let before: Vec<Recorded> = recorded_entries(seed, hash_length, "the clone's copied index")?;
    let after: Vec<Recorded> = recorded_entries(private, hash_length, "the fill's private index")?;
    let mut captured: HashMap<&[u8], &Recorded> = HashMap::new();
    for entry in before.iter() {
        captured.insert(entry.path.as_slice(), entry);
    }
    let mut written: Vec<Recorded> = Vec::new();
    for entry in after {
        let unchanged: bool = match captured.get(entry.path.as_slice()) {
            Some(was) => was.mode == entry.mode && was.id == entry.id && was.stored == entry.stored,
            None => false,
        };
        if !unchanged {
            written.push(entry);
        }
    }
    return Ok(written);
}

/// One index file's entries and their stat data,
/// paired and checked to name the same paths in the same order.
pub(super) fn recorded_entries(
    bytes: &[u8],
    hash_length: usize,
    which: &str,
) -> Result<Vec<Recorded>, String> {
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let (Some(entries), Some(stats)) =
        (parse_index(bytes, format), stored_stats(bytes, hash_length))
    else {
        return Err(format!(
            "{which} has a layout the reader does not know, so the post-restore check cannot tell what the restore wrote"
        ));
    };
    let mut recorded: Vec<Recorded> = Vec::with_capacity(entries.len());
    for (entry, stat) in entries.into_iter().zip(stats) {
        if entry.path != stat.path {
            return Err(format!(
                "{which} names a path its stat data does not, so the post-restore check cannot tell what the restore wrote"
            ));
        }
        recorded.push(Recorded {
            path: entry.path,
            mode: entry.mode,
            id: entry.id,
            stored: stat.stored,
        });
    }
    return Ok(recorded);
}

/// What:
///  Compare one written path's own facts with the entry Git recorded.
/// Why:
///  The file is read from the clone's root by its index path,
///  and a recorded nanosecond count is compared exactly,
///  so no field matches as a wildcard,
///  and the file is provably the one the entry described.
///
/// # Errors
/// The path cannot be examined,
/// or a compared field differs.
fn compare_with_the_tree(
    clone_root: &Path,
    entry: &Recorded,
) -> Result<(), String> {
    let shown: String = plain(String::from_utf8_lossy(entry.path.as_slice()).as_ref());
    let Some(now) = stat_fields(clone_root, entry.path.as_slice()) else {
        return Err(format!(
            "{shown} can no longer be examined, so the post-restore check cannot prove it holds what Git wrote there. Something other than the add removed or replaced it while the fill ran. Ways forward: run the add again with nothing writing the slot, or make the worktree with Git's own checkout"
        ));
    };
    if matches_stored_exactly(&now, &entry.stored) {
        return Ok(());
    }
    let moved: Vec<&str> = differing_fields(&now, &entry.stored);
    let named: String = if moved.is_empty() {
        String::from("stat data")
    } else {
        moved.join(", ")
    };
    return Err(format!(
        "{shown} differs from the entry Git recorded when the fill wrote it: its {named} changed, so something other than the add wrote the file while the fill ran. Ways forward: run the add again with nothing writing the slot, or make the worktree with Git's own checkout"
    ));
}

/// What:
///  Which of the compared fields a file and its entry disagree on,
///  in the plainest words that name them.
/// Why:
///  A refusal names what moved,
///  so a person reads what wrote the file,
///  and the same list is a control's whole assertion.
fn differing_fields(
    now: &StatFields,
    stored: &StoredStat,
) -> Vec<&'static str> {
    let mut moved: Vec<&'static str> = Vec::new();
    if now.size != stored.size {
        moved.push("size");
    }
    if now.ino != stored.ino {
        moved.push("inode");
    }
    if now.uid != stored.uid {
        moved.push("owner");
    }
    if now.gid != stored.gid {
        moved.push("group");
    }
    if now.mtime_seconds != stored.mtime_seconds || now.mtime_nanos != stored.mtime_nanos {
        moved.push("modification time");
    }
    if now.ctime_seconds != stored.ctime_seconds || now.ctime_nanos != stored.ctime_nanos {
        moved.push("change time");
    }
    return moved;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_post_restore_check_tests.rs"]
mod tests;

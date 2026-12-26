//! What:
//!  The paths of a snapshot that the leave-out never moves,
//! and the registered nested worktrees it refuses over when they hold tracked content.
//! Why:
//!  Whatever the name of a tracked path,
//! it holds or is tracked content,
//! and a nested worktree with tracked content must stop the leave-out before anything moves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tracked = trackedPaths(source);
//! const nestedCopies = protectedNestedCopies({ source, stage, tracked });
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_shared::is_directory_itself;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use std::collections::HashSet;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// The mode bits that say an index entry is a directory (a tree) or a gitlink.
const DIRECTORY_MODES: &[u32] = &[0o040_000, 0o160_000];

/// The mode bits that carry the type of an index entry.
const TYPE_MASK: u32 = 0o170_000;

/// Whether a byte is a slash.
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// The paths of the snapshot that are never left out,
/// as repository paths:
/// every directory above a tracked file,
/// and every tracked entry that is itself a directory (a gitlink).
pub(crate) fn tracked_paths(source: &SnapshotSource) -> Result<HashSet<Vec<u8>>, String> {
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

/// The registered nested worktrees that are ordinary directories in the stage
/// and hold no tracked content,
/// or the refusal naming the tracked path when one does.
/// The destination this add fills is no nested worktree,
/// so a resumed add whose registration already stands leaves its own underlay to the walk.
pub(crate) fn protected_nested_copies(
    source: &SnapshotSource,
    stage: &Path,
    destination: &Path,
    tracked: &HashSet<Vec<u8>>,
) -> Result<Vec<PathBuf>, String> {
    let mut nested_copies: Vec<PathBuf> = Vec::new();
    let destination_relative: Option<&Path> = destination.strip_prefix(source.root.as_path()).ok();
    for nested in &source.nested {
        let Ok(relative) = nested.strip_prefix(source.root.as_path()) else {
            continue;
        };
        // The slot this add is filling is the destination, not another worktree inside the source.
        if Some(relative) == destination_relative {
            continue;
        }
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
    return Ok(nested_copies);
}

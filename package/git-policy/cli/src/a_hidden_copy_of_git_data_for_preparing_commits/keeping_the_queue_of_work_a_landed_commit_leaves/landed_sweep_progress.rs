//! What:
//!  The worktrees one landed sweep has already looked at,
//!  kept beside the sweep's own record.
//! Why:
//!   A sweep that stops when its wait ends must not begin again at the first worktree:
//!  the next try goes on with the worktrees that are left,
//!  so a slow worktree costs one turn and every sweep ends after some tries.
//!  The list lives under the common Git directory,
//!  so a later try of the same item,
//!  in the same service or another one,
//!  finds what the earlier try looked at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const looked = lookedAtWorktrees(commonDir, id);
//! await markWorktreeLookedAt(commonDir, id, worktree);
//! ```

/// Import the reader of kept names a release may have spelled differently.
/// What:
///  `path_for_reading` turns a folder name under the common Git directory into the path this release reads.
/// Why:
///  The sweep records and their progress live under names an earlier release may have moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathForReading } from '../kept_names_in_the_git_directories';
/// ```
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
/// Import the plain-file reader that refuses a named pipe and keeps exact bytes.
/// What:
///  `read_plain_text` opens only a plain file and returns its text.
/// Why:
///  A progress file is read by a later try of the service and must not be followed through a link or wait on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText } from '../plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the folder creator that makes a private directory and its parents.
/// What:
///  `create_private_directory_all` makes a folder readable and writable only by this account.
/// Why:
///  The progress file lives beside the sweep record in the common Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll } from '../private_storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the atomic replacement of a private record.
/// What:
///  `replace_private_file_unsynced` stages new bytes beside a record and publishes them over the old name in one rename.
/// Why:
///  A progress file rewritten after each worktree must stay whole for a service killed during the rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFileUnsynced } from '../private_storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the JSON path fields that keep exact bytes.
/// What:
///  `hex_of_path` and `path_of_hex` turn a path into hexadecimal bytes and back without losing a byte.
/// Why:
///  A worktree path may hold bytes that are not UTF-8,
///  and a line of the progress file must name the same directory the sweep looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hexOfPath, pathOfHex } from '../path_bytes_in_records';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  The functions read a borrowed common directory and build owned worktree paths for the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder in the common Git directory that holds one sweep record per id.
pub(crate) const LANDED_SWEEP_RECORD_DIRECTORY: &str = "monochromatic-git-policy-cli/landed-sweeps";

/// The suffix of the file that holds the worktrees one sweep looked at.
const PROGRESS_SUFFIX: &str = ".looked-at";

/// The file that holds the worktrees the sweep `id` already looked at.
fn progress_path(
    common_dir: &Path,
    id: &str,
) -> PathBuf {
    let directory: PathBuf = path_for_reading(common_dir, LANDED_SWEEP_RECORD_DIRECTORY);
    return directory.join(format!("{id}{PROGRESS_SUFFIX}"));
}

/// What:
///  The worktrees one sweep's earlier tries already looked at,
///  in the order they were recorded.
/// Why:
///  The next try skips them and goes on with the worktrees that are left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookedAtWorktrees(commonDir, id): string[]
/// ```
pub(crate) fn looked_at_worktrees(
    common_dir: &Path,
    id: &str,
) -> Vec<PathBuf> {
    let path: PathBuf = progress_path(common_dir, id);
    let text: String = match read_plain_text(path.as_path()) {
        Ok(read) => read,
        Err(_missing_or_unreadable) => return Vec::new(),
    };
    let mut looked: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        if let Some(worktree) = path_bytes::path_of_hex(line) {
            looked.push(worktree);
        }
    }
    return looked;
}

/// What:
///  Remember that `worktree` was looked at by the sweep `id`,
///  or answer why the list could not be written.
/// Why:
///  Progress is written before the look at the worktree,
///  so a worktree whose look outlasts the wait counts as its own turn and is not looked at again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function markWorktreeLookedAt(commonDir, id, worktree): Promise<void>
/// ```
pub(crate) fn mark_worktree_looked_at(
    common_dir: &Path,
    id: &str,
    worktree: &Path,
) -> Result<(), String> {
    let path: PathBuf = progress_path(common_dir, id);
    if let Some(directory) = path.parent()
        && let Err(error) = create_private_directory_all(directory)
    {
        return Err(format!(
            "the sweep progress folder {} cannot be made ({error})",
            directory.display()
        ));
    }
    let mut looked: Vec<PathBuf> = looked_at_worktrees(common_dir, id);
    if looked.iter().any(|known| return known == worktree) {
        return Ok(());
    }
    looked.push(worktree.to_path_buf());
    let mut text: String = String::new();
    for known in &looked {
        text.push_str(path_bytes::hex_of_path(known.as_path()).as_str());
        text.push('\n');
    }
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the sweep progress {} cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  How many times the sweep `id` may be tried before it is given up on:
///  the limit every item has,
///  plus one for each worktree it has already looked at.
/// Why:
///  A try that looked at a worktree made progress and must get another turn,
///  however many worktrees the sweep has,
///  while a try that looked at none still uses up the ordinary limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowed = maxTries + lookedAtWorktrees(commonDir, id).length;
/// ```
pub(crate) fn most_tries_for_a_sweep(
    common_dir: &Path,
    id: &str,
    max_tries: u32,
) -> u32 {
    let looked: u32 = u32::try_from(looked_at_worktrees(common_dir, id).len()).unwrap_or(u32::MAX);
    return max_tries.saturating_add(looked);
}

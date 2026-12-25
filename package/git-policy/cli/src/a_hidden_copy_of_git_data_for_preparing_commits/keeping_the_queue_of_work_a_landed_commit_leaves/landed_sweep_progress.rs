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
/// Import the lock-free appender.
/// What:
///  `append_entry` appends one whole block to a private file,
/// starting a fresh line after a torn one.
/// Why:
///  Progress is one line per worktree,
/// appended without reading and rewriting the whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendEntry } from '../log_lines_appended_without_a_lock';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_entry;
/// Import the unpinned log retention.
/// What:
///  `UNPINNED_LOG` keeps no extra generations of a log.
/// Why:
///  The progress list is removed with the sweep record and needs no history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNPINNED_LOG } from '../log_generations_kept_to_a_bound';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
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
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use std::path::{
    Path,
    PathBuf,
};

/// The folder in the common Git directory that holds one sweep record per id.
pub(crate) const LANDED_SWEEP_RECORD_DIRECTORY: &str = "monochromatic-git-policy-cli/landed-sweeps";

/// The suffix of the file that holds the worktrees one sweep looked at.
const PROGRESS_SUFFIX: &str = ".looked-at";

/// The marker at the end of every complete progress line,
/// so a line cut off by a crash is passed over even after a newline follows it.
const LINE_END: &str = " end";

/// The folder in the common Git directory that holds sweep records and progress lists.
fn progress_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, LANDED_SWEEP_RECORD_DIRECTORY);
}

/// The file that holds the worktrees the sweep `id` already looked at.
fn progress_path(
    common_dir: &Path,
    id: &str,
) -> PathBuf {
    return progress_directory(common_dir).join(format!("{id}{PROGRESS_SUFFIX}"));
}

/// Whether the sweep record `id` still stands beside its progress list.
fn record_stands(
    common_dir: &Path,
    id: &str,
) -> bool {
    return progress_directory(common_dir).join(id).is_file();
}

/// Add `worktree` unless `looked` already names it.
fn push_once(
    looked: &mut Vec<PathBuf>,
    worktree: PathBuf,
) {
    if !looked.iter().any(|known| return known == &worktree) {
        looked.push(worktree);
    }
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
    if !record_stands(common_dir, id) {
        forget_looked_at(common_dir, id);
        return Vec::new();
    }
    let path: PathBuf = progress_path(common_dir, id);
    let text: String = match read_plain_text(path.as_path()) {
        Ok(read) => read,
        Err(_missing_or_unreadable) => return Vec::new(),
    };
    let complete: &str = match text.rfind('\n') {
        Some(end) => &text[..=end],
        None => return Vec::new(),
    };
    let mut looked: Vec<PathBuf> = Vec::new();
    for line in complete.split('\n') {
        let Some(hex) = line.strip_suffix(LINE_END) else {
            continue;
        };
        if let Some(worktree) = path_bytes::path_of_hex(hex) {
            push_once(&mut looked, worktree);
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
    if !record_stands(common_dir, id) {
        forget_looked_at(common_dir, id);
        return Ok(());
    }
    let path: PathBuf = progress_path(common_dir, id);
    let mut line: String = path_bytes::hex_of_path(worktree);
    line.push_str(LINE_END);
    line.push('\n');
    return match append_entry(path.as_path(), line.as_bytes(), &UNPINNED_LOG) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the sweep progress {} cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Remove the progress list of the sweep `id`.
/// Why:
///  A progress list outlives no sweep record:
///  when the item is done or given up,
///  the list goes with its record.
///
pub(crate) fn forget_looked_at(
    common_dir: &Path,
    id: &str,
) {
    let path: PathBuf = progress_path(common_dir, id);
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_other) => {}
    }
}

/// What:
///  Remove one sweep's record and the progress list beside it.
/// Why:
///  When the item is done or given up nothing reads either again.
///
pub(crate) fn forget_sweep_record_and_progress(
    common_dir: &Path,
    id: &str,
) {
    let record: PathBuf = progress_directory(common_dir).join(id);
    match std::fs::remove_file(record.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_other) => {}
    }
    forget_looked_at(common_dir, id);
}

/// What:
///  Remove every progress list whose sweep record is gone.
/// Why:
///  A list whose record was removed would otherwise stay in the folder for good.
///
pub(crate) fn forget_looked_at_whose_record_is_gone(common_dir: &Path) {
    let directory: PathBuf = progress_directory(common_dir);
    let listing = match std::fs::read_dir(directory.as_path()) {
        Ok(listing) => listing,
        Err(_missing_or_unreadable) => return,
    };
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(PROGRESS_SUFFIX) else {
            continue;
        };
        if record_stands(common_dir, id) {
            continue;
        }
        let _removed: Result<(), std::io::Error> = std::fs::remove_file(entry.path());
    }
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

#[cfg(test)]
#[path = "landed_sweep_progress_tests.rs"]
mod tests;

pub(crate) fn allowed_tries(
    item: &WorkItem,
    max_tries: u32,
) -> u32 {
    if item.kind == WorkKind::LandedSweep {
        return most_tries_for_a_sweep(item.git_dir.as_path(), item.id().as_str(), max_tries);
    }
    return max_tries;
}

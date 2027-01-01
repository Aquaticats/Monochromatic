//! What:
//!  Whether a name appeared below the clone since the earlier questions were asked.
//! Why:
//!  The restore reuses the questions asked before the leave-out;
//!  a writer between them would add a path the clean removes and no list names,
//!  so a changed folder holding a name the questions and the capture did not name asks Git again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const changed = cloneChangedSinceQuestions(input, questions); // true asks Git again
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_when_a_clone_was_made::{
    read_when_now,
    why_change_times_cannot_say,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::StageQuestions;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_entries::listed_names;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Record a folder and every folder above it.
fn add_parent_folders(
    path: &[u8],
    folders: &mut HashSet<Vec<u8>>,
) {
    let mut end: usize = path.len();
    while let Some(at) = path[..end].iter().rposition(is_slash) {
        folders.insert(path[..at].to_vec());
        end = at;
    }
}

/// Whether one questions list names `path`,
/// a folder holding it,
/// or a folder below it.
fn a_question_path_names(
    path: &[u8],
    listed: &[Vec<u8>],
) -> bool {
    for one in listed {
        let trimmed: &[u8] = one.strip_suffix(b"/").unwrap_or(one.as_slice());
        if trimmed == path
            || (trimmed.starts_with(path) && trimmed.get(path.len()) == Some(&b'/'))
            || (path.starts_with(trimmed) && path.get(trimmed.len()) == Some(&b'/'))
        {
            return true;
        }
    }
    return false;
}

/// Whether `path` stood in the clone when the earlier questions were asked.
fn path_was_known(
    path: &[u8],
    input: &FillInput<'_>,
    questions: &StageQuestions,
) -> bool {
    if path == b".git" || path.starts_with(b".git/") {
        return true;
    }
    let trash: &[u8] = TRASH_PARENT.as_bytes();
    if path == trash
        || (trash.starts_with(path) && trash.get(path.len()) == Some(&b'/'))
        || (path.starts_with(trash) && path.get(trash.len()) == Some(&b'/'))
    {
        return true;
    }
    let entries = input.capture.entries.as_slice();
    let mut low: usize = 0;
    let mut high: usize = entries.len();
    while low < high {
        let middle: usize = (low + high) / 2;
        if entries[middle].path.as_slice() < path {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    if let Some(next) = entries.get(low)
        && (next.path.as_slice() == path
            || (next.path.starts_with(path) && next.path.get(path.len()) == Some(&b'/')))
    {
        return true;
    }
    return a_question_path_names(path, &questions.untracked)
        || a_question_path_names(path, &questions.ignored);
}

/// One changed folder's names,
/// or none when the folder is unchanged or gone.
fn changed_folder_names(
    root: &std::fs::File,
    chain: &mut DirectoryChain,
    folder: &[u8],
    since: (i64, i64),
) -> Result<Option<Vec<std::ffi::OsString>>, String> {
    let shown: String = String::from_utf8_lossy(folder).into_owned();
    let components = match plain_components(Path::new(OsStr::from_bytes(folder))) {
        Ok(found) => found,
        Err(_unplanned) => return Err(String::from("a clone folder is not a plain path")),
    };
    let metadata: std::fs::Metadata = if folder.is_empty() {
        match root.metadata() {
            Ok(found) => found,
            Err(error) => return Err(format!("the clone root cannot be examined ({error})")),
        }
    } else {
        let Some((name, parents)) = components.split_last() else {
            return Ok(None);
        };
        let parent = match chain.directory(parents) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "{shown} cannot be reached without following a link ({error})"
                ));
            }
        };
        match entry_metadata_at(parent, name.as_os_str()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{shown} cannot be examined ({error})")),
        }
    };
    if (metadata.ctime(), metadata.ctime_nsec()) < since {
        return Ok(None);
    }
    let handle: &std::fs::File = if folder.is_empty() {
        root
    } else {
        match chain.directory(components.as_slice()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{shown} cannot be opened ({error})")),
        }
    };
    return match listed_names(handle) {
        Ok(names) => Ok(Some(names)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{shown} cannot be listed ({error})")),
    };
}

/// What:
///  Whether a name appeared below the clone since the earlier questions were asked.
/// Why:
///  Folders the leave-out moved away changed their parent's time too,
///  so a changed folder is only a reason to ask Git again when it holds a name
///  the questions and the capture did not name.
///  Ignored folders and untracked folders the questions collapsed are not looked into,
///  because the clean leaves the first and the writer walk already reads the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = parents(capture.paths, questions.untracked, questions.ignored);
/// return folders.some((folder) => changedSince(folder, askedAt) && readdir(folder).some((name) => !known(join(folder, name))));
/// ```
pub(crate) fn clone_changed_since_questions(
    input: &FillInput<'_>,
    questions: &StageQuestions,
) -> Result<bool, String> {
    let Some(asked) = questions.asked_at.as_ref() else {
        return Ok(true);
    };
    let Some(now) = read_when_now() else {
        return Ok(true);
    };
    if why_change_times_cannot_say(asked, &now).is_some() {
        return Ok(true);
    }
    let (Ok(seconds), Ok(nanoseconds)) = (
        i64::try_from(asked.realtime / 1_000_000_000),
        i64::try_from(asked.realtime % 1_000_000_000),
    ) else {
        return Ok(true);
    };
    let since: (i64, i64) = (seconds, nanoseconds);
    let mut folders: HashSet<Vec<u8>> = HashSet::new();
    folders.insert(Vec::new());
    for entry in &input.capture.entries {
        add_parent_folders(entry.path.as_slice(), &mut folders);
    }
    for path in &questions.untracked {
        add_parent_folders(path.as_slice(), &mut folders);
    }
    for path in &questions.ignored {
        let trimmed: &[u8] = path.strip_suffix(b"/").unwrap_or(path.as_slice());
        add_parent_folders(trimmed, &mut folders);
    }
    let root: std::fs::File = match open_root(input.clone_root) {
        Ok(found) => found,
        Err(error) => return Err(format!("the clone root cannot be opened ({error})")),
    };
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    for folder in folders {
        let Some(names) = changed_folder_names(&root, &mut chain, folder.as_slice(), since)? else {
            continue;
        };
        for name in names {
            let mut child: Vec<u8> = folder.clone();
            if !child.is_empty() {
                child.push(b'/');
            }
            child.extend_from_slice(name.as_bytes());
            if !path_was_known(child.as_slice(), input, questions) {
                eprintln!("DIAG unknown child {:?} in folder {:?}", String::from_utf8_lossy(child.as_slice()), String::from_utf8_lossy(&folder));
                return Ok(true);
            }
        }
    }
    return Ok(false);
}

//! Move each path written into the mounted clone since the capture into a new trash entry by one rename and say where it is;
//! the untracked list is the clean's so a file made between that list and `git clean` gets no second look.

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    read_link_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CapturedKind;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_trash::make_a_trash;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use super::add_fill_keep_the_writers_commit::{
    CommitFile,
    commit_files_of,
    same_as_commit,
    same_as_commit_at,
};
use super::add_fill_keep_the_writers_move::set_aside_one;
use super::add_fill_keep_the_writers_walk::holds_a_file;
use super::add_fill_keep_the_writers_walk::holds_an_ignored_path;
use super::add_fill_keep_the_writers_walk::walk_a_listed_folder;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The paths below the clone root whose facts differ from the capture,
/// or whose untracked bytes the clean removes,
/// skipping the source's own changes and the files the restore wrote.
fn differing_paths(
    input: &FillInput<'_>,
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, String> {
    let root: std::fs::File = open_root(input.clone_root)
        .map_err(|error| return format!("the clone root cannot be opened ({error})"))?;
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let format: ObjectFormat = if input.hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    // What: `LazyCell` runs the reading at the first path that differs, and never when none does.
    // Why:  an ordinary add finds no such path, and a commit names every tracked file of the repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let files; const commitFiles = () => files ??= commitFilesOf(input, format);
    // ```
    let commit_files: std::cell::LazyCell<HashMap<Vec<u8>, CommitFile>, _> =
        std::cell::LazyCell::new(|| return commit_files_of(input, format));
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in &input.capture.entries {
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            return Err(format!("{shown} is not a plain path"));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(format!("{shown} is not a plain path"));
        };
        let parent = match chain.directory(parents) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{shown} cannot be reached without following a link ({error})"
                ));
            }
        };
        let looked = entry_metadata_at(parent, name.as_os_str());
        if entry.kind == CapturedKind::Absent {
            if let Ok(meta) = &looked
                && !same_as_commit(
                    parent,
                    name.as_os_str(),
                    meta,
                    entry.path.as_slice(),
                    &commit_files,
                    format,
                )
            {
                paths.push(entry.path.clone());
            }
            continue;
        }
        let Ok(meta) = looked else {
            continue;
        };
        let kind: CapturedKind = if meta.file_type().is_symlink() {
            CapturedKind::Link
        } else if meta.file_type().is_file() {
            CapturedKind::Regular
        } else {
            paths.push(entry.path.clone());
            continue;
        };
        let link_target: Option<Vec<u8>> = if kind == CapturedKind::Link {
            read_link_at(parent, name.as_os_str())
                .ok()
                .map(|found| return found.as_os_str().as_bytes().to_vec())
        } else {
            None
        };
        let same: bool = kind == entry.kind
            && meta.len() == entry.size
            && (meta.mtime(), meta.mtime_nsec() as u32) == entry.mtime
            && (meta.ctime(), meta.ctime_nsec() as u32) == entry.ctime
            && ((meta.mode() & 0o100) != 0) == entry.executable
            && (kind != CapturedKind::Link
                || link_target.as_deref() == entry.link_target.as_deref());
        if !same
            && !same_as_commit(
                parent,
                name.as_os_str(),
                &meta,
                entry.path.as_slice(),
                &commit_files,
                format,
            )
        {
            paths.push(entry.path.clone());
        }
    }
    let baseline: Vec<Vec<u8>> = input
        .source
        .dirty
        .as_ref()
        .map(|dirty| return dirty.untracked.clone())
        .unwrap_or_default();
    for path in listed {
        if under_any(path.as_slice(), baseline.as_slice()) || paths.contains(path) {
            continue;
        }
        let candidates: Vec<Vec<u8>> = if holds_an_ignored_path(path.as_slice(), ignored) {
            walk_a_listed_folder(&root, path.as_slice(), ignored)?
        } else {
            vec![path.clone()]
        };
        for one in candidates {
            if !under_any(one.as_slice(), baseline.as_slice())
                && !paths.contains(&one)
                && holds_a_file(&root, one.as_slice())?
                && !same_as_commit_at(&root, one.as_slice(), &commit_files, format)
            {
                paths.push(one);
            }
        }
    }
    return Ok(paths);
}

/// Whether `path` equals a base or lies below it.
fn under_any(
    path: &[u8],
    bases: &[Vec<u8>],
) -> bool {
    return bases.iter().any(|base| {
        let trimmed: &[u8] = base.strip_suffix(b"/").unwrap_or(base.as_slice());
        return path == trimmed
            || (path.starts_with(trimmed) && path.get(trimmed.len()) == Some(&b'/'));
    });
}

/// Move each differing path into a new trash entry and say where it went.
///
/// # Errors
/// A path cannot be examined,
/// a trash entry cannot be recorded,
/// or the rename fails;
/// the refusal names the path and the add ends before the restore writes anything.
pub(crate) fn set_aside_who_wrote(
    input: &FillInput<'_>,
    carried: Option<TrashManifest>,
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<Option<TrashManifest>, String> {
    let paths: Vec<Vec<u8>> = differing_paths(input, listed, ignored)?;
    if paths.is_empty() {
        return Ok(carried);
    }
    let Ok(root) = open_root(input.clone_root) else {
        return Err(String::from("the clone root cannot be opened"));
    };
    let mut manifest: TrashManifest = match carried {
        Some(found) => found,
        None => make_a_trash(&root, input.clone_root)?,
    };
    let claude: std::fs::File = open_directory_at(&root, OsStr::new(".claude"))
        .map_err(|error| return format!("the clone's .claude cannot be opened ({error})"))?;
    let parent: std::fs::File = open_directory_at(&claude, OsStr::new("cli-git-trash"))
        .map_err(|error| return format!("the trash parent cannot be opened ({error})"))?;
    let trash: std::fs::File = open_directory_at(&parent, OsStr::new(manifest.name.as_str()))
        .map_err(|error| return format!("the trash cannot be opened ({error})"))?;
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    for path in &paths {
        set_aside_one(
            (&trash, &mut manifest),
            &mut chain,
            input.clone_root,
            path.as_slice(),
        )?;
    }
    return Ok(Some(manifest));
}

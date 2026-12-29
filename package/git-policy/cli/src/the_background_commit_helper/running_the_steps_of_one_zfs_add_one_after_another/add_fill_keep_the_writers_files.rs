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
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    CapturedEntry,
    CapturedKind,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_trash::make_a_trash;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use super::add_fill_keep_the_writers_commit::{
    CommitFile,
    commit_files_of,
    same_as_commit_at,
};
use super::add_fill_keep_the_writers_move::set_aside_one;
use super::add_fill_keep_the_writers_walk::holds_a_file;
use super::add_fill_keep_the_writers_walk::holds_an_ignored_path;
use super::add_fill_keep_the_writers_walk::walk_a_listed_folder;
use super::add_fill_keep_the_writers_walk::written_below_inherited;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The paths below the clone root whose facts differ from the capture,
/// or whose untracked bytes the clean removes,
/// skipping the source's own changes.
fn differing_paths(
    input: &FillInput<'_>,
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, String> {
    let baseline: &[Vec<u8>] = match input.source.dirty.as_ref() {
        Some(dirty) => dirty.untracked.as_slice(),
        None => &[],
    };
    let mut paths: Vec<Vec<u8>> = differing_paths_between(
        (input.clone_root, input.inherited_from),
        input.capture.entries.as_slice(),
        baseline,
        listed,
        ignored,
    )?;
    // What: the restore's own files stay in the worktree and are not set aside.
    // Why:  a file the restore wrote equals the commit, and only a path that differs from the commit may be somebody's write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = input.hashLength === 32 ? ObjectFormat.Sha256 : ObjectFormat.Sha1;
    // const files = commitFilesOf(input, format);
    // paths = paths.filter((path) => !sameAsCommitAt(root, path, files, format));
    // ```
    let format: ObjectFormat = if input.hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let commit_files: HashMap<Vec<u8>, CommitFile> = commit_files_of(input, format);
    if let Ok(root) = open_root(input.clone_root) {
        let mut kept: Vec<Vec<u8>> = Vec::new();
        for path in paths {
            if !same_as_commit_at(&root, path.as_slice(), &commit_files, format) {
                kept.push(path);
            }
        }
        paths = kept;
    }
    return Ok(paths);
}

/// The paths below `clone_root` whose facts differ from `capture`,
/// or whose untracked bytes the clean removes,
/// skipping the source's own changes.
fn differing_paths_between(
    (clone_root, inherited_from): (&Path, &[&Path]),
    capture: &[CapturedEntry],
    baseline: &[Vec<u8>],
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, String> {
    let root: std::fs::File = match open_root(clone_root) {
        Ok(found) => found,
        Err(error) => return Err(format!("the clone root cannot be opened ({error})")),
    };
    // A place that cannot be opened tells nothing, and what no place can tell counts as written.
    let mut origins: Vec<std::fs::File> = Vec::new();
    for path in inherited_from {
        if let Ok(opened) = open_root(path) {
            origins.push(opened);
        }
    }
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in capture {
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
            if looked.is_ok() {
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
            match read_link_at(parent, name.as_os_str()) {
                Ok(found) => Some(found.as_os_str().as_bytes().to_vec()),
                Err(_unreadable) => None,
            }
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
        if !same {
            paths.push(entry.path.clone());
        }
    }
    let mut seen: std::collections::HashSet<Vec<u8>> = paths.iter().cloned().collect();
    for path in listed {
        if seen.contains(path) {
            continue;
        }
        if under_any(path.as_slice(), baseline) {
            let written: Vec<Vec<u8>> =
                written_below_inherited(&root, origins.as_slice(), path.as_slice(), ignored)?;
            for one in written {
                if seen.insert(one.clone()) {
                    paths.push(one);
                }
            }
            continue;
        }
        let candidates: Vec<Vec<u8>> = if holds_an_ignored_path(path.as_slice(), ignored) {
            walk_a_listed_folder(&root, path.as_slice(), ignored)?
        } else {
            vec![path.clone()]
        };
        for one in candidates {
            if !under_any(one.as_slice(), baseline)
                && !seen.contains(&one)
                && holds_a_file(&root, one.as_slice())?
                && seen.insert(one.clone())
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
    for base in bases {
        let trimmed: &[u8] = base.strip_suffix(b"/").unwrap_or(base.as_slice());
        if path == trimmed || (path.starts_with(trimmed) && path.get(trimmed.len()) == Some(&b'/'))
        {
            return true;
        }
    }
    return false;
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
    return set_aside_paths(input.clone_root, carried, paths.as_slice());
}

/// Move each path of `paths` into a new trash entry under `clone_root` and say where it went.
fn set_aside_paths(
    clone_root: &Path,
    carried: Option<TrashManifest>,
    paths: &[Vec<u8>],
) -> Result<Option<TrashManifest>, String> {
    if paths.is_empty() {
        return Ok(carried);
    }
    let Ok(root) = open_root(clone_root) else {
        return Err(String::from("the clone root cannot be opened"));
    };
    let mut manifest: TrashManifest = match carried {
        Some(found) => found,
        None => make_a_trash(&root, clone_root)?,
    };
    let claude: std::fs::File = match open_directory_at(&root, OsStr::new(".claude")) {
        Ok(found) => found,
        Err(error) => return Err(format!("the clone's .claude cannot be opened ({error})")),
    };
    let parent: std::fs::File = match open_directory_at(&claude, OsStr::new("cli-git-trash")) {
        Ok(found) => found,
        Err(error) => return Err(format!("the trash parent cannot be opened ({error})")),
    };
    let trash: std::fs::File = match open_directory_at(&parent, OsStr::new(manifest.name.as_str()))
    {
        Ok(found) => found,
        Err(error) => return Err(format!("the trash cannot be opened ({error})")),
    };
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    for path in paths {
        set_aside_one(
            (&trash, &mut manifest),
            &mut chain,
            clone_root,
            path.as_slice(),
        )?;
    }
    return Ok(Some(manifest));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_keep_the_writers_files_tests.rs"]
mod tests;

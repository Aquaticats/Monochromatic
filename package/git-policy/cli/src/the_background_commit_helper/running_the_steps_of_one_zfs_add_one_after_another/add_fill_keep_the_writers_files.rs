//! Move each path written into the mounted clone since the capture into a new trash entry by one rename and say where it is;
//! an untracked path the clone took over from the snapshot or the checkout is nobody's write and stays for the clean.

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
    TheCommitCheckedOut,
    same_as_commit,
    same_as_commit_at,
};
use super::add_fill_keep_the_writers_move::set_aside_one;
use super::add_fill_keep_the_writers_walk::written_below_inherited;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// What:
///  What a look at the clone found against its capture:
///  the paths to set aside,
///  and whether every tracked file still stands as it was captured or as the commit has it.
/// Why:
///  A tracked file that was changed is moved away,
///  and one that was deleted is not there,
///  so the reset has to write both again,
///  whatever Git answered about the tracked files before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatDiffers = { paths: Uint8Array[]; trackedFilesStand: boolean };
/// ```
pub(super) struct WhatDiffers {
    /// The paths to set aside.
    pub(super) paths: Vec<Vec<u8>>,
    /// Whether no tracked file was changed or deleted since the capture.
    pub(super) tracked_files_stand: bool,
}

/// The paths below the clone root whose facts differ from the capture,
/// or whose untracked bytes the clean removes,
/// skipping the files the restore wrote and the entries the clone took over from its origins.
fn differing_paths(
    input: &FillInput<'_>,
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<WhatDiffers, String> {
    let format: ObjectFormat = if input.hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    return differing_paths_between(
        (input.clone_root, input.inherited_from),
        &TheCommitCheckedOut::of(input.common_dir, input.capture.head.as_str(), format),
        input.capture.entries.as_slice(),
        listed,
        ignored,
    );
}

/// The paths below `clone_root` whose facts differ from `capture`,
/// or whose untracked bytes the clean removes,
/// skipping the files the restore wrote and the entries the clone took over from its origins.
fn differing_paths_between(
    (clone_root, inherited_from): (&Path, &[&Path]),
    commit: &TheCommitCheckedOut<'_>,
    capture: &[CapturedEntry],
    listed: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<WhatDiffers, String> {
    let root: std::fs::File = open_root(clone_root)
        .map_err(|error| return format!("the clone root cannot be opened ({error})"))?;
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
    let mut tracked_files_stand: bool = true;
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
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracked_files_stand = tracked_files_stand && entry.kind == CapturedKind::Absent;
                continue;
            }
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
                    commit,
                )
            {
                paths.push(entry.path.clone());
            }
            continue;
        }
        let Ok(meta) = looked else {
            tracked_files_stand = false;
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
                commit,
            )
        {
            paths.push(entry.path.clone());
        }
    }
    // Each path named so far is a tracked one that no longer holds what it held.
    tracked_files_stand = tracked_files_stand && paths.is_empty();
    let mut seen: std::collections::HashSet<Vec<u8>> = paths.iter().cloned().collect();
    for path in listed {
        if seen.contains(path) {
            continue;
        }
        let written: Vec<Vec<u8>> =
            written_below_inherited(&root, origins.as_slice(), path.as_slice(), ignored)?;
        for one in written {
            if !same_as_commit_at(&root, one.as_slice(), commit) && seen.insert(one.clone()) {
                paths.push(one);
            }
        }
    }
    return Ok(WhatDiffers {
        paths,
        tracked_files_stand,
    });
}

/// Move each differing path into a new trash entry and say where it went;
/// the second value says whether every tracked file still stands.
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
) -> Result<(Option<TrashManifest>, bool), String> {
    let found: WhatDiffers = differing_paths(input, listed, ignored)?;
    let kept: Option<TrashManifest> =
        set_aside_paths(input.clone_root, carried, found.paths.as_slice())?;
    return Ok((kept, found.tracked_files_stand));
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
    let claude: std::fs::File = open_directory_at(&root, OsStr::new(".claude"))
        .map_err(|error| return format!("the clone's .claude cannot be opened ({error})"))?;
    let parent: std::fs::File = open_directory_at(&claude, OsStr::new("cli-git-trash"))
        .map_err(|error| return format!("the trash parent cannot be opened ({error})"))?;
    let trash: std::fs::File = open_directory_at(&parent, OsStr::new(manifest.name.as_str()))
        .map_err(|error| return format!("the trash cannot be opened ({error})"))?;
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

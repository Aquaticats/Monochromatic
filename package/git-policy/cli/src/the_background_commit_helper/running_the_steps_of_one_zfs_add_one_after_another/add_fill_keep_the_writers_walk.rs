//! Walk a listed folder that holds an ignored path,
//! without following a link:
//! leave out every ignored path and what is below it;
//! take each other file and link as its own path;
//! and take each folder with no ignored path below it whole.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Whether `path` is an ignored path or lies below an ignored path.
pub(crate) fn is_ignored_path(
    path: &[u8],
    ignored: &[Vec<u8>],
) -> bool {
    return ignored.iter().any(|one| {
        let base: &[u8] = one.strip_suffix(b"/").unwrap_or(one.as_slice());
        return path == base || (path.starts_with(base) && path.get(base.len()) == Some(&b'/'));
    });
}

/// Whether an ignored path is `path` itself or lies below it.
pub(crate) fn holds_an_ignored_path(
    path: &[u8],
    ignored: &[Vec<u8>],
) -> bool {
    return ignored.iter().any(|one| {
        let base: &[u8] = one.strip_suffix(b"/").unwrap_or(one.as_slice());
        return path == base || (base.starts_with(path) && base.get(path.len()) == Some(&b'/'));
    });
}

/// The paths to set aside inside `folder`,
/// a listed folder that holds an ignored path.
///
/// # Errors
/// The folder cannot be walked without following a link,
/// cannot be listed,
/// or an entry cannot be examined.
pub(crate) fn walk_a_listed_folder(
    root: &std::fs::File,
    folder: &[u8],
    ignored: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, String> {
    let Ok(mut chain) = DirectoryChain::new(root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let mut stack: Vec<Vec<u8>> = vec![folder.to_vec()];
    let mut paths: Vec<Vec<u8>> = Vec::new();
    while let Some(at) = stack.pop() {
        let shown: String = String::from_utf8_lossy(at.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(at.as_slice()))) else {
            return Err(format!("{shown} is not a plain path"));
        };
        let parent = match chain.directory(&names) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{shown} cannot be walked without following a link ({error})"
                ));
            }
        };
        let entries = match crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_entries::listed_names(
            parent,
        ) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{shown} cannot be listed ({error})")),
        };
        for name in entries {
            let mut child: Vec<u8> = at.clone();
            child.push(b'/');
            child.extend_from_slice(name.as_os_str().as_bytes());
            if is_ignored_path(child.as_slice(), ignored) {
                continue;
            }
            let child_shown: String = String::from_utf8_lossy(child.as_slice()).into_owned();
            let meta = match entry_metadata_at(parent, name.as_os_str()) {
                Ok(found) => found,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("{child_shown} cannot be examined ({error})")),
            };
            if meta.file_type().is_dir() {
                if holds_an_ignored_path(child.as_slice(), ignored) {
                    stack.push(child);
                } else {
                    paths.push(child);
                }
            } else {
                paths.push(child);
            }
        }
    }
    return Ok(paths);
}

/// What:
///  The paths at and below `start` whose facts no place in `origins` holds,
///  leaving ignored paths alone and an inherited folder to the clean.
/// Why:
///  A clone begins with the snapshot's files and keeps their inode numbers,
///  sizes and times,
///  and so do the files of the checkout until somebody changes them,
///  so a path no origin holds,
///  or with a fact moved,
///  was written during the add;
///  what no origin can tell counts as written.
///  Every entry is examined once in the clone and at most once in each origin,
///  and `DirectoryChain` holds at most its own bound of directories open.
///
/// # Errors
/// A clone path cannot be reached without following a link,
/// a clone folder cannot be listed,
/// or a clone entry cannot be examined.
pub(crate) fn written_below_inherited(
    clone_root: &std::fs::File,
    origins: &[std::fs::File],
    start: &[u8],
    ignored: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, String> {
    let Ok(mut chain) = DirectoryChain::new(clone_root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let mut origin_chains: Vec<DirectoryChain<'_>> = Vec::new();
    for origin in origins {
        if let Ok(opened) = DirectoryChain::new(origin) {
            origin_chains.push(opened);
        }
    }
    let mut stack: Vec<Vec<u8>> = vec![start.to_vec()];
    let mut written: Vec<Vec<u8>> = Vec::new();
    while let Some(at) = stack.pop() {
        if is_ignored_path(at.as_slice(), ignored) {
            continue;
        }
        let shown: String = String::from_utf8_lossy(at.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(at.as_slice()))) else {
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
        let meta = match entry_metadata_at(parent, name.as_os_str()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{shown} cannot be examined ({error})")),
        };
        let mut inherited: bool = false;
        for origin in &mut origin_chains {
            // An origin that does not hold the path tells nothing about it, and the next one is asked.
            let Ok(folder) = origin.directory(parents) else {
                continue;
            };
            let Ok(found) = entry_metadata_at(folder, name.as_os_str()) else {
                continue;
            };
            if is_the_inherited_entry(&meta, &found) {
                inherited = true;
                break;
            }
        }
        if meta.file_type().is_dir() {
            if inherited || holds_an_ignored_path(at.as_slice(), ignored) {
                let folder = match chain.directory(&names) {
                    Ok(found) => found,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => {
                        return Err(format!(
                            "{shown} cannot be walked without following a link ({error})"
                        ));
                    }
                };
                let entries = match crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_entries::listed_names(folder) {
                    Ok(found) => found,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(format!("{shown} cannot be listed ({error})")),
                };
                for child_name in entries {
                    let mut child: Vec<u8> = at.clone();
                    child.push(b'/');
                    child.extend_from_slice(child_name.as_os_str().as_bytes());
                    stack.push(child);
                }
            } else if holds_a_file(clone_root, at.as_slice())? {
                written.push(at);
            }
            continue;
        }
        if !inherited {
            written.push(at);
        }
    }
    return Ok(written);
}

/// Whether `met` in the clone is the entry `origin` still shows:
/// a folder is one whenever both are folders,
/// because its times move with what is made in it;
/// a file or a link has to be the same object with the same size,
/// times and execute bit.
fn is_the_inherited_entry(
    met: &std::fs::Metadata,
    origin: &std::fs::Metadata,
) -> bool {
    if met.file_type() != origin.file_type() {
        return false;
    }
    if met.file_type().is_dir() {
        return true;
    }
    return met.ino() == origin.ino()
        && met.len() == origin.len()
        && (met.mtime(), met.mtime_nsec()) == (origin.mtime(), origin.mtime_nsec())
        && (met.ctime(), met.ctime_nsec()) == (origin.ctime(), origin.ctime_nsec())
        && ((met.mode() & 0o100) != 0) == ((origin.mode() & 0o100) != 0);
}

/// Whether `path` is a file or a link,
/// or a folder with one anywhere below it.
/// A folder of nothing but folders holds nothing a person wrote:
/// Git names such a folder of the checkout as untracked,
/// its clean removes it,
/// and nothing is lost.
/// The look ends at the first file.
///
/// # Errors
/// The path cannot be reached without following a link,
/// a folder cannot be listed,
/// or an entry cannot be examined.
pub(crate) fn holds_a_file(
    root: &std::fs::File,
    path: &[u8],
) -> Result<bool, String> {
    let Ok(mut chain) = DirectoryChain::new(root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let mut stack: Vec<Vec<u8>> = vec![path.to_vec()];
    while let Some(at) = stack.pop() {
        let shown: String = String::from_utf8_lossy(at.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(at.as_slice()))) else {
            return Err(format!("{shown} is not a plain path"));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(format!("{shown} is not a plain path"));
        };
        let looked = chain
            .directory(parents)
            .and_then(|parent| return entry_metadata_at(parent, name.as_os_str()));
        match looked {
            Ok(meta) if meta.file_type().is_dir() => {}
            Ok(_file) => return Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{shown} cannot be examined ({error})")),
        }
        let listed = chain.directory(&names).and_then(|folder| {
            return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_entries::listed_names(folder);
        });
        let entries = match listed {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{shown} cannot be listed ({error})")),
        };
        for entry in entries {
            let mut child: Vec<u8> = at.clone();
            child.push(b'/');
            child.extend_from_slice(entry.as_os_str().as_bytes());
            stack.push(child);
        }
    }
    return Ok(false);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_keep_the_writers_walk_tests.rs"]
mod tests;

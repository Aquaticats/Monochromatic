//! What:
//! The copy of one dependency tree into the destination,
//! with directory safety,
//! link rewriting and regular-file modes.
//! Why:
//! It writes only below the destination and follows no link out of it while it writes.

/// Imports the owned operating-system text type.
use std::ffi::OsString;
/// Imports the file-system module for reading and writing both trees.
use std::fs;
/// Imports the byte-copy function for regular files.
use std::io;
/// Imports `OsStrExt`,
/// which lends a path's own bytes to the one cache rule.
use std::os::unix::ffi::OsStrExt as _;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the one cache rule `leaves-out` also uses.
use super::super::leaves_out::matches_cache_rule;
/// Imports the dependency folder name the workspace root and packages share.
use super::NODE_MODULES_NAME;
/// Imports the rule for which entries of a `node_modules` folder the copy takes.
use super::the_pnpm_entries_a_node_modules_holds::is_pnpm_entry_or_package;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Removes one folder whole without following a link inside it.
/// Why:
/// A folder this run filled is removed with every entry it holds and no traversal leaves the destination.
fn remove_tree(root: &Path) -> std::io::Result<()> {
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut folders: Vec<PathBuf> = Vec::new();
    while let Some(path) = pending.pop() {
        let metadata: fs::Metadata = fs::symlink_metadata(path.as_path())?;
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            folders.push(path.clone());
            for entry in fs::read_dir(path.as_path())? {
                pending.push(entry?.path());
            }
        } else {
            fs::remove_file(path.as_path())?;
        }
    }
    for folder in folders.iter().rev() {
        fs::remove_dir(folder.as_path())?;
    }
    return Ok(());
}

/// What:
/// Removes the folders this run filled whole,
/// then the parent folders it made while they are empty.
/// Why:
/// A failure halfway leaves nothing this run made behind,
/// while every path that stood before stays.
pub(super) fn remove_created(
    roots: &[PathBuf],
    parents: &[PathBuf],
) -> Option<PathBuf> {
    let mut failed: Option<PathBuf> = None;
    for root in roots.iter().rev() {
        if remove_tree(root.as_path()).is_err() && failed.is_none() {
            failed = Some(root.clone());
        }
    }
    if failed.is_none() {
        for parent in parents.iter().rev() {
            let _removed = fs::remove_dir(parent.as_path());
        }
    }
    return failed;
}

/// What:
/// Makes every folder of `destination` below `root` as a real folder,
/// refusing to pass through a link that leaves the destination or a file.
/// Why:
/// The command follows no link out of the destination while it writes.
pub(super) fn ensure_directory_in_destination(
    root: &Path,
    destination: &Path,
    made_parents: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let relative: &Path = destination.strip_prefix(root).map_err(|_error| {
        return format!(
            "the path {} lies outside the destination {}",
            shown_in_a_sentence(destination),
            shown_in_a_sentence(root)
        );
    })?;
    let mut current: PathBuf = root.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(part) = component else {
            continue;
        };
        current.push(part);
        match fs::symlink_metadata(current.as_path()) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    let resolved = fs::canonicalize(current.as_path()).map_err(|error| {
                        return format!(
                            "cannot resolve {}: {error}",
                            shown_in_a_sentence(current.as_path())
                        );
                    })?;
                    if !resolved.starts_with(root) || !resolved.is_dir() {
                        return Err(format!(
                            "the destination path {} leads outside the destination or is not a folder",
                            shown_in_a_sentence(current.as_path())
                        ));
                    }
                } else if !metadata.is_dir() {
                    return Err(format!(
                        "the destination path {} is not a folder",
                        shown_in_a_sentence(current.as_path())
                    ));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(current.as_path()).map_err(|create_error| {
                    return format!(
                        "cannot make {}: {create_error}",
                        shown_in_a_sentence(current.as_path())
                    );
                })?;
                if current != destination {
                    made_parents.push(current.clone());
                }
            }
            Err(error) => {
                return Err(format!(
                    "cannot read {}: {error}",
                    shown_in_a_sentence(current.as_path())
                ));
            }
        }
    }
    return Ok(());
}

/// What:
/// Copies one symbolic link,
/// rewriting a target inside the source and keeping an outside target.
/// Why:
/// A workspace link makes the build read the merged tree,
/// while a store link stays shared.
/// A dangling link keeps its own text and is said on one line.
fn copy_one_link(
    source_root: &Path,
    destination_root: &Path,
    from: &Path,
    to: &Path,
) -> Result<(), String> {
    let target: PathBuf = match fs::canonicalize(from) {
        Ok(resolved) => match resolved.strip_prefix(source_root) {
            Ok(inside) => destination_root.join(inside),
            Err(_) => resolved,
        },
        Err(_) => {
            let raw: PathBuf = fs::read_link(from).map_err(|error| {
                return format!(
                    "cannot read the link {}: {error}",
                    shown_in_a_sentence(from)
                );
            })?;
            crate::notices::say(&format!(
                "chromapm package-links: dangling link {} -> {}",
                shown_in_a_sentence(to),
                shown_in_a_sentence(raw.as_path())
            ));
            raw
        }
    };
    std::os::unix::fs::symlink(target.as_path(), to).map_err(|error| {
        return format!("cannot make the link {}: {error}", shown_in_a_sentence(to));
    })?;
    return Ok(());
}

/// What:
/// Copies one regular file with its mode,
/// creating the destination file anew.
/// Why:
/// `create_new` refuses an existing destination path or a dangling link there,
/// so the write cannot follow a link out of the destination.
fn copy_regular_file(
    from: &Path,
    to: &Path,
    metadata: &fs::Metadata,
) -> Result<(), String> {
    let mut source_file: fs::File = fs::File::open(from).map_err(|error| {
        return format!("cannot open {}: {error}", shown_in_a_sentence(from));
    })?;
    let mut destination_file: fs::File = fs::File::options()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|error| {
            return format!("cannot make {}: {error}", shown_in_a_sentence(to));
        })?;
    io::copy(&mut source_file, &mut destination_file).map_err(|error| {
        return format!(
            "cannot copy {} to {}: {error}",
            shown_in_a_sentence(from),
            shown_in_a_sentence(to)
        );
    })?;
    fs::set_permissions(to, metadata.permissions()).map_err(|error| {
        return format!(
            "cannot set the mode of {}: {error}",
            shown_in_a_sentence(to)
        );
    })?;
    return Ok(());
}

/// What:
/// Copies one dependency directory recursively,
/// leaving out cache paths and every `--leave-out` path.
/// Why:
/// The build folder starts without the caches the source's own tools rebuild there.
pub(super) fn copy_dependencies(
    source_root: &Path,
    destination_root: &Path,
    relative_root: &Path,
    source: &Path,
    destination: &Path,
    leave_outs: &[PathBuf],
) -> Result<(), String> {
    let entries = fs::read_dir(source).map_err(|error| {
        return format!("cannot list {}: {error}", shown_in_a_sentence(source));
    })?;
    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            return format!(
                "cannot read an entry of {}: {error}",
                shown_in_a_sentence(source)
            );
        })?;
        let name: OsString = entry.file_name();
        let inside_node_modules: bool =
            relative_root.file_name().and_then(std::ffi::OsStr::to_str) == Some(NODE_MODULES_NAME);
        if inside_node_modules && !is_pnpm_entry_or_package(name.as_bytes()) {
            continue;
        }
        let relative: PathBuf = relative_root.join(name.as_os_str());
        let mut left_out: bool = matches_cache_rule(relative.as_os_str().as_bytes());
        for leave_out in leave_outs {
            if relative == *leave_out {
                left_out = true;
            }
        }
        if left_out {
            continue;
        }
        let from: PathBuf = entry.path();
        let to: PathBuf = destination.join(name.as_os_str());
        let metadata = fs::symlink_metadata(from.as_path()).map_err(|error| {
            return format!(
                "cannot stat {}: {error}",
                shown_in_a_sentence(from.as_path())
            );
        })?;
        if metadata.file_type().is_symlink() {
            copy_one_link(source_root, destination_root, from.as_path(), to.as_path())?;
        } else if metadata.is_dir() {
            fs::create_dir(to.as_path()).map_err(|error| {
                return format!("cannot make {}: {error}", shown_in_a_sentence(to.as_path()));
            })?;
            copy_dependencies(
                source_root,
                destination_root,
                relative.as_path(),
                from.as_path(),
                to.as_path(),
                leave_outs,
            )?;
        } else if metadata.is_file() {
            copy_regular_file(from.as_path(), to.as_path(), &metadata)?;
        }
    }
    return Ok(());
}

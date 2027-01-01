//! What:
//! The folders of the source that hold packages,
//! read from the workspace file,
//! and the normalization of every `--leave-out` path.
//! Why:
//! The Git program's build folder needs the same packages pnpm works with,
//! and a leave-out path must stay relative to the source root.

/// Imports the owned operating-system text type and its borrowed sibling.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module for reading the source tree.
use std::fs;
/// Imports the borrowed and owned path types and the path component type.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Imports the parsed workspace file type.
use monochromatic_catalog_specifier::WorkspaceCatalog;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Imports the constants and traversal names shared with the parent module.
use super::{
    MANIFEST_FILE_NAME,
    SKIPPED_TRAVERSAL_NAMES,
    WORKSPACE_FILE_NAME,
};

/// What:
/// Whether one path is an existing folder that is not a symbolic link.
/// Why:
/// The walk and the dependency roots must not follow a link out of the source.
pub(super) fn is_real_directory(path: &Path) -> bool {
    return match fs::symlink_metadata(path) {
        Ok(found) => found.file_type().is_dir(),
        Err(_) => false,
    };
}

/// What:
/// Normalizes one `--leave-out` path and refuses one that climbs out or names nothing.
/// Why:
/// Every leave-out is relative to the source root,
/// so a parent or root component could name outside it.
pub(super) fn normalized_leave_out(text: &str) -> Result<PathBuf, String> {
    let path: &Path = Path::new(text);
    let mut normalized: PathBuf = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "--leave-out {} climbs out of the source folder",
                    shown_in_a_sentence(path)
                ));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(format!(
            "--leave-out {} names no path below the source folder",
            shown_in_a_sentence(path)
        ));
    }
    return Ok(normalized);
}

/// What:
/// Finds every folder below `source` whose manifest the workspace file selects,
/// in sorted order.
/// Why:
/// The workspace patterns select packages at any depth,
/// never a fixed depth.
pub(super) fn package_directories(
    source: &Path,
    workspace: &WorkspaceCatalog,
) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let directory: PathBuf = source.join(relative.as_path());
        let entries = fs::read_dir(directory.as_path()).map_err(|error| {
            return format!(
                "cannot list {}: {error}",
                shown_in_a_sentence(directory.as_path())
            );
        })?;
        let mut children: Vec<PathBuf> = Vec::new();
        let mut holds_git: bool = false;
        let mut holds_manifest: bool = false;
        for entry_result in entries {
            let entry = entry_result.map_err(|error| {
                return format!(
                    "cannot read an entry of {}: {error}",
                    shown_in_a_sentence(directory.as_path())
                );
            })?;
            let name: OsString = entry.file_name();
            if name.as_os_str() == OsStr::new(MANIFEST_FILE_NAME) {
                holds_manifest = true;
                continue;
            }
            if name.as_os_str() == OsStr::new(".git") {
                holds_git = true;
                continue;
            }
            let child: PathBuf = relative.join(name.as_os_str());
            let Some(name_text) = name.to_str() else {
                continue;
            };
            let Some(child_text) = child.to_str() else {
                continue;
            };
            let reach = workspace.directory_reach(child_text);
            if !reach.could_hold_member {
                continue;
            }
            if reach.below_wildcard && SKIPPED_TRAVERSAL_NAMES.contains(&name_text) {
                continue;
            }
            if is_real_directory(entry.path().as_path()) {
                children.push(child);
            }
        }
        if !relative.as_os_str().is_empty() && holds_git {
            continue;
        }
        if holds_manifest && !relative.as_os_str().is_empty() {
            let manifest: PathBuf = relative.join(MANIFEST_FILE_NAME);
            if let Some(manifest_text) = manifest.to_str()
                && workspace.is_member(manifest_text)
            {
                found.push(relative.clone());
            }
        }
        pending.extend(children);
    }
    found.sort();
    return Ok(found);
}

/// What:
/// Reads the source's workspace file,
/// if there is one.
/// Why:
/// A source with no workspace file has only the root package's dependencies.
pub(super) fn workspace_of(source: &Path) -> Result<Option<WorkspaceCatalog>, String> {
    let path: PathBuf = source.join(WORKSPACE_FILE_NAME);
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(path.as_path())
            ));
        }
    };
    let catalog: WorkspaceCatalog = WorkspaceCatalog::from_yaml(bytes.as_slice())
        .map_err(|reason| return format!("could not read {WORKSPACE_FILE_NAME}: {reason}"))?;
    return Ok(Some(catalog));
}

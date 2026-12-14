//! What:
//! Where one version of a tool sits inside one toolchain root:
//! the directory that version owns (`version_dir_in`),
//! the file of one declared bin inside it (`bin_in`),
//! and the root's own `current` link (`current_in`).
//! Why:
//! A release archive and a cargo-managed tool are laid out differently,
//! and both roots are read the same way,
//! so every question about a copy's paths is asked here once instead of at each reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // where-a-versions-copy-sits-in-a-root.ts
//! function versionDirIn(root: string, tool: LockedTool, version: string): string | undefined
//! function binIn(directory: string, tool: LockedTool, bin: string): string | undefined
//! function currentIn(root: string, tool: LockedTool): string | undefined
//! ```

/// Imports `fs` from `std`,
/// the module that says whether a bin's file is there at all.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed path a caller hands in and the owned one answered.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the two questions about a cargo-managed tool's root from the cargo installs module,
/// the directory a version owns and the root's `current` link.
use super::super::cargo_installs::{
    current_link,
    version_directory,
};
/// Imports the two path searches from the layout module,
/// the directory a release archive's version owns and the file of a bin anywhere under it.
use super::super::layout::{
    find_bin_under,
    tool_install_dir,
};
/// Imports `LockedTool` from the toolchain model,
/// the record of a tool the lock names.
use super::super::model::LockedTool;
/// Imports `package_name` from the observe module,
/// which turns a lock row into the name a cargo-managed tool has in a root.
use super::super::observe::package_name;
/// Imports the two questions about a release archive's root from the published archive module,
/// its `current` link and whether the tool is one of its archives at all.
use super::super::published_archive::{
    current_link_of,
    is_published_archive,
};

/// The directory of `version` of the tool in `root`.
pub(super) fn version_dir_in(
    root: &Path,
    tool: &LockedTool,
    version: &str,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return tool_install_dir(root, &tool.declaration.id, version).ok();
    }
    return Some(version_directory(root, &package_name(tool), version));
}

/// The file of `bin` inside one version directory,
/// when the version holds it.
pub(super) fn bin_in(
    directory: &Path,
    tool: &LockedTool,
    bin: &str,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return find_bin_under(directory, bin);
    }
    let file: PathBuf = directory.join("bin").join(bin);
    if fs::metadata(&file).is_ok() {
        return Some(file);
    }
    return None;
}

/// The `current` link of the tool in `root`.
pub(super) fn current_in(
    root: &Path,
    tool: &LockedTool,
) -> Option<PathBuf> {
    if is_published_archive(tool) {
        return current_link_of(root, &tool.declaration.id).ok();
    }
    return Some(current_link(root, &package_name(tool)));
}

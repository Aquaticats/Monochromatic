//! What:
//! The `current` links beside the versions that `store prune` settles before it deletes any version:
//! a link that leads nowhere is repaired to the newest finished version this run keeps,
//! or removed when no version is left to point at.
//! Why:
//! An account's `~/.config/environment.d` names these links,
//! so a prune must never leave one leading nowhere;
//! and the version a link names is kept by the walk in `the_version_directories_under_the_toolchain_root`,
//! so the link normally still resolves to the version it named.
//! A foreign entry named `current` is not touched here,
//! because it is not a symbolic link beside the versions.

/// Imports the file system operations.
use std::fs;
/// Imports the owned path type.
use std::path::PathBuf;

/// Imports the version order the newest-finished choice uses.
use crate::version::compare_versions;
/// Imports the link name `current`.
use super::super::super::cargo_installs::CURRENT_LINK_NAME;
/// Imports the toolchain error type.
use super::super::super::error::ToolchainError;
/// Imports the link helpers of the tool whose variable names its folder.
use super::super::super::the_current_link_beside_versions::{
    point_current_link_at_version,
    remove_current_link,
    version_named_by_current_link,
};
/// Imports the copies the walk judges,
/// the finish question,
/// and the listed tool directories.
use super::super::the_version_directories_under_the_toolchain_root::{
    ListedVersionDirectories,
    the_copy_finished,
};
/// Imports what the known locks name,
/// which holds the programs a copy's finish is read by.
use super::super::what_the_known_locks_name::NamedByTheLocks;

/// What:
/// Whether `version` of `tool` is a finished copy this run keeps,
/// given the planned deletions of its directory.
/// Why:
/// A link may only be pointed at a finished version that this run does not delete.
fn finished_and_kept(
    tool: &ListedVersionDirectories,
    version: &str,
    planned_here: &[&str],
    bins: &[String],
) -> bool {
    if planned_here.contains(&version) {
        return false;
    }
    for listed in &tool.versions {
        if listed.name == version {
            let path: PathBuf = tool.directory.join(&listed.name);
            return the_copy_finished(&path, &listed.finish, bins);
        }
    }
    return false;
}

/// What:
/// Settles every `current` symlink beside the versions of the listed tool directories before deletions run.
/// Why:
/// The link must keep leading to the version it names when that version is kept,
/// and a link that already led nowhere,
/// or named a version this run removes,
/// is repaired to the newest finished version kept here,
/// or removed when none is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function settleCurrentLinks(listed: ListedVersionDirectories[], named: NamedByTheLocks, planned: [string, string, PathBuf][]): void {
///   for (const tool of listed) {
///     const link = join(tool.directory, 'current');
///     if (!isSymbolicLink(link)) continue;
///     const namedVersion = versionNamedByCurrentLink(tool.directory);
///     if (namedVersion === undefined) continue;
///     const plannedHere = planned.filter(([name]) => name === tool.name).map(([, version]) => version);
///     if (!plannedHere.includes(namedVersion) && exists(link)) continue;
///     const bins = named.copies.get(tool.name)?.bins ?? [];
///     const firstBin = bins[0] ?? '';
///     let chosen = finishedAndKept(tool, namedVersion, plannedHere, bins) ? namedVersion : undefined;
///     if (chosen === undefined) {
///       const candidates = tool.versions.filter((v) => finishedAndKept(tool, v.name, plannedHere, bins)).map((v) => v.name);
///       candidates.sort((a, b) => compareVersions(b, a));
///       chosen = candidates[0];
///     }
///     if (chosen !== undefined) pointCurrentLinkAtVersion(tool.directory, chosen, firstBin);
///     else removeCurrentLink(tool.directory);
///   }
/// }
/// ```
pub(super) fn settle_current_links(
    listed: &[ListedVersionDirectories],
    named: &NamedByTheLocks,
    planned: &[(String, String, PathBuf)],
) -> Result<(), ToolchainError> {
    for tool in listed {
        let link: PathBuf = tool.directory.join(CURRENT_LINK_NAME);
        let metadata = match fs::symlink_metadata(&link) {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        if !metadata.file_type().is_symlink() {
            continue;
        }
        let Some(named_version) = version_named_by_current_link(&tool.directory) else {
            continue;
        };
        let mut planned_here: Vec<&str> = Vec::new();
        for (name, version, _directory) in planned {
            if name == &tool.name {
                planned_here.push(version.as_str());
            }
        }
        if !planned_here.contains(&named_version.as_str()) && fs::metadata(&link).is_ok() {
            continue;
        }
        let bins: &[String] = named
            .copies
            .get(&tool.name)
            .map(|copies| return copies.bins.as_slice())
            .unwrap_or(&[]);
        let first_bin: &str = bins.first().map(String::as_str).unwrap_or("");
        let chosen: Option<String> =
            if finished_and_kept(tool, &named_version, &planned_here, bins) {
                Some(named_version)
            } else {
                let mut candidates: Vec<String> = Vec::new();
                for listed_version in &tool.versions {
                    if finished_and_kept(tool, &listed_version.name, &planned_here, bins) {
                        candidates.push(listed_version.name.clone());
                    }
                }
                candidates.sort_by(|left, right| return compare_versions(right, left));
                candidates.first().cloned()
            };
        match chosen {
            Some(version) => {
                point_current_link_at_version(&tool.directory, &version, first_bin)?;
            }
            None => {
                remove_current_link(&tool.directory)?;
            }
        }
    }
    return Ok(());
}

//! What:
//! The `current` link that stands beside the versions of each tool whose plan row declares an environment variable
//! naming the tool's own folder,
//! as `JAVA_HOME: "java/{version}"` and `ANDROID_HOME: "android-sdk/{version}"` do today.
//! Why:
//! An account's `~/.config/environment.d` can name `<toolchain root>/java/current`,
//! so the link must exist after an install,
//! point at the version the lock names and its home,
//! move in one step only after the new version is complete,
//! never move back to an older version while a newer one stands unless the older one is the only one left,
//! and stay beside the versions through every cleanup.
//! A directory or ordinary file named `current` that is not this link stays and is named in one warning line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-current-link-beside-versions.ts
//! export type LinkOutcome =
//!   | { kind: 'not-declared' }
//!   | { kind: 'linked'; version: string; target: string }
//!   | { kind: 'kept-newer'; named: string; wanted: string }
//!   | { kind: 'foreign-entry'; path: string; description: string }
//!   | { kind: 'version-not-installed'; version: string };
//! export function declaresItsVersionFolder(tool: LockedTool): boolean;
//! export function settleAfterInstall(root: string, tool: LockedTool): LinkOutcome;
//! export function versionNamedByCurrentLink(toolDirectory: string): string | undefined;
//! export function pointCurrentLinkAtVersion(toolDirectory: string, version: string, firstBin: string): void;
//! export function removeCurrentLink(toolDirectory: string): boolean;
//! ```

/// Imports the file-system operations.
use std::fs;
/// Imports the error kind that tells a missing name from one this account may not read.
use std::io::ErrorKind;
/// Imports the borrowed and owned path types.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Imports the version comparison every newest-wins rule uses.
use crate::version::compare_versions;
/// Imports the link name `current`.
use super::cargo_installs::CURRENT_LINK_NAME;
/// Imports the toolchain error type.
use super::error::ToolchainError;
/// Imports the one atomic link write every link uses.
use super::install_support::atomic_symlink;
/// Imports the path helpers this module asks.
use super::layout::{
    install_dir_name,
    tool_directory,
    tool_install_dir,
};
/// Imports the locked tool row.
use super::model::LockedTool;
/// Imports the archive helpers a finished copy is read by.
use super::published_archive::{
    first_bin_of_tool,
    is_finished,
    version_names,
};
/// Imports the tool home resolver the environment declaration uses.
use super::tool_env::tool_home;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What settling one tool's `current` link did.
/// Why:
/// A caller reports a foreign entry's one warning line and treats a placed link as silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkOutcome =
///   | { kind: 'not-declared' }
///   | { kind: 'linked'; version: string; target: PathBuf }
///   | { kind: 'kept-newer'; named: string; wanted: string }
///   | { kind: 'foreign-entry'; path: PathBuf; description: String }
///   | { kind: 'version-not-installed'; version: String };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CurrentLinkOutcome {
    /// The row declares no variable naming its own folder.
    NotDeclared,
    /// The link points at the locked version's home.
    Linked {
        /// The version the link names.
        version: String,
        /// The relative target the link carries.
        target: PathBuf,
    },
    /// A newer version stands and the link stays on it.
    KeptNewer {
        /// The version the link names.
        named: String,
        /// The older version the lock asked for.
        wanted: String,
    },
    /// A directory,
    /// ordinary file or foreign link named `current` stays untouched.
    ForeignEntry {
        /// The path that stays.
        path: PathBuf,
        /// What it is,
        /// for the one warning line.
        description: String,
    },
    /// The locked version's directory is not there yet.
    VersionNotInstalled {
        /// The version that was asked for.
        version: String,
    },
}

/// What:
/// Whether `tool`'s row declares at least one environment variable whose relative value names the tool's own version
/// folder,
/// as `java/<version>` or `android-sdk/<version>` does.
/// Why:
/// Only those rows have a folder an account's environment can name through `current`;
/// a literal value such as `RUSTUP_TOOLCHAIN` or a path naming another folder gets no link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaresItsVersionFolder(tool: LockedTool): boolean {
///   const folder = installDirName(tool.id);
///   return tool.env.some(([, value]) => value.split('/')[0] === folder && value.split('/')[1] === tool.version);
/// }
/// ```
pub fn declares_its_version_folder(tool: &LockedTool) -> bool {
    // What: the directory name the tool id becomes under the toolchain root.
    // Why: the row's relative value starts with that name.
    let folder: String = install_dir_name(&tool.declaration.id);
    for (_, value) in &tool.declaration.env {
        let mut segments = value.split('/');
        let first: Option<&str> = segments.next();
        let second: Option<&str> = segments.next();
        if first == Some(folder.as_str()) && second == Some(tool.version.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
/// The relative path inside `tool_directory` a link target names,
/// or `None` when it leaves that directory or the link is unreadable.
/// Why:
/// A link that points outside the tool's folder is a person's link and not this tool's,
/// so only a path made of plain components below the folder is read as ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativeTargetInside(toolDirectory: string, target: string): PathBuf | undefined {
///   const relative = target.startsWith('/') ? stripPrefix(target, toolDirectory) : target;
///   if (relative === undefined) return undefined;
///   if (relative.split('/').some((part) => part === '' || part === '.' || part === '..')) return undefined;
///   return relative;
/// }
/// ```
fn relative_target_inside(
    tool_directory: &Path,
    target: &Path,
) -> Option<PathBuf> {
    let relative: PathBuf = if target.is_absolute() {
        match target.strip_prefix(tool_directory) {
            Ok(stripped) => stripped.to_path_buf(),
            Err(_) => return None,
        }
    } else {
        target.to_path_buf()
    };
    let mut saw_a_name: bool = false;
    for component in relative.components() {
        // What: whether this component is one plain name, which is the only kind our link carries.
        // Why: `..`, `.`, a root or a prefix names another directory or no name at all.
        let is_a_name: bool = matches!(component, Component::Normal(_));
        if !is_a_name {
            return None;
        }
        saw_a_name = true;
    }
    if !saw_a_name {
        return None;
    }
    return Some(relative);
}

/// What:
/// The version directory name a `current` link names,
/// or `None` when there is no link or it points outside the tool's folder.
/// Why:
/// The prune keeps the version whose name this returns,
/// and a foreign link gives no version to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionNamedByCurrentLink(toolDirectory: string): string | undefined {
///   const target = readLink(join(toolDirectory, 'current'));
///   const relative = relativeTargetInside(toolDirectory, target);
///   return relative?.split('/')[0];
/// }
/// ```
pub fn version_named_by_current_link(tool_directory: &Path) -> Option<String> {
    let link: PathBuf = tool_directory.join(CURRENT_LINK_NAME);
    let target: PathBuf = fs::read_link(&link).ok()?;
    let relative: PathBuf = relative_target_inside(tool_directory, &target)?;
    let first: &std::ffi::OsStr = relative.components().next()?.as_os_str();
    let name: &str = first.to_str()?;
    if name.is_empty() {
        return None;
    }
    return Some(name.to_string());
}

/// What:
/// The relative target a link to `version`'s home carries,
/// measured from `tool_directory`.
/// Why:
/// The link resolves to the same directory the environment declaration names,
/// so `JAVA_HOME=<root>/java/current` names the JDK home and `ANDROID_HOME` names the SDK root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTargetForVersion(toolDirectory: string, version: string, firstBin: string): PathBuf {
///   const home = toolHome(join(toolDirectory, version), firstBin);
///   return stripPrefix(home, toolDirectory) ?? version;
/// }
/// ```
pub fn link_target_for_version(
    tool_directory: &Path,
    version: &str,
    first_bin: &str,
) -> PathBuf {
    let version_directory: PathBuf = tool_directory.join(version);
    let home: PathBuf = tool_home(&version_directory, first_bin);
    return match home.strip_prefix(tool_directory) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative.to_path_buf(),
        _ => PathBuf::from(version),
    };
}

/// What:
/// Every finished version directory of the tool,
/// newest first.
/// Why:
/// The only-version-left exception needs to know which finished versions stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishedVersions(root: string, tool: LockedTool): string[] {
///   return versionNames(root, tool.id).filter((name) => isFinished(join(root, tool.id, name), firstBinOfTool(tool)));
/// }
/// ```
fn finished_versions(
    toolchain_root: &Path,
    tool: &LockedTool,
) -> Vec<String> {
    let first_bin: &str = first_bin_of_tool(tool);
    let mut found: Vec<String> = Vec::new();
    for name in version_names(toolchain_root, &tool.declaration.id) {
        let Ok(directory) = tool_install_dir(toolchain_root, &tool.declaration.id, &name) else {
            continue;
        };
        if is_finished(&directory, first_bin) {
            found.push(name);
        }
    }
    return found;
}

/// What:
/// The kind of entry a `symlink_metadata` read found at `current`.
/// Why:
/// The one warning line names what is there instead of guessing.
fn description_of_entry(metadata: &fs::Metadata) -> String {
    let kind = metadata.file_type();
    if kind.is_dir() {
        return "a directory".to_string();
    }
    if kind.is_file() {
        return "a regular file".to_string();
    }
    return "an entry that is not a symbolic link".to_string();
}

/// What:
/// The one warning line for a foreign entry named `current` that stayed.
/// Why:
/// The requirement is one line that says the entry stays,
/// and a caller adds it to the report's warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foreignEntryWarning(path: PathBuf, description: string): string {
///   return `the path ${shownInASentence(path)} is ${description}, not the current link chromapm keeps, so it stays and no current link was made there`;
/// }
/// ```
pub fn foreign_entry_warning(
    path: &Path,
    description: &str,
) -> String {
    return format!(
        "the path {} is {description}, not the current link chromapm keeps, so it stays and no current link was made there",
        shown_in_a_sentence(path)
    );
}

/// What:
/// Settles the `current` link of `tool` after its locked version is installed or observed.
/// Why:
/// The link must lead to the locked version's home when it is first made,
/// must not be removed and recreated (the atomic rename replaces it in one step),
/// and must never move back to an older version while a newer finished copy stands,
/// unless the older version is the only finished copy left and the link names nothing that still exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function settleAfterInstall(root: string, tool: LockedTool): CurrentLinkOutcome {
///   if (!declaresItsVersionFolder(tool)) return { kind: 'not-declared' };
///   const toolDirectory = toolDirectory(root, tool.id);
///   const link = join(toolDirectory, 'current');
///   const entry = lstat(link);
///   if (entry && !entry.isSymbolicLink()) return { kind: 'foreign-entry', path: link, description: describe(entry) };
///   if (entry?.isSymbolicLink()) {
///     const target = readLink(link);
///     if (relativeTargetInside(toolDirectory, target) === undefined) return { kind: 'foreign-entry', path: link, description: 'a symbolic link that points outside the tool directory' };
///   }
///   const versionDirectory = join(toolDirectory, tool.version);
///   if (!isDirectory(versionDirectory)) return { kind: 'version-not-installed', version: tool.version };
///   const wantedTarget = linkTargetForVersion(toolDirectory, tool.version, firstBin);
///   const named = versionNamedByCurrentLink(toolDirectory);
///   if (named !== undefined && compareVersions(named, tool.version) > 0) {
///     const namedDirectory = join(toolDirectory, named);
///     if (isDirectory(namedDirectory) || exists(link)) return { kind: 'kept-newer', named, wanted: tool.version };
///     const left = finishedVersions(root, tool);
///     const onlyWanted = left.length === 1 && left[0] === tool.version;
///     if (!onlyWanted) return { kind: 'kept-newer', named, wanted: tool.version };
///   }
///   if (named === tool.version && readLink(link) === wantedTarget) return { kind: 'linked', version: tool.version, target: wantedTarget };
///   atomicSymlink(link, wantedTarget);
///   return { kind: 'linked', version: tool.version, target: wantedTarget };
/// }
/// ```
pub fn settle_after_install(
    toolchain_root: &Path,
    tool: &LockedTool,
) -> Result<CurrentLinkOutcome, ToolchainError> {
    if !declares_its_version_folder(tool) {
        return Ok(CurrentLinkOutcome::NotDeclared);
    }
    let directory: PathBuf = tool_directory(toolchain_root, &tool.declaration.id)?;
    let link: PathBuf = directory.join(CURRENT_LINK_NAME);
    match fs::symlink_metadata(&link) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            let target: PathBuf = match fs::read_link(&link) {
                Ok(target) => target,
                Err(error) => {
                    return Err(ToolchainError::failure(format!(
                        "cannot read the link {}: {error}",
                        shown_in_a_sentence(&link)
                    )));
                }
            };
            if relative_target_inside(&directory, &target).is_none() {
                return Ok(CurrentLinkOutcome::ForeignEntry {
                    path: link,
                    description: "a symbolic link that points outside the tool directory".to_string(),
                });
            }
        }
        Ok(metadata) => {
            return Ok(CurrentLinkOutcome::ForeignEntry {
                path: link,
                description: description_of_entry(&metadata),
            });
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot inspect {}: {error}",
                shown_in_a_sentence(&link)
            )));
        }
    }
    let version_directory: PathBuf =
        tool_install_dir(toolchain_root, &tool.declaration.id, &tool.version)?;
    if !version_directory.is_dir() {
        return Ok(CurrentLinkOutcome::VersionNotInstalled {
            version: tool.version.clone(),
        });
    }
    let first_bin: &str = first_bin_of_tool(tool);
    let wanted_target: PathBuf =
        link_target_for_version(&directory, &tool.version, first_bin);
    let named: Option<String> = version_named_by_current_link(&directory);
    if let Some(named_version) = named.as_deref()
        && compare_versions(named_version, &tool.version).is_gt()
    {
        let named_directory: PathBuf =
            tool_install_dir(toolchain_root, &tool.declaration.id, named_version)?;
        let named_still_there: bool =
            named_directory.is_dir() || fs::metadata(&link).is_ok();
        if !named_still_there {
            let left: Vec<String> = finished_versions(toolchain_root, tool);
            let only_wanted_left: bool =
                left.len() == 1 && left.first().is_some_and(|name| return name == &tool.version);
            if !only_wanted_left {
                return Ok(CurrentLinkOutcome::KeptNewer {
                    named: named_version.to_string(),
                    wanted: tool.version.clone(),
                });
            }
        } else {
            return Ok(CurrentLinkOutcome::KeptNewer {
                named: named_version.to_string(),
                wanted: tool.version.clone(),
            });
        }
    }
    let already_linked: bool = named.as_deref() == Some(tool.version.as_str())
        && fs::read_link(&link).ok().as_deref() == Some(wanted_target.as_path());
    if already_linked {
        return Ok(CurrentLinkOutcome::Linked {
            version: tool.version.clone(),
            target: wanted_target,
        });
    }
    atomic_symlink(&link, &wanted_target)?;
    return Ok(CurrentLinkOutcome::Linked {
        version: tool.version.clone(),
        target: wanted_target,
    });
}

/// What:
/// Points the `current` link of `tool_directory` at `version`'s home in one atomic rename.
/// Why:
/// The prune repairs or settles the link before it deletes versions,
/// and a run killed at any instruction leaves the old link or the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pointCurrentLinkAtVersion(toolDirectory: string, version: string, firstBin: string): void {
///   atomicSymlink(join(toolDirectory, 'current'), linkTargetForVersion(toolDirectory, version, firstBin));
/// }
/// ```
pub fn point_current_link_at_version(
    tool_directory: &Path,
    version: &str,
    first_bin: &str,
) -> Result<(), ToolchainError> {
    let link: PathBuf = tool_directory.join(CURRENT_LINK_NAME);
    let target: PathBuf = link_target_for_version(tool_directory, version, first_bin);
    atomic_symlink(&link, &target)?;
    return Ok(());
}

/// What:
/// Removes a `current` link that has no version left to name,
/// and reports whether one was removed.
/// Why:
/// The cleanup leaves no link that leads nowhere,
/// and a missing link is already the wanted state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeCurrentLink(toolDirectory: string): boolean {
///   try { unlinkSync(join(toolDirectory, 'current')); return true; } catch (error) { if (error.code === 'ENOENT') return false; throw error; }
/// }
/// ```
pub fn remove_current_link(tool_directory: &Path) -> Result<bool, ToolchainError> {
    let link: PathBuf = tool_directory.join(CURRENT_LINK_NAME);
    return match fs::remove_file(&link) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot remove {}: {error}",
            shown_in_a_sentence(&link)
        ))),
    };
}

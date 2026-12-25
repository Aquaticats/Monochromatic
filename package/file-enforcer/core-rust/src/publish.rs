//! What:
//!  Publish a plan's drift to the real filesystem,
//! file by file,
//! through hidden staging names.
//! Why:
//!  Each file is replaced atomically (written beside its target under a hidden name with its final mode,
//! then renamed),
//! so a reader never sees half a file;
//! atomicity is per file,
//! and a partial run reconverges on the next run.
//! Containment is rechecked at each mutation:
//! no ancestor may be a link,
//! whatever the plan saw earlier.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function publish(root: string, report: PlanReport, drifts: Drift[]): PublishOutcome
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Drift`,
/// `DriftReason` from `crate::drift`.
use crate::drift::{
    Drift,
    DriftReason,
};
/// Imports `parent_directory` from `crate::path_text`.
use crate::path_text::parent_directory;
/// Imports `PlanReport` from `crate::plan`.
use crate::plan::PlanReport;
/// Imports `EntryKind`,
/// `absolute`,
/// `ancestors_are_real_directories`,
/// `kind_of` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    absolute,
    ancestors_are_real_directories,
    kind_of,
    sha256_hex,
};
/// Imports `Observed`,
/// `Planned` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
};
/// Imports `Ordering` from `std::cmp`.
use std::cmp::Ordering;
/// Imports `BTreeMap` from `std::collections`.
///  `BTreeMap` is a sorted map from owned text to a value
/// (TS:
/// a `Map`,
/// iterated in key order).
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `Write` from `std::io`.
use std::io::Write;
/// Imports `OpenOptionsExt`,
/// `PermissionsExt` from `std::os::unix::fs`.
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
/// Imports `Path` from `std::path`.
use std::path::Path;

/// What:
///   The text every staging file's name contains,
/// `.fe-staging-`.
///   Names also start with `.` so Mise and Git tooling skip them.
/// Why:
///   A run killed between writing and renaming leaves such a file,
/// and the next run finds and removes it by this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STAGING_MARKER = '.fe-staging-';
/// ```
pub const STAGING_MARKER: &str = ".fe-staging-";

/// What:
///  What a publish changed,
/// by path,
/// and the state each changed path was left in.
/// Why:
///  The `done` event reports the counts and the lists,
/// while `watch` remembers what it wrote so it can tell its own write from a hand edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PublishOutcome = { written: string[]; modes: string[]; removed: string[]; states: Map<string, Observed> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PublishOutcome {
    /// Files created or replaced.
    pub written: Vec<String>,
    /// Files whose permission bits were repaired.
    pub modes: Vec<String>,
    /// Files and directories removed.
    pub removed: Vec<String>,
    /// The state each path this publish changed was left in,
    /// keyed by repo-relative path.
    pub states: BTreeMap<String, Observed>,
}

/// What:
///  Wrap an I/O failure as a diagnostic that names the path.
/// Why:
///  Every filesystem error in this module reads the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ioFailure(action: string, path: string, error: Error): Diagnostic
/// ```
fn io_failure(
    action: &str,
    path: &str,
    error: &std::io::Error,
) -> Diagnostic {
    let message = format!("cannot {action} {path}: {error}");
    return Diagnostic::new("io-failure", &message).with_path(path);
}

/// What:
///  Create the missing directories above `rel`,
/// checking each step is a real directory.
/// Why:
///  Creating a directory next to a planted link must not follow the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureParents(root: string, rel: string): void
/// ```
fn ensure_parents(
    root: &Path,
    rel: &str,
) -> Result<(), Diagnostic> {
    let segments: Vec<&str> = rel.split('/').collect();
    let mut current = root.to_path_buf();
    for segment in segments.iter().take(segments.len().saturating_sub(1)) {
        current.push(segment);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if kind_of(&metadata) != EntryKind::Directory {
                    let message = format!(
                        "{} is not a directory; refusing to write {rel} through it",
                        current.display()
                    );
                    return Err(Diagnostic::new("symlink-rejected", &message).with_path(rel));
                }
            }
            Err(_) => {
                if let Err(error) = fs::create_dir(&current) {
                    return Err(io_failure(
                        "create the directory",
                        &current.display().to_string(),
                        &error,
                    ));
                }
            }
        }
    }
    return Ok(());
}

/// What:
///  Replace one file atomically:
/// write a hidden sibling with the final mode,
/// then rename it over the target,
/// and return that final mode.
/// Why:
///  The rename is the only moment the target changes,
/// and the caller records the final mode as part of the state the watch left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceFile(root: string, rel: string, content: Uint8Array, mode?: number): number
/// ```
fn replace_file(
    root: &Path,
    rel: &str,
    content: &[u8],
    planned_mode: Option<u32>,
) -> Result<u32, Diagnostic> {
    ancestors_are_real_directories(root, rel)?;
    ensure_parents(root, rel)?;
    let target = absolute(root, rel);
    let existing_mode = match fs::symlink_metadata(&target) {
        Ok(metadata) if kind_of(&metadata) == EntryKind::File => {
            Some(metadata.permissions().mode() & 0o7777)
        }
        _ => None,
    };
    let final_mode = planned_mode.or(existing_mode).unwrap_or(0o644);
    let mut name = String::new();
    if let Some(file_name) = target.file_name() {
        name = file_name.to_string_lossy().to_string();
    }
    let staging = target.with_file_name(format!(".{name}{STAGING_MARKER}{}", std::process::id()));
    let _ = fs::remove_file(&staging);
    let mut file = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&staging)
    {
        Ok(file) => file,
        Err(error) => return Err(io_failure("create the staging file for", rel, &error)),
    };
    // Each step runs only if the one before it succeeded, so the first failure is the one reported.
    let mut synced = file.write_all(content);
    if synced.is_ok() {
        synced = file.set_permissions(fs::Permissions::from_mode(final_mode));
    }
    if synced.is_ok() {
        synced = file.sync_all();
    }
    if let Err(error) = synced {
        let _ = fs::remove_file(&staging);
        return Err(io_failure("write the staging file for", rel, &error));
    }
    if let Err(error) = fs::rename(&staging, &target) {
        let _ = fs::remove_file(&staging);
        return Err(io_failure("replace", rel, &error));
    }
    return Ok(final_mode);
}

/// What:
///  Order two drifts by path length,
/// longest first.
///  `Ordering` is the three-way result of a comparison (TS:
/// a negative,
/// zero or positive `number`).
///  `&&Drift` is a borrow of a borrowed drift,
/// the item type of the list being sorted.
/// Why:
///  A directory can only be removed after everything inside it,
/// so the deepest paths go first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longestPathFirst(left: Drift, right: Drift): number { return right.path.length - left.path.length; }
/// ```
fn longest_path_first(
    left: &&Drift,
    right: &&Drift,
) -> Ordering {
    return right.path.len().cmp(&left.path.len());
}

/// What:
///  Remove abandoned staging files left beside the paths this run will touch.
///  A staging file is `.{target}{STAGING_MARKER}{pid}` for one of this plan's drifted targets,
///  with a decimal process id.
/// Why:
///  A run killed between write and rename leaves a hidden file;
/// the next run cleans it,
/// and any other hidden file beside the outputs is not the tool's to delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanStaging(root: string, drifts: Drift[]): void
/// ```
fn clean_staging(
    root: &Path,
    drifts: &[Drift],
) {
    // What:     `BTreeMap<&str, Vec<String>>` is a map kept in key order, from a directory
    //           to the beginnings of the staging-file names to look for in it.
    //           The key borrows its text from the drift it came from.
    // Why:      One pass over the drifts gathers every directory's names.
    //           Going over all drifts again for each directory grew with directories times drifts
    //           (`tests/time_grows_linearly.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixesByDirectory = new Map<string, string[]>();
    // ```
    let mut prefixes_by_directory: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for drift in drifts {
        let name = match drift.path.rsplit_once('/') {
            Some((_, name)) => name,
            None => drift.path.as_str(),
        };
        // What:     `.entry(key).or_default()` finds the directory's list, making an empty one first
        //           when there is none, and `.push(x)` appends to it.
        // Why:      The target's staging files begin with this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (prefixesByDirectory.get(parent) ?? prefixesByDirectory.set(parent, []).get(parent)).push(prefix);
        // ```
        prefixes_by_directory
            .entry(parent_directory(&drift.path))
            .or_default()
            .push(format!(".{name}{STAGING_MARKER}"));
    }
    for (directory, prefixes) in prefixes_by_directory {
        let full = if directory.is_empty() {
            root.to_path_buf()
        } else {
            absolute(root, directory)
        };
        let Ok(reader) = fs::read_dir(&full) else {
            continue;
        };
        for entry in reader.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(pid) = prefixes
                .iter()
                .find_map(|prefix| return name.strip_prefix(prefix.as_str()))
            else {
                continue;
            };
            if !pid.is_empty()
                && pid
                    .chars()
                    .all(|character| return character.is_ascii_digit())
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// What:
///  Apply the drift:
/// writes and mode repairs first,
/// then file removals,
/// then directory removals deepest-first.
/// Why:
///  Ordering keeps a directory from being removed before its files,
/// and a replaced file never disappears first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publish(root: string, report: PlanReport, drifts: Drift[]): PublishOutcome
/// ```
pub fn publish(
    root: &Path,
    report: &PlanReport,
    drifts: &[Drift],
) -> Result<PublishOutcome, Diagnostic> {
    clean_staging(root, drifts);
    let mut outcome = PublishOutcome::default();
    for drift in drifts {
        let planned_mode = match report.view.overlay().get(&drift.path) {
            Some(Planned::File {
                mode,
                ..
            }) => *mode,
            _ => None,
        };
        match drift.reason {
            DriftReason::Missing | DriftReason::Content | DriftReason::ReplaceLink => {
                let content = drift.expected.clone().unwrap_or_default();
                // What: `final_mode` is the mode the renamed file now carries.
                // Why: The watch records it beside the content digest so a later mode edit by hand is still noticed.
                let final_mode = replace_file(root, &drift.path, &content, planned_mode)?;
                outcome.states.insert(
                    drift.path.clone(),
                    Observed::File {
                        digest: sha256_hex(&content),
                        mode: final_mode,
                    },
                );
                outcome.written.push(drift.path.clone());
            }
            DriftReason::Mode => {
                ancestors_are_real_directories(root, &drift.path)?;
                let mode = planned_mode.unwrap_or(0o644);
                if let Err(error) = fs::set_permissions(
                    absolute(root, &drift.path),
                    fs::Permissions::from_mode(mode),
                ) {
                    return Err(io_failure("change the mode of", &drift.path, &error));
                }
                // What: The digest of the planned bytes, which the mode repair did not alter.
                // Why: Only the permission bits changed; the content stays what the rule wants.
                let digest = match &drift.expected {
                    Some(expected) => sha256_hex(expected),
                    None => sha256_hex(&[]),
                };
                outcome.states.insert(
                    drift.path.clone(),
                    Observed::File {
                        digest,
                        mode,
                    },
                );
                outcome.modes.push(drift.path.clone());
            }
            DriftReason::Extra | DriftReason::ExtraDirectory => {}
        }
    }
    for drift in drifts {
        if drift.reason == DriftReason::Extra {
            ancestors_are_real_directories(root, &drift.path)?;
            if let Err(error) = fs::remove_file(absolute(root, &drift.path)) {
                return Err(io_failure("remove", &drift.path, &error));
            }
            // What: Record that the path is now absent.
            // Why: Recreating the removed file by hand is then a state that differs from the watch's last write.
            outcome.states.insert(drift.path.clone(), Observed::Absent);
            outcome.removed.push(drift.path.clone());
        }
    }
    let mut directories: Vec<&Drift> = Vec::new();
    for drift in drifts {
        if drift.reason == DriftReason::ExtraDirectory {
            directories.push(drift);
        }
    }
    directories.sort_by(longest_path_first);
    for drift in directories {
        ancestors_are_real_directories(root, &drift.path)?;
        if let Err(error) = fs::remove_dir(absolute(root, &drift.path)) {
            return Err(io_failure("remove the directory", &drift.path, &error));
        }
        outcome.states.insert(drift.path.clone(), Observed::Absent);
        outcome.removed.push(drift.path.clone());
    }
    return Ok(outcome);
}

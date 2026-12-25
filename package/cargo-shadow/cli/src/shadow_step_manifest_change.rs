//! What:
//! Snapshotting the lockfile and manifests before `cargo add` or `cargo remove`,
//! and putting them back when a command changes them.
//! Why:
//! A command that edits a manifest and resolves must have the lockfile written under the policy;
//! this file keeps the earlier state,
//! restores only files that still hold what cargo left,
//! and reruns the install step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-manifest-change.ts
//! export enum Snapshot { Present = 'present', Absent = 'absent', Unreadable = 'unreadable' }
//! export function snapshotManifestChangeLock(args: string[]): ManifestChangeLock | undefined
//! export function restoreAndRecheckManifestChange(args: string[], snapshot: ManifestChangeLock): string | undefined
//! ```

/// What:
/// `use crate::constants::{LOCKFILE_NAME, MANIFEST_NAME};` imports the lockfile and manifest names.
/// Why:
/// The snapshot finds the lockfile with `LOCKFILE_NAME` and the workspace's manifests with `MANIFEST_NAME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LOCKFILE_NAME, MANIFEST_NAME } from 'crate/constants';
/// ```
use crate::constants::{
    LOCKFILE_NAME,
    MANIFEST_NAME,
};
/// What:
/// `use crate::shadow_step_before_and_after_cargo::before_cargo;` imports the install step run after the lockfile is restored.
/// Why:
/// `restore_and_recheck_manifest_change` runs the install step again under the restored lockfile with `before_cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beforeCargo } from 'crate/shadow_step_before_and_after_cargo';
/// ```
use crate::shadow_step_before_and_after_cargo::before_cargo;
/// What:
/// `use crate::shadow_step_preflight::Preflight;` imports what the install step tells the shim to do.
/// Why:
/// `restore_and_recheck_manifest_change` matches the install step's preflight answer to decide whether the lockfile is put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Preflight } from 'crate/shadow_step_preflight';
/// ```
use crate::shadow_step_preflight::Preflight;
/// What:
/// `use crate::shadow_step_preparation::{Prepared, prepare};` imports the prepared step and the call that builds it.
/// Why:
/// `snapshot_manifest_change_lock` needs the catalog root,
/// crate directory,
/// start directory and runner that `prepare` finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Prepared, prepare } from 'crate/shadow_step_preparation';
/// ```
use crate::shadow_step_preparation::{
    Prepared,
    prepare,
};
/// What:
/// `use crate::workspace::find_cargo_root;` imports the workspace root lookup.
/// Why:
/// `snapshot_manifest_change_lock` includes the workspace root's manifest in the files it records with `find_cargo_root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findCargoRoot } from 'crate/workspace';
/// ```
use crate::workspace::find_cargo_root;
/// What:
/// `use std::ffi::OsString;` imports `OsString` from the standard library so this file can name it unqualified.
/// Why:
/// `snapshot_manifest_change_lock` and `restore_and_recheck_manifest_change` read the user's command-line arguments unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OsString } from 'std/ffi';
/// ```
use std::ffi::OsString;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The snapshot helpers borrow paths as `Path` and `ManifestChangeLock` owns the paths it recorded as `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std/path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What one file held when it was read,
/// without treating failure as absence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Snapshot {
    /// The file was read and held this text.
    Present(
        /// The text the file held,
        /// kept as owned text because the snapshot outlives the read that produced it.
        String,
    ),
    /// The file did not exist (`NotFound`).
    Absent,
    /// The file could not be read;
    /// nothing is put back or deleted for it.
    Unreadable,
}

/// Reads one file's text,
/// distinguishing absence from a read failure.
pub(crate) fn read_snapshot(path: &Path) -> Snapshot {
    return match crate::file_owner::observe(path) {
        Ok(Some(seen)) => Snapshot::Present(seen.text),
        Ok(None) => Snapshot::Absent,
        Err(_) => Snapshot::Unreadable,
    };
}

/// The files as they stood before a command that edits the manifest and resolves.
pub struct ManifestChangeLock {
    /// The lockfile path.
    pub lock: PathBuf,
    /// The lockfile before the command.
    pub before: Snapshot,
    /// The manifests the command may edit and their state before it.
    pub manifests: Vec<(PathBuf, Snapshot)>,
    /// The quarantine directory for displaced files.
    pub keep_dir: PathBuf,
}

/// Puts one file back without losing a newer write:
/// only when it still holds the text cargo left.
/// Answers `Ok(true)` when it was put back or removed,
/// `Ok(false)` when it was left alone.
pub(crate) fn restore_snapshot(
    path: &Path,
    before: &Snapshot,
    expected: &Snapshot,
    may_remove: bool,
    keep_dir: &Path,
    suffix: &str,
    seams: Option<&crate::journal_replace::Seams<'_>>,
) -> Result<bool, String> {
    let current: Snapshot = read_snapshot(path);
    if current == *before {
        return Ok(false);
    }
    if current != *expected {
        return Ok(false);
    }
    return match before {
        Snapshot::Unreadable => Ok(false),
        Snapshot::Absent => {
            if !may_remove {
                // A manifest is never deleted.
                return Ok(false);
            }
            if let Snapshot::Present(_) = current {
                let seen: Snapshot = read_snapshot(path);
                if seen != current {
                    return Ok(false);
                }
                return std::fs::remove_file(path)
                    .map(|()| return true)
                    .map_err(|error| return error.to_string());
            }
            Ok(false)
        }
        Snapshot::Present(old) => match current {
            Snapshot::Present(now) => {
                let keep: crate::journal_replace::KeepAs =
                    crate::journal_replace::KeepAs::in_directory(keep_dir, suffix);
                let outcome: crate::journal_replace::ReplaceOutcome = match seams {
                    Some(named) => {
                        crate::journal_replace::replace_with_seams(path, &now, old, &keep, named)
                    }
                    None => crate::journal_replace::replace_keeping(path, &now, old, &keep),
                }
                .map_err(|error| return error.to_string())?;
                return Ok(matches!(
                    outcome,
                    crate::journal_replace::ReplaceOutcome::Replaced(_)
                ));
            }
            _ => Ok(false),
        },
    };
}

/// The manifests of every package cargo metadata names in one workspace.
fn workspace_package_manifests(
    runner: &dyn crate::cargo_run::CargoRunner,
    candidate: &Path,
) -> Vec<PathBuf> {
    let Some(directory) = candidate.parent() else {
        return Vec::new();
    };
    let manifest_text: String = candidate.to_string_lossy().to_string();
    let arguments: [String; 6] = [
        "metadata".to_string(),
        "--no-deps".to_string(),
        "--offline".to_string(),
        "--format-version".to_string(),
        "1".to_string(),
        "--manifest-path".to_string(),
    ];
    let mut full: Vec<String> = arguments.to_vec();
    full.push(manifest_text);
    let outcome: crate::cargo_run::CargoOutcome = match runner.run(directory, &full) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    if !outcome.ok {
        return Vec::new();
    }
    let parsed: serde_json::Value = match serde_json::from_str(&outcome.stdout) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut found: Vec<PathBuf> = Vec::new();
    if let Some(packages) = parsed.get("packages").and_then(serde_json::Value::as_array) {
        for package in packages {
            if let Some(path) = package
                .get("manifest_path")
                .and_then(serde_json::Value::as_str)
            {
                let manifest: PathBuf = PathBuf::from(path);
                if !found.contains(&manifest) {
                    found.push(manifest);
                }
            }
        }
    }
    return found;
}

/// Snapshots the lockfile and the manifests cargo may write before a command that edits a manifest and resolves.
pub fn snapshot_manifest_change_lock(arguments: &[OsString]) -> Option<ManifestChangeLock> {
    let prepared: Prepared = prepare(arguments).ok().flatten()?;
    let crate_dir: &String = prepared.crate_dir.as_ref()?;
    let lock: PathBuf = prepared.catalog_root.join(crate_dir).join(LOCKFILE_NAME);
    let before: Snapshot = read_snapshot(&lock);
    let cargo_root: PathBuf = find_cargo_root(&prepared.start)?;
    let candidate: PathBuf = prepared
        .start
        .ancestors()
        .map(|directory| return directory.join(MANIFEST_NAME))
        .find(|path| return path.is_file())
        .unwrap_or_else(|| return prepared.start.join(MANIFEST_NAME));
    let mut manifest_paths: Vec<PathBuf> =
        workspace_package_manifests(&prepared.runner, &candidate);
    if !manifest_paths.contains(&candidate) {
        manifest_paths.push(candidate);
    }
    let root_manifest: PathBuf = cargo_root.join(MANIFEST_NAME);
    if !manifest_paths.contains(&root_manifest) {
        manifest_paths.push(root_manifest);
    }
    let start_manifest: PathBuf = prepared.start.join(MANIFEST_NAME);
    if !manifest_paths.contains(&start_manifest) {
        manifest_paths.push(start_manifest);
    }
    manifest_paths.sort();
    let manifests: Vec<(PathBuf, Snapshot)> = manifest_paths
        .into_iter()
        .map(|path| {
            let state: Snapshot = read_snapshot(&path);
            return (path, state);
        })
        .collect();
    return Some(ManifestChangeLock {
        lock,
        before,
        manifests,
        keep_dir: prepared.catalog_root.join(crate::journal::QUARANTINE_DIR),
    });
}

/// Puts the old lockfile back when the command changed it,
/// and runs the install step over the new manifest so the shadow writes the lockfile under the policy.
/// A refused check puts back only files that still hold what cargo left;
/// a check that could not be made keeps the manifest and puts back only the lockfile.
pub fn restore_and_recheck_manifest_change(
    arguments: &[OsString],
    snapshot: &ManifestChangeLock,
) -> Result<Option<String>, String> {
    let post_lock: Snapshot = read_snapshot(&snapshot.lock);
    if post_lock == snapshot.before {
        return Ok(None);
    }
    let post_manifests: Vec<Snapshot> = snapshot
        .manifests
        .iter()
        .map(|(path, _)| return read_snapshot(path))
        .collect();
    let _lock_restored: Result<bool, String> = restore_snapshot(
        &snapshot.lock,
        &snapshot.before,
        &post_lock,
        true,
        &snapshot.keep_dir,
        ".lockfile.displaced",
        None,
    );
    let outcome: Option<Preflight> = before_cargo(arguments);
    return match outcome {
        None | Some(Preflight::Locked) => Ok(None),
        Some(Preflight::Failed(message)) => {
            let _lock: Result<bool, String> = restore_snapshot(
                &snapshot.lock,
                &snapshot.before,
                &post_lock,
                true,
                &snapshot.keep_dir,
                ".lockfile.displaced",
                None,
            );
            let names: Vec<String> = snapshot
                .manifests
                .iter()
                .zip(post_manifests.iter())
                .filter(|((_, before), after)| return *before != **after)
                .map(|((path, _), _)| return path.display().to_string())
                .collect();
            if names.is_empty() {
                return Ok(Some(format!(
                    "{message}\ncargo-shadow: the policy check could not be made and the lockfile was put back; run the same cargo command again, or a cargo command that can make the check, so the lockfile is written under the policy"
                )));
            }
            return Ok(Some(format!(
                "{message}\ncargo-shadow: the policy check could not be made, so {} was kept with the dependency cargo added and the lockfile was put back; run the same cargo command again, or a cargo command that can make the check, so the lockfile is written under the policy",
                names.join(" and ")
            )));
        }
        Some(Preflight::Refused(message)) => {
            let _lock: Result<bool, String> = restore_snapshot(
                &snapshot.lock,
                &snapshot.before,
                &post_lock,
                true,
                &snapshot.keep_dir,
                ".lockfile.displaced",
                None,
            );
            let mut left_alone: Vec<String> = Vec::new();
            for ((path, before), after) in snapshot.manifests.iter().zip(post_manifests.iter()) {
                let restored: Result<bool, String> = restore_snapshot(
                    path,
                    before,
                    after,
                    false,
                    &snapshot.keep_dir,
                    ".manifest.displaced",
                    None,
                );
                match restored {
                    Ok(true) => {}
                    Ok(false) => {
                        if read_snapshot(path) != *before {
                            let why: &str = match before {
                                Snapshot::Unreadable => {
                                    "could not be read before the command, so it was left as it is"
                                }
                                _ => "changed while the dependency was being checked, so it was left as it is",
                            };
                            left_alone.push(format!(
                                "cargo-shadow: {} {why} and still holds the dependency cargo added; edit it to the form you want and run a cargo command that resolves dependencies so the lockfile is checked under the policy",
                                path.display()
                            ));
                        }
                    }
                    Err(error) => left_alone.push(format!(
                        "cargo-shadow: {} could not be put back ({error}) and still holds the dependency cargo added; edit it to the form you want and run a cargo command that resolves dependencies so the lockfile is checked under the policy",
                        path.display()
                    )),
                }
            }
            if left_alone.is_empty() {
                return Err(message);
            }
            return Err(format!("{message}\n{}", left_alone.join("\n")));
        }
    };
}

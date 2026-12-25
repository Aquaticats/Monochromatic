//! What:
//! The lockfile snapshot for a command that runs as typed after a failed install step
//! (`cargo fetch` and `cargo metadata --offline`),
//! so what it writes can be put back after fetching.
//! Why:
//! Those two commands may write an unchecked release into `Cargo.lock`;
//! this file records the lockfile before the run and puts it back with one line naming the next step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-unchecked-run-lock.ts
//! export type UncheckedRunLock = { lock: string; before: Snapshot; crateDir: string; keepDir: string }
//! export function snapshotUncheckedRunLock(args: string[]): UncheckedRunLock | undefined
//! export function restoreUncheckedRunLock(snapshot: UncheckedRunLock): string | undefined
//! ```

/// What:
/// `use crate::constants::{LOCKFILE_NAME, WARNING_LEAD};` imports the lockfile name and warning lead.
/// Why:
/// The snapshot names `Cargo.lock` with `LOCKFILE_NAME` and the restore's failure line starts with `WARNING_LEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LOCKFILE_NAME, WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::{
    LOCKFILE_NAME,
    WARNING_LEAD,
};
/// What:
/// `use crate::shadow_step_manifest_change::{Snapshot, read_snapshot, restore_snapshot};` imports the file snapshot and its restore.
/// Why:
/// The unchecked-run snapshot records the lockfile with `read_snapshot` and puts it back with `restore_snapshot`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Snapshot, readSnapshot, restoreSnapshot } from 'crate/shadow_step_manifest_change';
/// ```
use crate::shadow_step_manifest_change::{
    Snapshot,
    read_snapshot,
    restore_snapshot,
};
/// What:
/// `use crate::shadow_step_preparation::start_dir;` imports the directory cargo will work in.
/// Why:
/// `snapshot_unchecked_run_lock` finds the catalog and workspace from `start_dir`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDir } from 'crate/shadow_step_preparation';
/// ```
use crate::shadow_step_preparation::start_dir;
/// What:
/// `use crate::workspace::{find_cargo_root, find_catalog_root, relative_crate_dir};` imports the catalog and workspace lookups.
/// Why:
/// `snapshot_unchecked_run_lock` finds the catalog root,
/// the cargo workspace and its repo-relative crate directory with these three calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findCargoRoot, findCatalogRoot, relativeCrateDir } from 'crate/workspace';
/// ```
use crate::workspace::{
    find_cargo_root,
    find_catalog_root,
    relative_crate_dir,
};
/// What:
/// `use std::ffi::OsString;` imports `OsString` from the standard library so this file can name it unqualified.
/// Why:
/// `snapshot_unchecked_run_lock` reads the user's command-line arguments unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OsString } from 'std/ffi';
/// ```
use std::ffi::OsString;
/// What:
/// `use std::path::PathBuf;` imports the owned path type (its sibling `Path` borrows one).
/// Why:
/// `UncheckedRunLock` keeps the lockfile and quarantine paths it recorded as owned `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std/path';
/// ```
use std::path::PathBuf;

/// A lockfile snapshot for a command that runs as typed after a failed install step
/// (`cargo fetch` and `cargo metadata --offline`),
/// so what it writes can be put back after fetching.
pub struct UncheckedRunLock {
    /// The lockfile path.
    pub lock: PathBuf,
    /// Its state before the run.
    pub before: Snapshot,
    /// The repo-relative crate directory for the message.
    pub crate_dir: String,
    /// The quarantine directory for displaced files.
    pub keep_dir: PathBuf,
}

/// Snapshots the lockfile before a command that runs as typed after a failed step.
pub fn snapshot_unchecked_run_lock(arguments: &[OsString]) -> Option<UncheckedRunLock> {
    let current: PathBuf = std::env::current_dir().ok()?;
    let start: PathBuf = start_dir(arguments, &current);
    let catalog_root: PathBuf = find_catalog_root(&start)?;
    let cargo_root: PathBuf = find_cargo_root(&start)?;
    let crate_dir: String = relative_crate_dir(&catalog_root, &cargo_root)?;
    let lock: PathBuf = cargo_root.join(LOCKFILE_NAME);
    let before: Snapshot = read_snapshot(&lock);
    return Some(UncheckedRunLock {
        lock,
        before,
        crate_dir,
        keep_dir: catalog_root.join(crate::journal::QUARANTINE_DIR),
    });
}

/// Puts the lockfile away when an unchecked run changed it,
/// with one line naming the next step.
pub fn restore_unchecked_run_lock(snapshot: &UncheckedRunLock) -> Option<String> {
    let post: Snapshot = read_snapshot(&snapshot.lock);
    if post == snapshot.before {
        return None;
    }
    return match restore_snapshot(
        &snapshot.lock,
        &snapshot.before,
        &post,
        true,
        &snapshot.keep_dir,
        ".lockfile.displaced",
        None,
    ) {
        Ok(true) => Some(format!(
            "cargo-shadow: {}/{} was put back to what it was before the unchecked run; the next cargo command writes it under the policy",
            snapshot.crate_dir, LOCKFILE_NAME
        )),
        Ok(false) => Some(format!(
            "cargo-shadow: {}/{} could not be put back because it changed after the unchecked run or its earlier content could not be read; the next cargo command checks it under the policy",
            snapshot.crate_dir, LOCKFILE_NAME
        )),
        Err(error) => Some(format!(
            "{WARNING_LEAD}the lockfile {} could not be put back after the unchecked run: {error}",
            snapshot.lock.display()
        )),
    };
}

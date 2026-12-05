//! What:
//! The marker an install left in this store,
//! taken away before the pass deletes anything,
//! and named in the run's report whether it went or is only listed.
//! Why:
//! The owner's answer is "The pass removes the file first,
//! then cleans"
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! line 8315),
//! so this step runs before the versions are listed and before any lock is read,
//! and the marker's own removal is the first path a run's report names.
//! A `--dry-run` writes nothing,
//! so it lists the marker and leaves it for the next pass,
//! which is the rule a read-only verb keeps
//! (`package/mpm-shadow/cli/README.md`,
//! the paragraph on the lock record).
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-marker-the-pass-removes.ts
//! export function removeTheMarkerFirst(scope: Scope, dryRun: boolean, removed: string[]): void;  // throws
//! ```

/// Imports the owned path type the report is built in,
/// whose borrowed sibling is `Path`.
use std::path::PathBuf;

/// Imports `ToolchainError` from `super::super::error`,
/// the failure this step answers with.
use super::super::error::ToolchainError;
/// Imports the scope whose store holds the marker.
use super::super::scope::Scope;
/// Imports the marker's own path,
/// and the one call that takes it away.
use super::super::the_marker_an_install_leaves::{
    marker_file,
    remove_the_marker,
};
/// Imports the restatement of a failure that follows a removal,
/// which says what this run had already removed.
use super::what_a_failed_run_says_it_removed::after_removing;

/// What:
/// `pub(super) fn remove_the_marker_first(scope: &Scope, dry_run: bool, removed: &mut Vec<PathBuf>)`
/// takes the store's marker away,
/// or lists it under `dry_run`,
/// adding the path to `removed` when there was one.
/// Why:
/// This is the pass's first act,
/// and it is one function so the pass reads as the order the answer gives it:
/// the marker,
/// then everything the cleanup judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheMarkerFirst(scope: Scope, dryRun: boolean, removed: string[]): void {
///   if (dryRun) { if (isFile(markerFile(scope))) removed.push(markerFile(scope)); return }
///   const gone = removeTheMarker(scope); if (gone !== undefined) removed.push(gone)
/// }
/// ```
pub(super) fn remove_the_marker_first(
    scope: &Scope,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
    // What: a dry run names the file it would take and writes nothing.
    // Why: the report is the whole product of a read-only run, and the marker is one of the paths it is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dryRun) { if (isFile(markerFile(scope))) removed.push(markerFile(scope)); return }
    // ```
    if dry_run {
        let marker: PathBuf = marker_file(scope);
        if marker.is_file() {
            removed.push(marker);
        }
        return Ok(());
    }
    // What: the real removal, whose `Some` is the path this run took and whose `None` is a store with no marker.
    // Why: a pass a person runs by hand on a converged store has no marker to take, and that is not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = removeTheMarker(scope); if (gone !== undefined) removed.push(gone)
    // ```
    let gone: Option<PathBuf> =
        remove_the_marker(scope).map_err(|error| return after_removing(error, removed))?;
    if let Some(marker) = gone {
        removed.push(marker);
    }
    return Ok(());
}

//! What:
//!  Installation of one validated stage into a newly registered worktree:
//!  preflight of every existing destination entry,
//! batched creation with its durable records,
//!  mode application and rollback of this installation's own paths when it fails.
//!  The recorder and the slices of one batch's leaves live beside this file,
//!  and the name the journal slice reaches is re-exported here.
//! Why:
//!  A destination that already holds an identical entry is accepted,
//!  and a differing entry is never overwritten,
//! so the copy cannot destroy user state.
//!  Recording each batch before and after it runs bounds the work an interrupted run leaves unrecorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const copied = await installSnapshot({ snapshot, destinationRoot, journalState, priorCreations });
//! ```

use crate::json_record::quote;
use crate::worktree_copy_compare::{
    entry_matches,
    lstat_or_absent,
};
use crate::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use crate::worktree_copy_install_entry::{
    InstalledPath,
    capture_installed_path,
    create_selected_entry,
    ensure_parents_remembering,
};
use crate::worktree_copy_install_leaves::install_leaves;
// What: the entry count below which one batch's leaves are created by one worker, which only a control states.
// Why: the sidecar asks for it by this file's name, so the name stays where it looks for it.
#[cfg(test)]
pub(crate) use crate::worktree_copy_install_leaves::PARALLEL_INSTALL_MIN_LEAVES;
use crate::worktree_copy_manifest::{
    EntryKind,
    WorktreeCopyEntry,
    apply_entry_modes,
};
use crate::worktree_copy_rollback::rollback_created;
use crate::worktree_copy_selection::{
    filesystem_path,
    shown_repository_path,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

// What: the durable record an installation reports its batches to, defined in the file beside it.
// Why: the journal slice names it through this file, so no caller of the installer changes.
pub use crate::worktree_copy_install_recorder::InstallRecorder;
pub use crate::worktree_copy_install_recorder::NoRecord;

/// What:
///  The number of manifest entries claimed by one durable intent record and settled by one creation record.
/// Why:
///   Bounds both the number of journal appends and the work an interrupted owner can leave unrecorded.
/// Measured with
///  `install_snapshot` and a recorder that appends each batch to a file and syncs it twice,
/// on a tree of 22,717 entries (2026-11-03,
///  five runs each in alternating orders,
/// other sessions running,
/// a debug build):
/// medians 6,542,
/// 2,265,
/// 983,
/// 746,
/// 688 and 663 ms
///  for batches of 64,
/// 256,
/// 1,024,
/// 4,096,
/// 16,384 and one batch,
/// so a batch costs about 16 ms of syncs and 4,096 entries add 12
///  percent to the install and 16,384 add 4 percent.
/// The real journal's append was not run;
/// its cost per batch may differ.
/// Kept at
///  4096 as the coordinator's pick under the owner's delegation,
/// open to the owner's veto (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Picked for these follow-ups",
/// option A).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_BATCH_ENTRIES = 4096;
/// ```
pub const INSTALL_BATCH_ENTRIES: usize = 4096;

/// What:
///  The selected paths absent from the destination,
/// after every existing entry has been proven identical.
/// Why:
///   An existing entry that differs stops the installation before any mutation,
/// and an identical one is accepted without being overwritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function preflightDestination({ snapshot, destinationRoot, recorded }): Promise<ReadonlySet<string>>;
/// ```
pub fn preflight_destination(
    stage_root: &Path,
    destination_root: &Path,
    entries: &[WorktreeCopyEntry],
    claimed: &BTreeSet<Vec<u8>>,
) -> Result<BTreeSet<Vec<u8>>, WorktreeCopyError> {
    let mut absent: BTreeSet<Vec<u8>> = BTreeSet::new();
    for entry in entries {
        let destination_path: PathBuf =
            filesystem_path(destination_root, entry.relative_path.as_slice())?;
        // `match` on the existing entry: an absent path is recorded, a claimed directory is accepted, anything else must be identical.
        match lstat_or_absent(destination_path.as_path())? {
            None => {
                absent.insert(entry.relative_path.clone());
            }
            Some(metadata) => {
                let claimed_directory: bool = entry.kind == EntryKind::Directory
                    && metadata.is_dir()
                    && claimed.contains(&entry.relative_path);
                if claimed_directory {
                    continue;
                }
                if !entry_matches(stage_root, destination_root, entry)? {
                    let message: String = format!(
                        "monochromatic-git-policy-cli: ignored-state copy would overwrite differing destination entry {} in {}.",
                        quote(shown_repository_path(entry.relative_path.as_slice()).as_str()),
                        quote(destination_root.to_string_lossy().as_ref())
                    );
                    return Err(failure_with_cause(message.as_str(), None));
                }
            }
        }
    }
    return Ok(absent);
}

/// What:
///  Creates one batch's absent entries in manifest order,
/// recording the claim before and the identities after.
/// Why:
///   The claim is durable before the first path exists,
/// so an interruption leaves a record of every path that might be partial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installBatch({ snapshot, destinationRoot, batch, absent, created, journalState }): Promise<void>;
/// ```
fn install_batch(
    stage_root: &Path,
    destination_root: &Path,
    batch: &[WorktreeCopyEntry],
    absent: &BTreeSet<Vec<u8>>,
    created: &mut Vec<InstalledPath>,
    recorder: &mut dyn InstallRecorder,
    known: &mut std::collections::HashSet<Vec<u8>>,
) -> Result<(), WorktreeCopyError> {
    let mut claims: Vec<Vec<u8>> = Vec::new();
    for entry in batch {
        if absent.contains(&entry.relative_path) {
            claims.push(entry.relative_path.clone());
        }
    }
    recorder.record_intents(claims.as_slice())?;
    let batch_start: usize = created.len();
    // Directories and the scaffolding above every entry first, in manifest order, so each leaf finds its parent.
    let mut leaves: Vec<usize> = Vec::new();
    for (at, entry) in batch.iter().enumerate() {
        ensure_parents_remembering(destination_root, entry, created, known)?;
        if entry.kind != EntryKind::Directory {
            leaves.push(at);
            continue;
        }
        let destination_path: PathBuf =
            filesystem_path(destination_root, entry.relative_path.as_slice())?;
        // A path that appeared since preflight is never created over; the next settle step decides what it is.
        if lstat_or_absent(destination_path.as_path())?.is_none() {
            create_selected_entry(stage_root, destination_root, entry)?;
            created.push(capture_installed_path(
                destination_path.as_path(),
                entry.relative_path.as_slice(),
                true,
            )?);
        }
        known.insert(entry.relative_path.clone());
    }
    install_leaves(
        stage_root,
        destination_root,
        batch,
        leaves.as_slice(),
        created,
    )?;
    recorder.record_creations(&created[batch_start..])?;
    return Ok(());
}

/// What:
///  How an installation ended when it did not finish.
///  `Step` is a step of this installation failing,
///  whose own created paths roll back;
///  `TheWorktreeIsNotTheOneProven` is the directory it fills being another directory than the one it
///  started in,
///  whose created paths must not be removed from it.
/// Why:
///  A rollback removes the paths this installation recorded creating,
///  and those names were made in the
///  directory the copy was for:
///  once that directory is gone or replaced,
///  a removal by the same names reaches another program's
///  files,
///  so the two endings need two answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallFailure = { kind: 'step'; error: WorktreeCopyError } | { kind: 'not-the-worktree'; error: WorktreeCopyError };
/// ```
enum InstallFailure {
    /// A step of the installation failed.
    Step(WorktreeCopyError),
    /// The worktree this installation fills is no longer the directory it started in.
    TheWorktreeIsNotTheOneProven(WorktreeCopyError),
}

impl From<WorktreeCopyError> for InstallFailure {
    fn from(error: WorktreeCopyError) -> InstallFailure {
        return InstallFailure::Step(error);
    }
}

/// What:
///  Installs a whole stage into the destination,
/// or rolls back its own paths and reports what it kept.
/// Why:
///   A failed installation ends with the destination as it was before,
/// apart from paths the rollback could not prove were its own;
/// and an installation whose worktree is gone rolls nothing back,
///  because the names it would remove
/// belong to whatever stands there now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installSnapshot({ snapshot, destinationRoot, journalState, priorCreations }): Promise<number>;
/// ```
pub fn install_snapshot(
    stage_root: &Path,
    destination_root: &Path,
    entries: &[WorktreeCopyEntry],
    claimed: &BTreeSet<Vec<u8>>,
    prior: &[InstalledPath],
    recorder: &mut dyn InstallRecorder,
    ceiling: &crate::worktree_copy_ceiling::CopyCeiling,
) -> Result<usize, WorktreeCopyError> {
    let mut created: Vec<InstalledPath> = prior.to_vec();
    match install_all(
        stage_root,
        destination_root,
        entries,
        claimed,
        &mut created,
        recorder,
        ceiling,
    ) {
        Ok(copied) => return Ok(copied),
        Err(InstallFailure::TheWorktreeIsNotTheOneProven(error)) => {
            let message: String = format!(
                "monochromatic-git-policy-cli: ignored-state installation stopped for {}.",
                quote(destination_root.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error.0)));
        }
        Err(InstallFailure::Step(error)) => {
            let retained: Vec<String> =
                rollback_created(stage_root, destination_root, entries, created.as_slice())?;
            let suffix: String = if retained.is_empty() {
                String::new()
            } else {
                let names: Vec<String> = retained.iter().map(String::as_str).map(quote).collect();
                format!(" Rollback retained: {}.", names.join(", "))
            };
            let message: String = format!(
                "monochromatic-git-policy-cli: ignored-state installation failed for {}.{suffix}",
                quote(destination_root.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error.0)));
        }
    }
}

/// What:
///  The installation steps that run before rollback can apply:
/// preflight,
/// batches,
/// and modes.
/// Why:
///   Separating them lets one rollback cover every failure after the first mutation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absent = await preflightDestination(...); for (const batch of installBatches(...)) await installBatch(...); await applyEntryModes(...);
/// ```
fn install_all(
    stage_root: &Path,
    destination_root: &Path,
    entries: &[WorktreeCopyEntry],
    claimed: &BTreeSet<Vec<u8>>,
    created: &mut Vec<InstalledPath>,
    recorder: &mut dyn InstallRecorder,
    ceiling: &crate::worktree_copy_ceiling::CopyCeiling,
) -> Result<usize, InstallFailure> {
    let started: std::time::Instant = std::time::Instant::now();
    // What:     the identity of the directory this installation fills, taken once before anything is
    //           written into it.
    // Why:      a copy writes only into the worktree it was made for, and a removal of that worktree can
    //           land between two of its batches; this is the identity every batch is proved against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const proven = identityOf(destinationRoot);
    // ```
    let proven: Option<crate::fs_beneath::ObjectId> =
        crate::worktree_add_binding::path_identity(destination_root);
    let absent: BTreeSet<Vec<u8>> =
        preflight_destination(stage_root, destination_root, entries, claimed)?;
    let preflighted: std::time::Duration = started.elapsed();
    let mut known: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    for batch in entries.chunks(INSTALL_BATCH_ENTRIES) {
        // One check per batch: a command that finishes a copy it did not start ends its own write here rather than
        //  installing a tree that costs more than its ceiling, and the rollback below keeps what it wrote from being
        //  half a worktree.
        if ceiling.reached() {
            return Err(InstallFailure::Step(ceiling.stopped_error()));
        }
        // One proof per batch: a removal of the worktree this copy is made for can land between two of them, and a
        //  batch written after it is a batch written into a directory that is no longer the worktree (issue 6298).
        //  Nothing of this installation is rolled back after this answer, because the names it would remove are made
        //  in whatever directory stands at the path now.
        if crate::worktree_add_binding::path_identity(destination_root) != proven {
            return Err(InstallFailure::TheWorktreeIsNotTheOneProven(
                failure_with_cause(
                    format!(
                        "the directory is no longer the worktree this copy was made for, so nothing more was written \
                         into it"
                    )
                    .as_str(),
                    None,
                ),
            ));
        }
        install_batch(
            stage_root,
            destination_root,
            batch,
            &absent,
            created,
            recorder,
            &mut known,
        )?;
    }
    let created_after: std::time::Duration = started.elapsed();
    apply_entry_modes(destination_root, entries)?;
    crate::diagnostic_log::debug(
        "worktreeCopyInstall",
        format!(
            "installed {} entries: preflight {} ms, create and record {} ms, modes {} ms",
            entries.len(),
            preflighted.as_millis(),
            (created_after - preflighted).as_millis(),
            (started.elapsed() - created_after).as_millis()
        )
        .as_str(),
    );
    let mut selected: usize = 0;
    for installed in created.iter() {
        if installed.selected {
            selected += 1;
        }
    }
    return Ok(selected);
}

/// Installation controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_install_tests.rs"]
mod tests;

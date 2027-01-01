//! What:
//!  Installation of one validated stage into a newly registered worktree:
//!  preflight of every existing destination entry,
//! batched creation with its durable records,
//!  mode application and rollback of this installation's own paths when it fails.
//!  The recorder and the slices of one batch's leaves live beside this file,
//!  and the name the journal slice reaches is re-exported here.
//! Why:
//!  A destination that already holds an identical entry is accepted,
//!  an entry something wrote there after the stage this copy fills was claimed is kept as the worktree holds it,
//!  and a differing entry written there before that claim stops the copy as it always did,
//! so the copy cannot destroy user state and a worktree a build wrote into still gets its copy.
//!  Recording each batch before and after it runs bounds the work an interrupted run leaves unrecorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const copied = await installSnapshot({ snapshot, destinationRoot, journalState, priorCreations });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::entry_matches;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::{
    InstalledPath,
    capture_installed_path,
    create_selected_entry,
    ensure_parents_remembering,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_leaves::install_leaves;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    EntryKind,
    WorktreeCopyEntry,
    apply_entry_modes,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::{
    filesystem_path,
    shown_repository_path,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_rollback::rollback_created;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_vanished_entry::lstat_or_absent;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};
// What: `SystemTime` is a moment as the operating system reports one; `Duration` is a span between two of them, and
//       `std::time::Instant` is a moment on a clock that only goes forward and cannot be compared with a file's.
// Why:  this file compares a file's own modification time with the moment a claim was written, which needs exactly this
//       type and not one of the two beside it.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_recorder::InstallRecorder;
use std::time::SystemTime;

/// What:
///  The number of manifest entries claimed by one durable intent record and settled by one creation record.
/// Why:
///   Bounds both the number of journal appends and the work an interrupted owner can leave unrecorded.
/// Measured with `install_snapshot` and a recorder that appends each batch to a file and syncs it twice,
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
/// so a batch costs about 16 ms of syncs and 4,096 entries add 12 percent to the install and 16,384 add 4 percent.
/// The real journal's append was not run;
/// its cost per batch may differ.
/// Kept at 4096 as the coordinator's pick under the owner's delegation,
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
///  What this copy has already claimed in the worktree it fills:
///  the paths a journal and its install log name,
///  and the moment the claim this copy runs under was written on its stage.
/// Why:
///   Two answers of the installation rest on them:
/// a directory one of those paths names is accepted whatever it holds,
/// because an earlier run of this same copy made or claimed it,
/// and an entry written in the worktree after that moment is the worktree's own and is kept.
/// Both travel as one value so no caller can hand the installation half of the claim it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestinationClaim = { intended: ReadonlySet<string>; moment: Date | undefined };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DestinationClaim<'a> {
    /// The repository paths this copy's journal and install log already claimed.
    pub(crate) intended: &'a BTreeSet<Vec<u8>>,
    /// The moment that claim was written,
    /// or nothing when no claim names the stage.
    pub(crate) moment: Option<SystemTime>,
    /// Whether a differing destination entry of the staged kind is kept whatever its moment.
    /// The fallback path of an add keeps what Git or an earlier copy left standing in its worktree;
    /// every other caller still refuses an entry written before its claim.
    pub(crate) keep_existing_differences: bool,
}

/// What:
///  What one preflight of a destination answers:
///  the entries the destination does not hold,
///  and the entries it holds with other bytes than the stage's,
///  written there after this copy claimed its stage,
///  which the installation leaves as they are.
/// Why:
///   The first set is what the batches create,
///  and the second is what the copy keeps and names,
///  so one answer carries both halves of the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preflight = { absent: Set<string>; kept: string[] };
/// ```
#[derive(Debug)]
pub struct Preflight {
    /// The selected entries nothing stands at in the destination.
    pub(crate) absent: BTreeSet<Vec<u8>>,
    /// The entries the destination holds with other bytes,
    /// written after this copy was claimed,
    /// in manifest order.
    pub(crate) kept: Vec<Vec<u8>>,
}

/// What:
///  Whether the destination entry at this path was written after the claim this copy runs under was written.
/// Why:
///   A write that landed after the claim is a program's work in a worktree whose copy was still owed,
/// and the issue's open question is answered by keeping exactly those entries;
/// a write that landed before it is part of the state the add found,
///  and still stops the copy.
/// A moment the filesystem does not report is no proof of a later write,
/// so it answers no and that entry stops the copy as it does today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenAfterTheClaim = (metadata, claimMoment) => claimMoment !== undefined && metadata.mtime > claimMoment;
/// ```
fn written_after_the_claim(
    metadata: &std::fs::Metadata,
    claim_moment: Option<SystemTime>,
) -> bool {
    // What: the claim's moment and this entry's own modification time, either of which the filesystem may not report.
    // Why: only two moments the filesystem answers can be compared, and a missing one keeps the older answer.
    let (Some(claimed), Ok(written)) = (claim_moment, metadata.modified()) else {
        return false;
    };
    return written > claimed;
}

/// What:
///  Whether the destination entry is the same kind of thing as the staged one,
/// though its bytes,
///  mode or link text differ.
/// Why:
///   A file kept where the stage needs a directory,
/// or a directory kept where it needs a file,
/// is a shape the rest of the installation cannot be written into:
/// the entries below a file have no parent directory to land in,
/// so that state stops the copy and is named instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsTheSameKind = (entry, metadata) => entry.kind === 'file' ? metadata.isFile() : entry.kind === 'symlink' ? metadata.isSymbolicLink() : metadata.isDirectory();
/// ```
fn holds_the_same_kind(
    entry: &WorktreeCopyEntry,
    metadata: &std::fs::Metadata,
) -> bool {
    // `match` on the staged kind: each kind asks the one question the filesystem answers for it.
    return match entry.kind {
        EntryKind::File => metadata.is_file(),
        EntryKind::Symlink => metadata.file_type().is_symlink(),
        EntryKind::Directory => metadata.is_dir(),
    };
}

/// What:
///  The selected paths absent from the destination,
///  and the entries there the worktree itself wrote,
/// after every other existing entry has been proven identical.
/// Why:
///   The open question of issue 6339 is whether the copy could skip an entry the worktree wrote itself,
/// and this answers it:
/// an entry whose destination bytes were written after the moment the claim this copy runs under was written
/// is kept as the worktree holds it and the copy goes on,
/// while an entry written before that moment still stops the copy before any mutation.
/// The moment is the claim file's own modification time,
/// and `worktree_copy_stage_claim::claim_moment` says why that record and not the stage's or the journal's;
/// no moment at all keeps the older rule whole.
/// An entry of another kind than the stage's is never kept,
///  for the reason [`holds_the_same_kind`] gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function preflightDestination({ stageRoot, destinationRoot, entries, claim }): Promise<Preflight>;
/// ```
pub fn preflight_destination(
    stage_root: &Path,
    destination_root: &Path,
    entries: &[WorktreeCopyEntry],
    claim: DestinationClaim<'_>,
) -> Result<Preflight, WorktreeCopyError> {
    let mut absent: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut kept: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        let destination_path: PathBuf =
            filesystem_path(destination_root, entry.relative_path.as_slice())?;
        // `match` on the existing entry: an absent path is recorded, a claimed directory is accepted, anything else must be identical, kept or refused.
        match lstat_or_absent(destination_path.as_path())? {
            None => {
                absent.insert(entry.relative_path.clone());
            }
            Some(metadata) => {
                let claimed_directory: bool = entry.kind == EntryKind::Directory
                    && metadata.is_dir()
                    && claim.intended.contains(&entry.relative_path);
                if claimed_directory {
                    continue;
                }
                if !entry_matches(stage_root, destination_root, entry)? {
                    // An entry something wrote after the claim is the worktree's own and is kept; one written before it stops the copy
                    // unless this copy was told to keep every existing entry of the staged kind.
                    if holds_the_same_kind(entry, &metadata)
                        && (claim.keep_existing_differences
                            || written_after_the_claim(&metadata, claim.moment))
                    {
                        kept.push(entry.relative_path.clone());
                        continue;
                    }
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
    return Ok(Preflight {
        absent,
        kept,
    });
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
///  `TheWorktreeIsNotTheOneProven` is the directory it fills being another directory than the one it started in,
///  whose created paths must not be removed from it.
/// Why:
///  A rollback removes the paths this installation recorded creating,
///  and those names were made in the directory the copy was for:
///  once that directory is gone or replaced,
///  a removal by the same names reaches another program's files,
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
///  What a finished installation answers:
///  how many selected entries it created,
///  and the entries it kept because the worktree wrote them after its copy was claimed.
/// Why:
///   The caller reports both:
/// the count is what the copy brought,
///  and the kept names are what the person is told the copy left as the worktree holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Installed = { copied: number; kept: string[] };
/// ```
#[derive(Debug)]
pub struct Installed {
    /// The number of selected entries this installation created.
    pub(crate) copied: usize,
    /// The repository paths kept as the worktree holds them,
    /// in manifest order,
    /// being the entries something wrote there after this copy claimed its stage,
    /// or every differing entry the staged kind the fallback copy was told to keep.
    pub(crate) kept: Vec<Vec<u8>>,
    /// Whether the kept entries were kept because this copy was told to keep every existing one.
    pub(crate) kept_existing_differences: bool,
}

/// What:
///  Installs a whole stage into the destination,
/// or rolls back its own paths and reports what it kept.
/// Why:
///   A failed installation ends with the destination as it was before,
/// apart from paths the rollback could not prove were its own;
/// and an installation whose worktree is gone rolls nothing back,
///  because the names it would remove belong to whatever stands there now.
/// An entry the worktree itself wrote after the moment the copy's claim was written is never written over:
/// the installation keeps it,
///  and the answer names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installSnapshot({ stageRoot, destinationRoot, entries, claim, priorCreations }): Promise<Installed>;
/// ```
pub fn install_snapshot(
    stage_root: &Path,
    destination_root: &Path,
    entries: &[WorktreeCopyEntry],
    claim: DestinationClaim<'_>,
    prior: &[InstalledPath],
    recorder: &mut dyn InstallRecorder,
    ceiling: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling,
) -> Result<Installed, WorktreeCopyError> {
    let mut created: Vec<InstalledPath> = prior.to_vec();
    match install_all(
        stage_root,
        destination_root,
        entries,
        claim,
        &mut created,
        recorder,
        ceiling,
    ) {
        Ok(installed) => return Ok(installed),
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
    claim: DestinationClaim<'_>,
    created: &mut Vec<InstalledPath>,
    recorder: &mut dyn InstallRecorder,
    ceiling: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling,
) -> Result<Installed, InstallFailure> {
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
    let proven: Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId> =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination_root);
    let keep_existing_differences: bool = claim.keep_existing_differences;
    let preflight: Preflight = preflight_destination(stage_root, destination_root, entries, claim)?;
    let absent: BTreeSet<Vec<u8>> = preflight.absent;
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
        if crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination_root)
            != proven
        {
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
    // What: the modes go on every staged file the worktree does not hold itself.
    // Why: an entry the copy kept is the worktree's own, so its mode is as the program that wrote it left it.
    apply_entry_modes(destination_root, entries, preflight.kept.as_slice())?;
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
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
    return Ok(Installed {
        copied: selected,
        kept: preflight.kept,
        kept_existing_differences: keep_existing_differences,
    });
}

/// Installation controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_install_tests.rs"]
mod tests;

//! What:
//! Every record file one run judges:
//! its own scope's,
//! and the record of each recorded folder that exists when the run has a candidate to judge.
//! Why:
//! A worktree that installed a package keeps the entry that says the tool made it,
//! and a checkout whose lock no longer declares the row still has to be able to remove that install;
//! so the record travels with the lock the retirement already reads.
//! An install with nothing to remove starts from its own lock,
//! its own record and the programs the exposure folder holds,
//! and reads no other folder's files unless one of those has an entry to judge.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function heldRecords(ctx: Context): HeldRecord[];  // throws
//! ```

/// Imports the sorted set the files are deduplicated through.
use std::collections::BTreeSet;
/// Imports the path types a record file and its scope root are held by.
use std::path::PathBuf;

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the folder record's evidence.
use super::super::super::installed_folders::{
    FolderEvidence,
    evidence_of,
};
/// Imports the scope kinds whose folder record is read.
use super::super::super::scope::ScopeKind;
/// Imports the side-by-side reader that asks other folders together.
use super::super::super::the_reads_of_other_folders_side_by_side::read_side_by_side;
/// Imports the record it reads,
/// the file it lives in,
/// the scope test,
/// and the warning an unreadable file earns.
use super::{
    HeldRecord,
    Record,
    physical_path,
    read_record,
    record_file,
    record_file_under,
};

/// What:
/// One other folder's record file and the facts its read needs.
/// Why:
/// The read runs on a pool thread and owns its paths and scope kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRecordToRead = { file: string; root: string; scopeKind: ScopeKind; ownRootPhysical: string };
/// ```
#[derive(Clone)]
struct OtherRecordToRead {
    /// The record file of that folder.
    file: PathBuf,
    /// The folder whose record it is.
    root: PathBuf,
    /// The scope kind the record is decoded for.
    scope_kind: ScopeKind,
    /// This run's own root,
    /// resolved once.
    own_root_physical: PathBuf,
}

/// What:
/// One other folder's record as read,
/// or nothing when it is this run's own folder reached by another path.
/// Why:
/// The caller keeps the order the folder record gave and skips a warning from another tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRecordRead = { file: string; root: string; record: Record; warning?: string };
/// ```
struct OtherRecordRead {
    /// The record file that was read.
    file: PathBuf,
    /// The folder whose record it is.
    root: PathBuf,
    /// The record read from the file.
    record: Record,
    /// The warning an unreadable file answered with.
    warning: Option<String>,
}

/// What:
/// Reads one other folder's record on a pool thread.
/// Why:
/// Every folder's record is read beside the others,
/// and the folder's roots are compared before the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneOtherRecord(state) {
///   if (physicalFolderPath(state.root) === state.ownRootPhysical) return undefined;
///   const [record, warning] = readRecord(state.scopeKind, state.file);
///   return { file: state.file, root: state.root, record, warning };
/// }
/// ```
fn read_one_other_record(state: OtherRecordToRead) -> Option<OtherRecordRead> {
    if physical_path(&state.root) == state.own_root_physical {
        return None;
    }
    let (record, warning): (Record, Option<String>) = read_record(state.scope_kind, &state.file);
    return Some(OtherRecordRead {
        file: state.file,
        root: state.root,
        record,
        warning,
    });
}

/// What:
/// The record of this scope,
/// or the failure that a record this release cannot read is.
/// Why:
/// Every caller reads its own record first,
/// and a broken one is reported rather than read as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOwnRecord(ctx: Context): HeldRecord  // throws
/// ```
fn read_own_record(ctx: &Context) -> Result<HeldRecord, ToolchainError> {
    let own: PathBuf = record_file(ctx);
    let (record, unreadable): (Record, Option<String>) = read_record(ctx.scope.kind, &own);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    return Ok(HeldRecord {
        file: own,
        root: ctx.scope.root.clone(),
        record,
    });
}

/// What:
/// This scope's record followed by every other recorded folder's record that exists,
/// and the folder record evidence read to find them.
/// Why:
/// A full read is needed once a candidate must be judged by the locks and other records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendTheOtherRecords(ctx, own): [HeldRecord[], FolderEvidence | undefined]  // throws
/// ```
fn append_the_other_records(
    ctx: &Context,
    own: HeldRecord,
) -> Result<(Vec<HeldRecord>, Option<FolderEvidence>), ToolchainError> {
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    seen.insert(own.file.clone());
    let mut held: Vec<HeldRecord> = vec![own];
    if ctx.scope.kind != ScopeKind::Repo {
        return Ok((held, None));
    }
    // What: the recorded folders that exist, or `None` when the record cannot be read.
    // Why: reading another folder's record only ever keeps an install where this run would otherwise remove it,
    //  so an unreadable record costs removals and never makes one; the locks, which a removal does rest on,
    //  refuse the run instead when they cannot be read, so the reader of the locks reads it itself.
    let evidence: FolderEvidence = match evidence_of(ctx.scope, false) {
        Ok(found) => found,
        Err(_) => return Ok((held, None)),
    };
    let own_root_physical: PathBuf = physical_path(&ctx.scope.root);
    let mut to_read: Vec<OtherRecordToRead> = Vec::new();
    for entry in &evidence.existing {
        if entry.folder == ctx.scope.root {
            continue;
        }
        let Some(file) = record_file_under(ctx, &entry.folder) else {
            continue;
        };
        to_read.push(OtherRecordToRead {
            file,
            root: entry.folder.clone(),
            scope_kind: ctx.scope.kind,
            own_root_physical: own_root_physical.clone(),
        });
    }
    // What: each other folder's record read beside the others, in folder-record order.
    // Why: reading many records one after another spends the sum of the slow disk stalls on a busy file system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = readSideBySide(toRead, readOneOtherRecord);
    // ```
    let answers: Vec<Option<OtherRecordRead>> = read_side_by_side(to_read, read_one_other_record);
    for answer in answers.into_iter().flatten() {
        if !seen.insert(answer.file.clone()) {
            continue;
        }
        if answer.warning.is_some() {
            // Another folder's record is not this tree's to repair: a run that stopped for it would keep the
            // daily update from installing anything until someone edited that tree, so it is left out and the
            // installs it names are not judged here.
            continue;
        }
        held.push(HeldRecord {
            file: answer.file,
            root: answer.root,
            record: answer.record,
        });
    }
    return Ok((held, Some(evidence)));
}

/// What:
/// Every record file this run judges,
/// reading other folders only when this folder has a candidate to judge.
/// Why:
/// An idle install asks no other folder's files;
/// one that has an entry to judge asks them all,
/// as carefully as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function heldRecordsForRetirement(ctx, thisRun): [HeldRecord[], FolderEvidence | undefined]  // throws
/// ```
pub fn held_records_for_retirement(
    ctx: &Context,
    this_run: Option<super::super::ThisRun<'_>>,
) -> Result<(Vec<HeldRecord>, Option<FolderEvidence>), ToolchainError> {
    let own: HeldRecord = read_own_record(ctx)?;
    if ctx.scope.kind != ScopeKind::Repo {
        return Ok((vec![own], None));
    }
    let own_only: [HeldRecord; 1] = [own.clone()];
    let entry_to_judge: bool =
        super::super::the_plan::a_judged_entry_stands(ctx, &own_only, this_run);
    let local_leftovers: bool =
        !super::super::leftovers_nothing_records_from(ctx, &own_only).is_empty();
    if !entry_to_judge && !local_leftovers {
        return Ok((vec![own], None));
    }
    return append_the_other_records(ctx, own);
}

/// What:
/// Every record file `list` and `prune` read:
/// their own scope's and the record of each recorded folder that exists for a repository scope.
/// Why:
/// whoever types one of them asks about all installs,
/// so an entry only another folder holds is judged also when this folder has nothing to judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function heldRecords(ctx: Context): HeldRecord[]  // throws
/// ```
pub fn held_records(ctx: &Context) -> Result<Vec<HeldRecord>, ToolchainError> {
    return Ok(held_records_and_evidence(ctx)?.0);
}

/// What:
/// Every record file this run judges and the folder record evidence it read to find them,
/// or `None` when the folder record was not read for this scope or could not be read.
/// Why:
/// The retirement's lock reader needs the same folder record evidence,
/// and reading it once answers both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function heldRecordsAndEvidence(ctx: Context): [HeldRecord[], FolderEvidence | undefined]  // throws
/// ```
pub fn held_records_and_evidence(
    ctx: &Context
) -> Result<(Vec<HeldRecord>, Option<FolderEvidence>), ToolchainError> {
    let own: HeldRecord = read_own_record(ctx)?;
    return append_the_other_records(ctx, own);
}

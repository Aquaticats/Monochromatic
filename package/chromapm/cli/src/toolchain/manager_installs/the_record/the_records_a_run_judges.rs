//! What:
//! Every record file one run judges:
//! its own scope's,
//! and the record of each worktree Git reports for this repository.
//! Why:
//! A worktree that installed a package keeps the entry that says the tool made it,
//! and a checkout whose lock no longer declares the row still has to be able to remove that install;
//! so the record travels with the lock the retirement already reads.
//! A worktree whose folder is gone is skipped,
//! because reading a record can only keep an install where a run would otherwise remove it.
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
/// Every record file this run judges:
/// its own,
/// then the record of each recorded folder that exists for a repository scope.
/// Why:
/// A worktree that installed a package keeps the entry that says the tool made it,
/// and a checkout whose lock no longer declares the row still has to be able to remove that install;
/// so the record travels with the lock the retirement already reads.
/// A worktree whose directory is gone is skipped when Git marks it prunable,
/// and one that is missing otherwise refuses the run,
/// which is what the known locks do with the same list.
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
/// and reading it once answers both;
/// a `None` makes that reader read the folder record itself,
/// so it refuses a record it cannot read and reads the other scope's folders too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function heldRecordsAndEvidence(ctx: Context): [HeldRecord[], FolderEvidence | undefined]  // throws
/// ```
pub fn held_records_and_evidence(
    ctx: &Context
) -> Result<(Vec<HeldRecord>, Option<FolderEvidence>), ToolchainError> {
    let own: PathBuf = record_file(ctx);
    let (record, unreadable): (Record, Option<String>) = read_record(ctx.scope.kind, &own);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    seen.insert(own.clone());
    let mut held: Vec<HeldRecord> = vec![HeldRecord {
        file: own,
        root: ctx.scope.root.clone(),
        record,
    }];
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
    for entry in &evidence.existing {
        if entry.folder == ctx.scope.root || physical_path(&entry.folder) == own_root_physical {
            continue;
        }
        let Some(file) = record_file_under(ctx, &entry.folder) else {
            continue;
        };
        if !seen.insert(file.clone()) {
            continue;
        }
        let (from_it, warning): (Record, Option<String>) = read_record(ctx.scope.kind, &file);
        if warning.is_some() {
            // Another folder's record is not this tree's to repair: a run that stopped for it would keep the
            // daily update from installing anything until someone edited that tree, so it is left out and the
            // installs it names are not judged here.
            continue;
        }
        held.push(HeldRecord {
            file,
            root: entry.folder.clone(),
            record: from_it,
        });
    }
    return Ok((held, Some(evidence)));
}

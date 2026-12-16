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
/// Imports the scope kinds a worktree list is read for.
use super::super::super::scope::ScopeKind;
/// Imports the worktrees Git reports.
use super::super::super::worktrees::listed_worktrees;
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
/// then the record of each worktree `git worktree list` reports for a repository scope.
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
    let own: PathBuf = record_file(ctx);
    let (record, unreadable): (Record, Option<String>) = read_record(ctx.scope.kind, &own);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    // What: the worktrees Git reports, or none when Git cannot answer.
    // Why: reading another worktree's record only ever keeps an install where this run would otherwise remove it,
    //  so an answer Git could not give costs removals and never makes one; the locks, which a removal does rest on,
    //  refuse the run instead when they cannot be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktrees = listedWorktrees(runner, root) ?? [];
    // ```
    let worktrees = listed_worktrees(ctx.runner, &ctx.scope.root).unwrap_or_default();
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    seen.insert(physical_path(&own));
    let mut held: Vec<HeldRecord> = vec![HeldRecord {
        file: own,
        root: ctx.scope.root.clone(),
        record,
    }];
    if ctx.scope.kind != ScopeKind::Repo {
        return Ok(held);
    }
    for worktree in worktrees {
        let Some(file) = record_file_under(ctx, &worktree.directory) else {
            continue;
        };
        let physical: PathBuf = physical_path(&file);
        if !seen.insert(physical) {
            continue;
        }
        let (from_it, warning): (Record, Option<String>) = read_record(ctx.scope.kind, &file);
        if warning.is_some() {
            // Another worktree's record is not this tree's to repair: a run that stopped for it would keep the
            // daily update from installing anything until someone edited that tree, so it is left out and the
            // installs it names are not judged here.
            continue;
        }
        held.push(HeldRecord {
            file,
            root: worktree.directory,
            record: from_it,
        });
    }
    return Ok(held);
}

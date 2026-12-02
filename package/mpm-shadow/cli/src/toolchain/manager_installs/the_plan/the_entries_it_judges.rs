//! What:
//! One entry a run judges by the locks and the manager:
//! the record file it lives in,
//! the list of that file it came from,
//! and why it is judged at all.
//! Why:
//! The row pass answers three of four cases without a manager or a lock:
//! a row that still asks for the same install keeps it,
//! a row whose install failed keeps it too,
//! and a replace no install run proved is left to `install`.
//! What remains is judged by the locks and the manager,
//! and every answer has to put the entry back where it was,
//! or the write that follows would erase the only memory of the install.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Slot = 'installs' | 'superseded';
//! type Judged = { file: string; slot: Slot; entry: Entry; because: RemovalBecause };
//! function keep(plan: Plan, entry: Entry, slot: Slot): void;
//! ```

/// Imports the path type the record file is held by.
use std::path::PathBuf;

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `LockedTool` from `super::super::super::model`.
use super::super::super::model::LockedTool;
/// Imports the plan whose records an entry is put back into,
/// and why an entry is judged.
use super::super::the_plan::{
    Plan,
    RemovalBecause,
    ThisRun,
};
/// Imports the entry type,
/// the scope test,
/// and why an entry is judged.
use super::super::the_record::{
    Entry,
    this_scope,
};

/// What:
/// Which list of a record file an entry was read from,
/// so an entry that stays goes back where it came from.
/// Why:
/// A superseded install is not the one the row asks for now,
/// and keeping it under `installs` would make a later run judge it as the row's current install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Slot = 'installs' | 'superseded';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Slot {
    /// The installs the rows of the lock asked for.
    Installs,
    /// The installs a later install of the same row replaced.
    Superseded,
}

/// What:
/// The row of this scope's lock with this id,
/// or `None` when the record is not this scope's or no row declares the id.
/// Why:
/// A worktree's record names installs its own lock asked for,
/// and this scope's lock says nothing about them;
/// and an entry another row of this scope's lock declares is not one whose row left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRowOf(ctx: Context, id: string, ownRecord: boolean): LockedTool | undefined
/// ```
pub(super) fn the_row_of<'a>(
    ctx: &'a Context,
    id: &str,
    own_record: bool,
) -> Option<&'a LockedTool> {
    if !own_record {
        return None;
    }
    return ctx
        .tools
        .iter()
        .find(|tool| return tool.declaration.id == id);
}

/// What:
/// One entry a run does not decide from the row pass,
/// with the record file it lives in,
/// the list it came from,
/// and why it is judged.
/// Why:
/// The row pass answers three of four cases without a manager or a lock:
/// a row that still asks for the same install keeps it,
/// a row whose install failed keeps it too,
/// and a replace no install run proved is left to `install`.
/// What remains is judged by the locks and the manager,
/// and every answer has to put the entry back where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Judged = { file: string; slot: Slot; entry: Entry; because: RemovalBecause };
/// ```
pub(super) struct Judged {
    /// The record file the entry lives in.
    pub(super) file: PathBuf,
    /// The list of that file the entry came from.
    pub(super) slot: Slot,
    /// The entry to judge.
    pub(super) entry: Entry,
    /// Why it is judged.
    pub(super) because: RemovalBecause,
    /// Whether this run's own lock is the one that declares the row.
    /// A row of another checkout's lock is that checkout's to replace,
    /// and this run only keeps the install while the row exists.
    pub(super) own: bool,
}

/// The methods of `Plan`.
impl Plan {
    /// What:
    /// Puts `entry` back into the record of its scope,
    /// in the list it came from.
    /// Why:
    /// Every "it stays" answer has to put the entry back,
    /// or the write that follows would erase the only memory of the install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keep(entry: Entry, slot: Slot): void
    /// ```
    pub(super) fn keep(
        &mut self,
        entry: &Entry,
        slot: Slot,
    ) {
        for one in self.held.iter_mut() {
            if !this_scope(&entry.scope, &one.root) {
                continue;
            }
            match slot {
                Slot::Installs => {
                    one.record.installs.insert(entry.id.clone(), entry.clone());
                }
                Slot::Superseded => {
                    if !one.record.superseded.contains(entry) {
                        one.record.superseded.push(entry.clone());
                    }
                }
            }
            return;
        }
    }
}

/// What:
/// Whether this run's install of the row failed,
/// which only an install run can say.
/// Why:
/// An install run passes the rows that failed and `prune --managers` passes nothing at all,
/// so "no run" and "a run without this id" are different answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisRunFailedIt(thisRun: ThisRun | undefined, id: string): boolean
/// ```
pub(super) fn this_run_failed_it(
    this_run: Option<ThisRun<'_>>,
    id: &str,
) -> bool {
    return this_run.is_some_and(|run| return run.failed.iter().any(|one| return one == id));
}

/// What:
/// Whether this run itself installed or completed the row,
/// which is the only proof a record may be renewed on.
/// Why:
/// The record's version is the identity a manager's listing is judged by,
/// so an entry brought to a version this tool never put there makes a person's own install read as this tool's
/// and removes it with the row
/// (the second-pass read of `0.2.7-alpha.25`,
/// F2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisRunInstalledIt(thisRun: ThisRun | undefined, id: string): boolean
/// ```
pub(super) fn this_run_installed_it(
    this_run: Option<ThisRun<'_>>,
    id: &str,
) -> bool {
    return this_run.is_some_and(|run| return run.installed.iter().any(|one| return one == id));
}

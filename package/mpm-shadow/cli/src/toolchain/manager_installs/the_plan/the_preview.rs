//! What:
//! What `list` prints about the records:
//! one line per install the next `install` would remove,
//! the lines for what it would leave,
//! and nothing written.
//! Why:
//! `install` prints its sentences under its own verb,
//! and `list` has to say the same things about the same records without touching anything,
//! so the preview is built from the plan the removal works from and adds no rule of its own.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leftovers(ctx: Context): Preview;  // throws
//! export function theRemovalOf(removal: PlannedRemoval, removed: boolean): string;
//! ```

/// Imports the path type a record file is named by.
use std::path::Path;

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports `ScopeKind` from `super::super::super::scope`,
/// the scope whose record a control reads back.
use super::super::super::scope::ScopeKind;
/// Imports the plan the preview is built from,
/// which re-exports the preview type this file holds.
use super::super::the_plan::{
    Plan,
    PlannedRemoval,
    RemovalBecause,
    plan_the_retirement,
};
/// Imports the records a run reads,
/// and the record a control reads back.
use super::super::the_record::{
    HeldRecord,
    Record,
    held_records,
    read_record,
};
/// Imports the sentences the lines are made of.
use super::super::the_sentences::{
    the_removal_sentence,
    the_replaced_removal_sentence,
};

/// What `list` prints about the record:
/// one line per install the next `install` would remove,
/// the lines for what it would leave,
/// and whether that makes the scope drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preview = { notices: string[]; removals: string[]; stays: string[]; drifted: boolean; kept: number; keptUnread: number };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Preview {
    /// What the run could not read and what that answer keeps,
    /// in one line each,
    /// printed before any line about a removal.
    pub notices: Vec<String>,
    /// The lines,
    /// one per recorded install the lock no longer asks for and the manager still lists.
    pub removals: Vec<String>,
    /// The lines for what stays and what is only forgotten,
    /// which `install` prints the same way.
    pub stays: Vec<String>,
    /// Whether any install the tool would remove is still there.
    pub drifted: bool,
    /// How many recorded installs stay only because a known lock still names them,
    /// which the summary names so `tools in sync` is not read as `nothing of the sort is installed`.
    pub kept: usize,
    /// How many recorded installs stay only because a known lock could not be read.
    pub kept_unread: usize,
}

/// What:
/// The sentence one planned removal prints,
/// chosen by why it is judged.
/// Why:
/// A row that left and a row that now asks for another install read differently,
/// and a person reading `prune --managers` before `install` runs needs the second to say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRemovalOf(removal: PlannedRemoval, removed: boolean): string
/// ```
pub fn the_removal_of(
    removal: &PlannedRemoval,
    removed: bool,
) -> String {
    return match &removal.because {
        RemovalBecause::RowLeft => the_removal_sentence(&removal.entry, removed),
        RemovalBecause::Replaced {
            now,
        } => the_replaced_removal_sentence(&removal.entry, now, removed),
    };
}

/// What:
/// What `list` prints about the records:
/// one line per install the next `install` would remove,
/// the lines for what it would leave,
/// and nothing written.
/// Why:
/// `list` read every tool in sync while a removed row's package was still first on `PATH` (issue 6687),
/// so it now names what the lock no longer asks for and says what would take it away,
/// and it says what `install` would say about what stays,
/// because the two read one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftovers(ctx: Context): Preview  // throws
/// ```
pub fn leftovers(ctx: &Context) -> Result<Preview, ToolchainError> {
    let held: Vec<HeldRecord> = held_records(ctx)?;
    let plan: Plan = plan_the_retirement(ctx, &held, None, &[])?;
    let mut preview: Preview = Preview::default();
    // What: what this run could not read and what that answer kept, before any line about a removal.
    // Why: `list` prints the lines of what stays after the leftovers it would remove, and a notice that arrives after
    //  the removal it explains has explained a decision already shown (F2 of the second-pass read of
    //  `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // preview.notices = [...plan.notices];
    // ```
    preview.notices.extend(plan.notices.iter().cloned());
    for one in &plan.removals {
        preview.removals.push(the_removal_of(one, false));
    }
    for sentence in plan.forgotten.iter().chain(plan.left.iter()) {
        preview.stays.push(sentence.clone());
    }
    preview.drifted = !plan.removals.is_empty();
    preview.kept = plan.kept_by_a_lock;
    preview.kept_unread = plan.kept_unread;
    return Ok(preview);
}

/// What:
/// The record under `file`,
/// as `read_record` takes it.
/// Why:
/// A control plants a record for a folder and reads it back,
/// and the plan takes the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRecordIn(scope: 'repo' | 'global', file: string): Record
/// ```
pub fn the_record_in(
    scope: ScopeKind,
    file: &Path,
) -> Record {
    let (record, _unreadable): (Record, Option<String>) = read_record(scope, file);
    return record;
}

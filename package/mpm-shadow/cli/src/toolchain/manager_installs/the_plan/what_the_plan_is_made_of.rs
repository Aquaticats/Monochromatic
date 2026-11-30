//! What:
//! What the plan is made of:
//! why one recorded install is judged,
//! the removal it plans,
//! and the records,
//! removals and sentences the run ends with.
//! Why:
//! These types are the vocabulary a reader meets before the walk that fills them,
//! and the file that walks the records is near the crate's code-line limit,
//! so the vocabulary stands in a file of its own and `the_plan` re-exports it.
//! A caller imports from `the_plan` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RemovalBecause = { kind: 'row-left' } | { kind: 'replaced'; now: string };
//! export type PlannedRemoval = { file: string; entry: Entry; because: RemovalBecause };
//! export type Plan = { held: HeldRecord[]; removals: PlannedRemoval[]; left: string[]; forgotten: string[]; keptByALock: number; keptUnread: number };
//! ```

/// Imports the path type a record file and a removal are held by.
use std::path::PathBuf;

/// Imports the records and the entry a removal names.
use super::super::the_record::{
    Entry,
    HeldRecord,
};

/// What:
/// Why one recorded install is judged at all,
/// which decides the sentence a removal prints.
/// Why:
/// An install whose row left and one a later install replaced are both removed,
/// but a sentence that said the lock declares no such row any more would be false for the second,
/// so the reason travels with the removal rather than being guessed from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalBecause = { kind: 'row-left' } | { kind: 'replaced'; now: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemovalBecause {
    /// No row of this scope's lock declares the row the install was made for.
    RowLeft,
    /// The row is still declared and now asks for another install,
    /// which this run's install of it made.
    Replaced {
        /// What the row asks for now,
        /// in words.
        now: String,
    },
}

/// What:
/// One install the plan names for removal:
/// the record file its entry lives in,
/// the entry,
/// and why it goes.
/// Why:
/// What a manager installed is one install for the account,
/// so a removal may belong to another worktree's record,
/// and the file has to travel with the entry for the write-back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedRemoval = { file: string; entry: Entry; because: RemovalBecause };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedRemoval {
    /// The record file the entry lives in.
    pub file: PathBuf,
    /// The recorded install.
    pub entry: Entry,
    /// Why it is judged.
    pub because: RemovalBecause,
}

/// What:
/// What the retirement plans to do with the recorded installs:
/// the records as they stand after the run,
/// the entries it removes,
/// and one sentence per entry it leaves,
/// including the ones it only forgets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plan = { held: HeldRecord[]; removals: PlannedRemoval[]; notices: string[]; left: string[]; forgotten: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Plan {
    /// The records after the run,
    /// which is what a real run writes back and a dry run does not.
    pub held: Vec<HeldRecord>,
    /// The entries whose manager install is there and is this tool's to remove.
    pub removals: Vec<PlannedRemoval>,
    /// One sentence per entry that stays,
    /// saying what it is and why nothing was removed.
    pub left: Vec<String>,
    /// What this run could not read and the entries that answer keeps,
    /// in the order they were decided and before any removal is named.
    /// It stands apart from `left` because `install` prints removals before the lines of `left`,
    /// and a notice about a question that could not be read has to be read before the removals it holds back
    /// (F2 of the second-pass read of `0.2.7-alpha.29`).
    pub notices: Vec<String>,
    /// One sentence per entry the manager no longer lists at all,
    /// which is only forgotten.
    pub forgotten: Vec<String>,
    /// How many entries stay only because a known lock still names them or still declares their row,
    /// which `list`'s summary counts apart from drift.
    pub kept_by_a_lock: usize,
    /// How many entries stay only because a known lock could not be read,
    /// which is a different sentence from the one above and is counted apart.
    pub kept_unread: usize,
}

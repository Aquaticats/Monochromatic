//! What:
//! The decision one planner hands the removal protocol:
//! the units it would remove,
//! the incremental directories it would remove,
//! why,
//! and what it says about the units it kept or took one by one.
//! Why:
//! The sweep,
//! the size caps and the age rule decide in one shape,
//! and the protocol that carries a decision out reads that shape and nothing of the rule behind it.
//! The vocabulary sits in a file of its own because `src/lean_unit_removal.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Removals = { units: Unit[]; incremental: IncrementalDirectory[]; reason: string; unitNotes: string[]; keptNotes: string[]; withoutAUseFile: number; withheld: number };
//! export interface Planner { plan(units: ProfileUnits, now: number): Removals }
//! ```

/// The unit and the incremental directory a decision names.
use crate::lean_unit_reader::{
    IncrementalDirectory,
    ProfileUnits,
    Unit,
};

/// What a planner decided to remove.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Removals {
    /// Whole units.
    pub units: Vec<Unit>,
    /// Incremental directories.
    pub incremental: Vec<IncrementalDirectory>,
    /// Why,
    /// for the log line.
    pub reason: String,
    /// What a planner says about one unit of `units`,
    /// in the same order,
    /// and fewer entries than units when it says one thing for all of them.
    /// Why:
    /// The age rule names the file that proved nothing read the unit,
    /// which of its two times decided and how old that time read,
    /// and one rule-wide line would lose the unit it is about.
    pub unit_notes: Vec<String>,
    /// What a planner says about units it kept although they looked old enough,
    /// such as a unit that holds no file a reusing build reads.
    pub kept_notes: Vec<String>,
    /// How many units the planner kept without judging their age,
    /// because no file of theirs is one a reusing build reads.
    pub without_a_use_file: usize,
    /// How many units the planner kept unjudged for another reason the pass states once,
    /// such as a file system that has not recorded reads for the whole bar yet.
    pub withheld: usize,
    /// The first second at which this planner's answer can differ by age alone,
    /// or nothing when no age changes it.
    pub next_due: Option<i64>,
}

/// Something that decides,
/// from what a profile directory holds,
/// what to remove.
pub trait Planner {
    /// The decision for these units at this time.
    fn plan(
        &self,
        units: &ProfileUnits,
        now: i64,
    ) -> Removals;
}

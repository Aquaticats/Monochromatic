//! What:
//!  Which parts of one control-group reading were answered,
//!  and whether a new reading answers every part of the one it would replace.
//! Why:
//!  A control group is made file by file and gives its files up one at a time while
//!  its directory goes;
//!  a reading taken during that loss must not replace the whole reading before it,
//!  or a check judged on it would be told no bound of its own failed it.
//!  The rule is separate from the reader so both the scope reader and the watch use one answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const partsOf = (sample) => { ... }; const answersEveryPartOf = ({ read, kept }) => { ... };
//! ```

/// Import the ordered map holding named figures and named counter files.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// One control-group reading as the parts this rule compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CgroupReading = Record<string, number | Record<string, number>>
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CgroupReading {
    /// Every named figure the reading answered.
    pub figures: BTreeMap<String, u64>,
    /// Every counter file the reading answered,
    /// by its field name and then counter name.
    pub counters: BTreeMap<String, BTreeMap<String, u64>>,
}

/// List every figure and every counter of every counter file one reading answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partsOf({ sample }: { sample: CgroupReading }): Set<string>
/// ```
pub fn parts_of(reading: &CgroupReading) -> BTreeSet<String> {
    let mut parts: BTreeSet<String> = BTreeSet::new();
    for figure_name in reading.figures.keys() {
        parts.insert(figure_name.clone());
    }
    for (field_name, counters) in &reading.counters {
        for counter_name in counters.keys() {
            let part: String = format!("{field_name}.{counter_name}");
            parts.insert(part);
        }
    }
    return parts;
}

/// Whether the new reading answers every part of the reading it would replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersEveryPartOf({ read, kept }: { read?: CgroupReading; kept?: CgroupReading }): boolean
/// ```
pub fn answers_every_part_of(
    read: Option<&CgroupReading>,
    kept: Option<&CgroupReading>,
) -> bool {
    // Nothing kept replaces nothing, so the first reading is always accepted.
    let previous: &CgroupReading = match kept {
        Some(reading) => reading,
        None => return true,
    };
    // A missing new reading cannot answer the parts of the kept one.
    let current: &CgroupReading = match read {
        Some(reading) => reading,
        None => return false,
    };
    let kept_parts: BTreeSet<String> = parts_of(previous);
    let answered_parts: BTreeSet<String> = parts_of(current);
    for part in &kept_parts {
        if !answered_parts.contains(part) {
            return false;
        }
    }
    return true;
}

/// Sidecar tests for the whole-reading rule.
#[cfg(test)]
#[path = "scope_accounting_whole_readings_tests.rs"]
mod tests;

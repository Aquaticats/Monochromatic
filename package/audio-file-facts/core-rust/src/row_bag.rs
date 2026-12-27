//! Rows collected by label:
//! duplicate values stand once and different values share one row.

/// Import the public row type.
use crate::public_types::FactRow;
/// Import the text cleaner.
use crate::words::clean_text;

/// One row being collected:
/// its label,
/// its distinct values and whether its text stands below.
#[derive(Clone, Debug)]
struct RowValue {
    /// Label of the row.
    label: String,
    /// Distinct values in first-seen order.
    values: Vec<String>,
    /// Whether the value stands below its label over the whole width.
    stands_below: bool,
    /// Most exact date rank accepted for this row,
    /// when its values are ranked dates.
    rank: Option<u8>,
}

/// A list of rows by label,
/// in the order labels were first seen.
#[derive(Clone, Debug, Default)]
pub(crate) struct RowBag {
    /// Rows in first-seen order.
    entries: Vec<RowValue>,
}

/// Collecting values into a row per label.
impl RowBag {
    /// Makes an empty bag.
    pub(crate) fn new() -> RowBag {
        return RowBag {
            entries: Vec::new(),
        };
    }

    /// Adds a value under its label,
    /// keeping one copy of an equal value.
    pub(crate) fn add_value(&mut self, label: &str, value: &str, stands_below: bool) {
        let cleaned = clean_text(value);
        if cleaned.is_empty() {
            return;
        }
        for entry in self.entries.iter_mut() {
            if entry.label == label {
                if !entry.values.contains(&cleaned) {
                    entry.values.push(cleaned);
                }
                if stands_below {
                    entry.stands_below = true;
                }
                return;
            }
        }
        self.entries.push(RowValue {
            label: label.to_string(),
            values: vec![cleaned],
            stands_below,
            rank: None,
        });
    }

    /// Adds a dated value,
    /// keeping the most exact rank and every distinct value at that rank.
    pub(crate) fn add_ranked(&mut self, label: &str, value: &str, rank: u8) {
        let cleaned = clean_text(value);
        if cleaned.is_empty() {
            return;
        }
        for entry in self.entries.iter_mut() {
            if entry.label == label {
                match entry.rank {
                    Some(existing) if existing > rank => return,
                    Some(existing) if existing == rank => {
                        if !entry.values.contains(&cleaned) {
                            entry.values.push(cleaned);
                        }
                        return;
                    }
                    _ => {
                        entry.rank = Some(rank);
                        entry.values.clear();
                        entry.values.push(cleaned);
                        return;
                    }
                }
            }
        }
        self.entries.push(RowValue {
            label: label.to_string(),
            values: vec![cleaned],
            stands_below: false,
            rank: Some(rank),
        });
    }

    /// Whether the bag has no rows yet.
    pub(crate) fn is_empty(&self) -> bool {
        return self.entries.is_empty();
    }

    /// The joined value of one label,
    /// when the bag has it.
    pub(crate) fn joined_value(&self, label: &str) -> Option<String> {
        for entry in self.entries.iter() {
            if entry.label == label {
                return Some(entry.values.join("; "));
            }
        }
        return None;
    }

    /// Turns the collected rows into finished rows,
    /// common labels first in the given order.
    pub(crate) fn rows_in_order(&self, priority: &[&str]) -> Vec<FactRow> {
        let mut ordered: Vec<&RowValue> = self.entries.iter().collect();
        ordered.sort_by_key(|entry| {
            priority
                .iter()
                .position(|label| *label == entry.label)
                .unwrap_or(priority.len())
        });
        let mut rows: Vec<FactRow> = Vec::new();
        for entry in ordered {
            rows.push(FactRow {
                label: entry.label.clone(),
                value: entry.values.join("; "),
                stands_below_its_label: entry.stands_below,
            });
        }
        return rows;
    }
}

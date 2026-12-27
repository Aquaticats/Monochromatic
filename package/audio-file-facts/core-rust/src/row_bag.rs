//! Rows collected by label:
//! duplicate values stand once and different values share one row.

/// Import the map from label to row entry.
use std::collections::HashMap;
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
    /// Position of each label in `entries`.
    by_label: HashMap<String, usize>,
}

/// Collecting values into a row per label.
impl RowBag {
    /// Makes an empty bag.
    pub(crate) fn new() -> RowBag {
        return RowBag {
            entries: Vec::new(),
            by_label: HashMap::new(),
        };
    }

    /// Says whether a row with this label already has a value.
    pub(crate) fn has_label(&self, label: &str) -> bool {
        return self.by_label.contains_key(label);
    }

    /// Adds a value under its label,
    /// keeping one copy of an equal value.
    pub(crate) fn add_value(&mut self, label: &str, value: &str, stands_below: bool) {
        let cleaned = clean_text(value);
        if cleaned.is_empty() {
            return;
        }
        if let Some(index) = self.by_label.get(label) {
            let entry = &mut self.entries[*index];
            if !entry.values.contains(&cleaned) {
                entry.values.push(cleaned);
            }
            if stands_below {
                entry.stands_below = true;
            }
            return;
        }
        let index = self.entries.len();
        self.entries.push(RowValue {
            label: label.to_string(),
            values: vec![cleaned],
            stands_below,
            rank: None,
        });
        self.by_label.insert(label.to_string(), index);
    }

    /// Adds a dated value,
    /// keeping the most exact rank and every distinct value at that rank.
    pub(crate) fn add_ranked(&mut self, label: &str, value: &str, rank: u8) {
        let cleaned = clean_text(value);
        if cleaned.is_empty() {
            return;
        }
        if let Some(index) = self.by_label.get(label) {
            let entry = &mut self.entries[*index];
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
        let index = self.entries.len();
        self.entries.push(RowValue {
            label: label.to_string(),
            values: vec![cleaned],
            stands_below: false,
            rank: Some(rank),
        });
        self.by_label.insert(label.to_string(), index);
    }

    /// Turns the collected rows into finished rows,
    /// common labels first in the given order.
    pub(crate) fn rows_in_order(&self, priority: &[&str]) -> Vec<FactRow> {
        let mut ordered: Vec<&RowValue> = self.entries.iter().collect();
        ordered.sort_by_key(|entry| {
            let rank = priority
                .iter()
                .position(|label| {
                    return *label == entry.label;
                })
                .unwrap_or(priority.len());
            return rank;
        });
        let mut rows: Vec<FactRow> = Vec::new();
        for entry in ordered {
            let mut value = entry.values.join("; ");
            if !entry.stands_below {
                value = value.replace('\n', " ");
            }
            rows.push(FactRow {
                label: entry.label.clone(),
                value,
                stands_below_its_label: entry.stands_below,
            });
        }
        return rows;
    }
}

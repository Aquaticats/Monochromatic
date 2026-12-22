//! What:
//!  An insertion-ordered set of names matching the JavaScript `Set` the scanner uses.
//! Why:
//!  Importer closure output is ordered by first discovery,
//!  so replacing the set with a sorted set would reorder returned module names.
//!  The ordered vector keeps that behavior and the membership table keeps lookups cheap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = new Set<string>();
//! ```

/// Import the sorted membership table used beside the ordered list.
use std::collections::BTreeSet;

/// Import JSON serialization so tests compare the set as an array.
use serde::Serialize;
/// Import the serializer trait for the manual array serialization.
use serde::Serializer;

/// Names in first-insertion order with fast membership checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StringSet { entries: string[] = []; }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StringSet {
    /// Names in insertion order.
    entries: Vec<String>,
    /// Membership table kept in step with the ordered list.
    present: BTreeSet<String>,
}

/// Serialize the set as the JSON array of its ordered names.
impl Serialize for StringSet {
    /// Write the entries array to the serializer.
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return self.entries.serialize(serializer);
    }
}

/// Constructors and set operations used by the scanners.
impl StringSet {
    /// An empty set.
    pub fn new() -> StringSet {
        return StringSet {
            entries: Vec::new(),
            present: BTreeSet::new(),
        };
    }

    /// Add a name when it is not already present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// names.add(name);
    /// ```
    pub fn insert(
        &mut self,
        name: String,
    ) -> bool {
        if self.present.contains(&name) {
            return false;
        }
        self.present.insert(name.clone());
        self.entries.push(name);
        return true;
    }

    /// Whether a name is present.
    pub fn contains(
        &self,
        name: &str,
    ) -> bool {
        return self.present.contains(name);
    }

    /// Remove a name,
    /// keeping the order of the remainder.
    pub fn remove(
        &mut self,
        name: &str,
    ) -> bool {
        let Some(at) = self.entries.iter().position(|entry| return entry == name) else {
            return false;
        };
        self.entries.remove(at);
        self.present.remove(name);
        return true;
    }

    /// Names in insertion order.
    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        return self.entries.iter();
    }

    /// Number of distinct names.
    pub fn len(&self) -> usize {
        return self.entries.len();
    }

    /// Whether the set holds no name.
    pub fn is_empty(&self) -> bool {
        return self.entries.is_empty();
    }

    /// Take the ordered names out of the set.
    pub fn into_entries(self) -> Vec<String> {
        return self.entries;
    }

    /// Insert every entry of another ordered set in that set's order.
    pub fn extend_entries(
        &mut self,
        other: StringSet,
    ) {
        for name in other.into_entries() {
            self.insert(name);
        }
    }
}

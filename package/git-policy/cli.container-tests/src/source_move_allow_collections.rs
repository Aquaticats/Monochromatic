//! What:
//!  Ordered string maps and sets matching JavaScript `Map` and `Set` insertion order.
//! Why:
//!  The allow-list port iterates folder graphs and proofs in the order a move builds them,
//!  while JSON objects and `BTreeMap` sort their keys.
//!  These small wrappers keep insertion order for iteration and membership for lookups.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const map = new Map<string, V>();
//! // const set = new Set<string>();
//! ```

/// Import serialization support for the wire shapes of the allow-list port.
use serde::Serialize;
/// Import the map serializer trait for custom ordered-map serialization.
use serde::ser::SerializeMap;
/// Import sorted maps for key membership indexes.
use std::collections::BTreeMap;
/// Import sorted sets for key membership indexes.
use std::collections::BTreeSet;

/// A string set that keeps insertion order while testing membership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const set = new Set<string>();
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrderedStringSet {
    /// The items in the order first inserted.
    items: Vec<String>,
    /// Membership index for the inserted items.
    seen: BTreeSet<String>,
}

/// Insertion,
/// membership and iteration of an ordered string set.
impl OrderedStringSet {
    /// Build an empty set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Set<string>();
    /// ```
    pub fn new() -> Self {
        return Self {
            items: Vec::new(),
            seen: BTreeSet::new(),
        };
    }

    /// Build a set from values in their given order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Set<string>(values);
    /// ```
    pub fn from_values(values: &[String]) -> Self {
        let mut set: Self = Self::new();
        for value in values {
            set.insert(value.clone());
        }
        return set;
    }

    /// Add one value and answer whether it was new.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// set.add(value);
    /// ```
    pub fn insert(
        &mut self,
        value: String,
    ) -> bool {
        if !self.seen.insert(value.clone()) {
            return false;
        }
        self.items.push(value);
        return true;
    }

    /// Whether the set holds one value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// set.has(value);
    /// ```
    pub fn contains(
        &self,
        value: &str,
    ) -> bool {
        return self.seen.contains(value);
    }

    /// The items in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...set];
    /// ```
    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        return self.items.iter();
    }

    /// The number of items.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// set.size;
    /// ```
    pub fn len(&self) -> usize {
        return self.items.len();
    }

    /// Whether the set holds no items.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// set.size === 0;
    /// ```
    pub fn is_empty(&self) -> bool {
        return self.items.is_empty();
    }
}

/// Serialize the ordered set as an array in insertion order.
impl Serialize for OrderedStringSet {
    /// Write each item in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...set];
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        return serializer.collect_seq(self.items.iter());
    }
}

/// A string-keyed map that keeps insertion order while indexing keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const map = new Map<string, V>();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderedStringMap<V> {
    /// Key and value pairs in first-insertion order.
    entries: Vec<(String, V)>,
    /// Each key's index in `entries`.
    positions: BTreeMap<String, usize>,
}

/// Default construction for an ordered map.
impl<V> Default for OrderedStringMap<V> {
    /// Build an empty ordered map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Map<string, V>();
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// Insertion,
/// lookup and iteration of an ordered string map.
impl<V> OrderedStringMap<V> {
    /// Build an empty map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Map<string, V>();
    /// ```
    pub fn new() -> Self {
        return Self {
            entries: Vec::new(),
            positions: BTreeMap::new(),
        };
    }

    /// Insert or replace one key's value,
    /// keeping its first position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.set(key, value);
    /// ```
    pub fn insert(
        &mut self,
        key: String,
        value: V,
    ) {
        if let Some(position) = self.positions.get(&key).copied() {
            self.entries[position].1 = value;
            return;
        }
        self.positions.insert(key.clone(), self.entries.len());
        self.entries.push((key, value));
    }

    /// Read one key's value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.get(key);
    /// ```
    pub fn get(
        &self,
        key: &str,
    ) -> Option<&V> {
        let position: usize = self.positions.get(key).copied()?;
        return Some(&self.entries[position].1);
    }

    /// Read one key's value mutably.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const holder = map.get(key);
    /// ```
    pub fn get_mut(
        &mut self,
        key: &str,
    ) -> Option<&mut V> {
        let position: usize = self.positions.get(key).copied()?;
        return Some(&mut self.entries[position].1);
    }

    /// Whether one key stands in the map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.has(key);
    /// ```
    pub fn contains_key(
        &self,
        key: &str,
    ) -> bool {
        return self.positions.contains_key(key);
    }

    /// Iterate key and value pairs in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.entries();
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        return self
            .entries
            .iter()
            .map(|entry| return (&entry.0, &entry.1));
    }

    /// Iterate keys in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.keys();
    /// ```
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        return self.entries.iter().map(|entry| return &entry.0);
    }

    /// Iterate values in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.values();
    /// ```
    pub fn values(&self) -> impl Iterator<Item = &V> {
        return self.entries.iter().map(|entry| return &entry.1);
    }

    /// The number of keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.size;
    /// ```
    pub fn len(&self) -> usize {
        return self.entries.len();
    }

    /// Whether the map holds no keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// map.size === 0;
    /// ```
    pub fn is_empty(&self) -> bool {
        return self.entries.is_empty();
    }
}

/// Serialize the ordered map as a JSON object.
impl<V: Serialize> Serialize for OrderedStringMap<V> {
    /// Write the map entries in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.fromEntries(map);
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.entries.len()))?;
        for (key, value) in &self.entries {
            map.serialize_entry(key, value)?;
        }
        return map.end();
    }
}

//! Storage parts and sorted-entry helpers for the in-memory table of track gains.
//!
//! What:
//! This sibling module holds the one-part and one-snapshot record types,
//! the fixed part size constants,
//! and the pure sorted-entry operations that insert,
//! replace,
//! remove,
//! split,
//! rebalance,
//! and search immutable gain parts.
//! Why:
//! The public table module and its batch writer share these operations while each file stays under the code-line limit;
//! parts are immutable shared values so a write copies only the part it changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Implementation detail of gains_of_tracks_held_in_memory.ts.
//! ```

/// Import the shared pointer that keeps one immutable part alive across snapshots and readers.
/// What:
///     `Arc` is a thread-safe reference-counted pointer,
/// sibling of single-threaded `Rc` and single-owner `Box`.
/// Why:
///     Snapshots share parts through `Arc` clones instead of copying their entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared object references need no explicit Arc type in TS.
/// ```
use std::sync::Arc;

/// Import the compile-time byte-size query used by the held-bytes estimate.
/// What:
///     `size_of` returns the fixed byte size of a Rust type.
/// Why:
///     The measurement test counts the snapshot,
/// part,
/// and entry struct sizes beside the entry payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Type sizes are not queried in TS.
/// ```
#[cfg(test)]
use std::mem::size_of;

/// Import the eight-byte track key type shared with the public table module.
/// What:
///     `TrackGainKey` is the opaque eight-byte key derived from a track's path or address.
/// Why:
///     Every part entry and search helper orders and compares keys of this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackGainKey } from "./gains_of_tracks_held_in_memory.ts";
/// ```
use super::TrackGainKey;

/// What:
///     `const PART_ENTRIES: usize` is the largest number of sorted key-and-gain entries one immutable part holds.
///     `usize` (sibling `u32`) matches `Vec` lengths and indexing without casts.
/// Why:
///     Fixed-size parts bound the work one write copies without copying the whole table;
///     a part holds 1024 entries,
///     about twelve kilobytes of key-and-gain pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PART_ENTRIES = 1024;
/// ```
pub(super) const PART_ENTRIES: usize = 1024;

/// What:
///     `const MIN_PART_ENTRIES: usize` is the smallest entry count a part normally keeps before it is rebalanced.
/// Why:
///     Keeping parts at least a quarter full bounds how many part pointers a snapshot needs,
///     so one write never copies an ever-growing list of tiny parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_PART_ENTRIES = PART_ENTRIES / 4;
/// ```
pub(super) const MIN_PART_ENTRIES: usize = PART_ENTRIES / 4;

/// What:
///     `struct GainEntry` is one stored pair:
///     the eight-byte track key and the four-byte `f32` gain.
/// Why:
///     The table holds nothing else of a cache row,
///     so one entry is twelve bytes of key and gain;
///     `f64` would be eight bytes where the gain is four,
///     and `Option<f32>` would add a stored "not known" variant the design forbids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GainEntry = { key: Uint8Array; gain: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(super) struct GainEntry {
    /// The opaque eight-byte key of the measured track.
    pub(super) tagged_key: TrackGainKey,
    /// The track's four-byte `f32` normalization gain.
    pub(super) gain: f32,
}

/// What:
///     `const STATE_BITS: u8 = 0x0F` names the four bits of a stored key's byte `STATE_BYTE` that hold
///     what is known of the track beside its gain (`ranked.rs`).
///     Sibling:
///     a fifth field,
///     which would grow the entry to thirteen bytes,
///     too large for a million tracks in the share.
/// Why:
///     Sixty of the digest's bits still tell a million tracks apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_BITS = 0x0f;
/// ```
pub(super) const STATE_BITS: u8 = 0x0F;

/// Which of a key's eight bytes holds the state:
/// a middle one,
/// so that keys counted up from either end stay apart,
/// as tests make them.
pub(super) const STATE_BYTE: usize = 3;

/// A key without its state bits,
/// as every search and comparison uses it.
pub(super) fn bare_key(key: TrackGainKey) -> TrackGainKey {
    // What:     `u64::from_le_bytes` reads the eight bytes as one number whose lowest byte is the first;
    //           `<< (8 * STATE_BYTE)` moves the bits to their byte; `& !` clears them and `to_le_bytes` gives the bytes back.
    // Why:      Writing one byte of a copy and reading all eight makes the processor wait, and a fill
    //           compares a key per stored entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return key & ~STATE_BITS;
    // ```
    let state_bits: u64 = u64::from(STATE_BITS) << (8 * STATE_BYTE);
    return (u64::from_le_bytes(key) & !state_bits).to_le_bytes();
}

/// A bare key with a track's state written into it.
pub(super) fn tagged_key(
    key: TrackGainKey,
    state: u8,
) -> TrackGainKey {
    // What:     `|=` sets the state's bits in the cleared place.
    let mut tagged: TrackGainKey = bare_key(key);
    tagged[STATE_BYTE] |= state & STATE_BITS;
    return tagged;
}

/// Reading a stored entry.
impl GainEntry {
    /// The entry's key without its state.
    pub(super) fn key(&self) -> TrackGainKey {
        return bare_key(self.tagged_key);
    }

    /// The state stored in the entry's key.
    pub(super) fn state(&self) -> u8 {
        return self.tagged_key[STATE_BYTE] & STATE_BITS;
    }
}

/// What:
///     `struct Part` is one immutable sorted run of gain entries,
///     with at most `PART_ENTRIES` entries.
///     `Box<[GainEntry]>` (siblings `Vec<GainEntry>` and `&[GainEntry]`) is an owned fixed-length heap slice;
///     `Vec` would carry extra spare capacity and `&[GainEntry]` borrows storage owned elsewhere.
/// Why:
///     A part is shared through `Arc` between snapshots and swapped as one unit when a write touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = { entries: ReadonlyArray<GainEntry> };
/// ```
pub(super) struct Part {
    /// The sorted entries of this part,
    /// ordered by key.
    pub(super) entries: Box<[GainEntry]>,
}

/// What:
///     `struct TableSnapshot` is one immutable view of the whole table:
///     its sorted list of non-overlapping parts,
///     its total entry count,
///     and the entry bound in force.
/// Why:
///     A reader loads one snapshot and sees a consistent table and capacity together,
///     while a writer publishes a snapshot that shares every unchanged part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TableSnapshot = { parts: ReadonlyArray<Part>; entryCount: number; maxEntries: number };
/// ```
pub(super) struct TableSnapshot {
    /// The sorted parts whose key ranges do not overlap.
    pub(super) parts: Vec<Arc<Part>>,
    /// The total number of entries across all parts.
    pub(super) entry_count: usize,
    /// The most entries the table may hold under the current budget.
    pub(super) max_entries: usize,
}

/// Methods of the snapshot.
impl TableSnapshot {
    /// What:
    ///     `TableSnapshot::empty` builds the snapshot with no parts,
    ///     no entries,
    ///     and the given entry bound.
    /// Why:
    ///     A new table and a cleared table both start from this empty snapshot while keeping their capacity.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static empty(maxEntries: number): TableSnapshot { return { parts: [], entryCount: 0, maxEntries }; }
    /// ```
    pub(super) fn empty(max_entries: usize) -> TableSnapshot {
        // What:     Construct the empty snapshot with an empty part list, zero entries, and the given bound.
        // Why:      This is the shared starting state for a new or cleared table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { parts: [], entryCount: 0, maxEntries };
        // ```
        return TableSnapshot {
            parts: Vec::new(),
            entry_count: 0,
            max_entries,
        };
    }
}

/// What:
///     `key_is_startable` reports whether `key` appears in the sorted startable-key list.
/// Why:
///     Both single writes and batches ask this membership question with one binary search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyIsStartable(startableKeys: Uint8Array[], key: Uint8Array): boolean {
///   return binarySearch(startableKeys, key) >= 0;
/// }
/// ```
pub(super) fn key_is_startable(
    startable_keys: &[TrackGainKey],
    key: &TrackGainKey,
) -> bool {
    // What:     Binary-search the sorted startable keys for the borrowed key.
    // Why:      Membership stays logarithmic in the startable list length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startableKeys.some((candidate) => equalBytes(candidate, key));
    // ```
    return startable_keys.binary_search(key).is_ok();
}

/// What:
///     `append_balanced_parts` appends `entries` to `new_parts` as one or more sorted parts of at most `PART_ENTRIES` entries.
/// Why:
///     A batch merge can add many keys to one old part at once and must split the result into fixed-size balanced parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendBalancedParts(newParts: Part[], entries: GainEntry[]): void {
///   while (entries.length > PART_ENTRIES) {
///     const leftLength = Math.floor(entries.length / 2);
///     const right = entries.splice(leftLength);
///     newParts.push(partFromEntries(entries));
///     entries = right;
///   }
///   newParts.push(partFromEntries(entries));
/// }
/// ```
pub(super) fn append_balanced_parts(
    new_parts: &mut Vec<Arc<Part>>,
    entries: Vec<GainEntry>,
) {
    // What:     Take ownership of the sorted entries as the remaining run to split.
    // Why:      Each loop pushes one part and keeps the tail for further splitting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = entries;
    // ```
    let mut remaining: Vec<GainEntry> = entries;
    // What:     Loop until the remaining run fits in one fixed-size part.
    // Why:      Every part must stay at or below `PART_ENTRIES` entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (remaining.length > PART_ENTRIES) { ... }
    // ```
    while remaining.len() > PART_ENTRIES {
        // What:     Split the run at its midpoint.
        // Why:      Two halves keep both resulting parts above the minimum and at most the maximum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const leftLength = Math.floor(remaining.length / 2);
        // ```
        let left_length: usize = remaining.len() / 2;
        // What:     Split off the right half into its own vector.
        // Why:      The left half can be pushed as a part while the right half continues splitting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const right = remaining.splice(leftLength);
        // ```
        let right: Vec<GainEntry> = remaining.split_off(left_length);
        // What:     Push the left half as one immutable part.
        // Why:      Its keys sort before every key in the right half.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // newParts.push(partFromEntries(remaining));
        // ```
        new_parts.push(part_from_entries(remaining));
        // What:     Continue with the right half as the remaining run.
        // Why:      The loop splits it again if it still exceeds the part limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // remaining = right;
        // ```
        remaining = right;
    }
    // What:     Push the final run as one immutable part.
    // Why:      It now holds at most `PART_ENTRIES` entries and finishes the append.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // newParts.push(partFromEntries(remaining));
    // ```
    new_parts.push(part_from_entries(remaining));
}

/// What:
///     `replace_gain_in_part` builds a new part equal to `part` except the entry at `entry_index`
///     carries `key` and `gain`.
/// Why:
///     A replacement swaps only the part holding the track and shares every other part unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceGainInPart(part: Part, entryIndex: number, key: Uint8Array, gain: number): Part {
///   const entries = part.entries.slice();
///   entries[entryIndex] = { key, gain };
///   return { entries };
/// }
/// ```
pub(super) fn replace_gain_in_part(
    part: &Part,
    entry_index: usize,
    key: TrackGainKey,
    gain: f32,
) -> Arc<Part> {
    // What:     Allocate the replacement part's entry buffer at exactly the old length.
    // Why:      The entry count is unchanged and the buffer needs no spare capacity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: GainEntry[] = [];
    // ```
    let mut entries: Vec<GainEntry> = Vec::with_capacity(part.entries.len());
    // What:     Walk each old entry with its index, borrowing entries read-only from the part.
    //           `for (index, entry) in ...enumerate()` is Rust's indexed iterator loop;
    //           `.iter()` borrows each element and `.enumerate()` pairs it with its position.
    // Why:      Every entry except the replaced one keeps its exact old key and gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // part.entries.forEach((entry, index) => { ... });
    // ```
    for (index, entry) in part.entries.iter().enumerate() {
        // What:     Check whether this position is the entry being replaced.
        // Why:      Only the matching position receives the new gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index === entryIndex) { ... } else { ... }
        // ```
        if index == entry_index {
            // What:     Push the new key and gain at the replaced position.
            // Why:      The new measurement replaces the old one for this key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push({ key, gain });
            // ```
            entries.push(GainEntry {
                tagged_key: key,
                gain,
            });
        } else {
            // What:     Copy the old borrowed entry by value into the new buffer.
            //           `*entry` dereferences the shared reference to copy the `GainEntry`, which is `Copy`.
            // Why:      Unchanged entries keep their exact keys and gains.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push(entry);
            // ```
            entries.push(*entry);
        }
    }
    // What:     Return the new immutable part holding the replacement buffer.
    // Why:      The snapshot swaps this part in while sharing all other parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { entries };
    // ```
    return part_from_entries(entries);
}

/// What:
///     `part_from_entries` wraps an owned `Vec<GainEntry>` into an immutable `Arc<Part>` with an exact-size slice.
/// Why:
///     Every part built by replacement,
///     insertion,
///     split or rebalance takes the same immutable shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partFromEntries(entries: GainEntry[]): Part { return { entries }; }
/// ```
pub(super) fn part_from_entries(entries: Vec<GainEntry>) -> Arc<Part> {
    // What:     Shrink the vector's allocation to its exact length and wrap it in a shared pointer.
    //           `.into_boxed_slice()` converts the growable `Vec` into a fixed-length owned slice, dropping spare capacity.
    // Why:      A fixed-length slice holds only the entries and makes the per-part overhead predictable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { entries };
    // ```
    return Arc::new(Part {
        entries: entries.into_boxed_slice(),
    });
}

/// What:
///     `find_existing_entry(parts: &[Arc<Part>], key: TrackGainKey) -> Option<(usize, usize)>` locates a key
///     in the sorted non-overlapping parts,
///     returning its `(part index, entry index)` when stored.
/// Why:
///     Reads,
///     replacements and removals all need one search over sorted parts and sorted entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findExistingEntry(parts: Part[], key: Uint8Array): [number, number] | undefined {
///   // binary-search parts by first key, then binary-search the chosen part's entries
/// }
/// ```
pub(super) fn find_existing_entry(
    parts: &[Arc<Part>],
    key: TrackGainKey,
) -> Option<(usize, usize)> {
    // What:     Return the absent option immediately when there are no parts.
    // Why:      An empty table stores no key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length === 0) return undefined;
    // ```
    if parts.is_empty() {
        // What:     Return the absent option.
        // Why:      No part can hold the key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     Start a binary search over part indexes, with `low` inclusive and `high` exclusive.
    // Why:      Parts are sorted by their first key, so the search finds the rightmost part that could hold the key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let low = 0, high = parts.length;
    // ```
    let mut low: usize = 0;
    // What:     Initialize the exclusive upper bound to the part count.
    // Why:      The loop narrows toward the first part whose first key is greater than `key`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let high = parts.length;
    // ```
    let mut high: usize = parts.len();
    // What:     Binary-search while the range has more than one candidate.
    // Why:      Logarithmic search avoids scanning the table's parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (low < high) { ... }
    // ```
    while low < high {
        // What:     Compute the midpoint without overflowing the sum.
        // Why:      Half the range narrows the search each iteration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const middle = low + Math.floor((high - low) / 2);
        // ```
        let middle: usize = low + (high - low) / 2;
        // What:     Compare the candidate part's first entry key with the searched key.
        // Why:      A part whose first key is at or before the searched key may be the one holding it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (parts[middle].entries[0].key() <= key) { ... }
        // ```
        if parts[middle].entries[0].key() <= key {
            // What:     Move the lower bound past the midpoint.
            // Why:      The searched key is at or after this part's first key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // low = middle + 1;
            // ```
            low = middle + 1;
        } else {
            // What:     Move the upper bound to the midpoint.
            // Why:      This part starts after the searched key and cannot hold it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // high = middle;
            // ```
            high = middle;
        }
    }
    // What:     Return the absent option when every part starts after the searched key.
    // Why:      No earlier part can hold a key smaller than the first part's first key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (low === 0) return undefined;
    // ```
    if low == 0 {
        // What:     Return the absent option for a key below the table's first part.
        // Why:      The key is not stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     Choose the last part whose first key is at or before the searched key.
    // Why:      Non-overlapping sorted parts mean only this part can contain the key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partIndex = low - 1;
    // ```
    let part_index: usize = low - 1;
    // What:     Borrow the chosen part's entry list for binary search.
    // Why:      Entries inside a part are sorted by key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = parts[partIndex].entries;
    // ```
    let entries = &parts[part_index].entries;
    // What:     Binary-search the entries by key using a closure that returns the ordering.
    //           `binary_search_by` takes a closure `|entry| return ...`; the `|...|` syntax is a lambda
    //           and the explicit `return` follows this crate's implicit-return lint.
    // Why:      One comparison per step finds an exact key without scanning the part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = binarySearchBy(entries, (entry) => compareBytes(entry.key(), key));
    // ```
    let found: Result<usize, usize> =
        entries.binary_search_by(|entry| return entry.key().cmp(&key));
    // What:     Turn the binary-search result into the present or absent option.
    // Why:      `Ok` carries the exact entry index and `Err` means the key is not stored there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.ok !== undefined ? [partIndex, found.index] : undefined;
    // ```
    return match found {
        // What:     Wrap the found entry and part indexes into the present option.
        // Why:      The caller needs both to replace or remove the entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(entryIndex) => Some((partIndex, entryIndex))
        // ```
        Ok(entry_index) => {
            // What:     Return both positions in the present option.
            // Why:      One lookup result serves reads, replacements and removals.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [partIndex, entryIndex];
            // ```
            Some((part_index, entry_index))
        }
        // What:     Return the absent option when the key is not in this part.
        // Why:      A gap between parts means the key is not stored anywhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(_) => None
        // ```
        Err(_) => {
            // What:     Return the absent option when the key is absent from this part.
            // Why:      Reads only care whether the key is stored.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            None
        }
    };
}

/// What:
///     `find_first_non_startable_entry` scans parts and entries in sorted order for the first stored key
///     that is not in `startable_keys`.
/// Why:
///     At the bound this entry leaves first,
///     so tracks that can start next keep their gains longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstNonStartable(parts: Part[], startableKeys: Uint8Array[]): [number, number] | undefined {
///   for (const [partIndex, part] of parts.entries())
///     for (const [entryIndex, entry] of part.entries.entries())
///       if (!startableKeys.includes(entry.key())) return [partIndex, entryIndex];
///   return undefined;
/// }
/// ```
pub(super) fn find_first_non_startable_entry(
    parts: &[Arc<Part>],
    startable_keys: &[TrackGainKey],
) -> Option<(usize, usize)> {
    // What:     Walk each part with its index, borrowing the part list read-only.
    // Why:      The first non-startable entry in sorted order is a deterministic eviction victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let partIndex = 0; partIndex < parts.length; partIndex++) { ... }
    // ```
    for (part_index, part) in parts.iter().enumerate() {
        // What:     Walk each entry of this part with its index.
        // Why:      The scan may find a non-startable entry inside any part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let entryIndex = 0; entryIndex < part.entries.length; entryIndex++) { ... }
        // ```
        for (entry_index, entry) in part.entries.iter().enumerate() {
            // What:     Test whether this entry's key is absent from the sorted startable list.
            // Why:      An absent key means the track cannot start next and leaves first at the bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (binarySearch(startableKeys, entry.key()) < 0) return [partIndex, entryIndex];
            // ```
            if startable_keys.binary_search(&entry.key()).is_err() {
                // What:     Return the found entry's part and entry indexes.
                // Why:      The caller removes exactly this entry before inserting the new key.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [partIndex, entryIndex];
                // ```
                return Some((part_index, entry_index));
            }
        }
    }
    // What:     Return the absent option when every stored entry is startable or the table is empty.
    // Why:      The caller then handles the all-startable or empty case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `insert_entry(parts: &mut Vec<Arc<Part>>, key: TrackGainKey, gain: f32)` inserts an absent key in sorted order,
///     splitting the receiving part into two halves when it grows past `PART_ENTRIES`.
/// Why:
///     One insertion copies only the receiving part and keeps every part sorted and bounded in size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertEntry(parts: Part[], key: Uint8Array, gain: number): void {
///   // find receiving part, insert at its sorted position, split if over PART_ENTRIES
/// }
/// ```
pub(super) fn insert_entry(
    parts: &mut Vec<Arc<Part>>,
    key: TrackGainKey,
    gain: f32,
) {
    // What:     Handle an empty table by creating its first one-entry part.
    // Why:      There is no existing part to choose or split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length === 0) { parts.push({ entries: [{ key, gain }] }); return; }
    // ```
    if parts.is_empty() {
        // What:     Build a one-element array literal holding the new entry.
        // Why:      The first part starts with exactly this entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = [{ key, gain }];
        // ```
        let entries: [GainEntry; 1] = [GainEntry {
            tagged_key: key,
            gain,
        }];
        // What:     Push a part built from that array converted to a growable `Vec`.
        // Why:      The table now has its first sorted part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(partFromEntries(entries));
        // ```
        parts.push(part_from_entries(Vec::from(entries)));
        // What:     Return after creating the first part.
        // Why:      The insertion is complete.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     Start a binary search over parts to find the last part starting at or before `key`.
    // Why:      The key belongs beside the part whose range is nearest at or below it, keeping part ranges ordered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let low = 0, high = parts.length;
    // ```
    let mut low: usize = 0;
    // What:     Initialize the exclusive upper bound to the part count.
    // Why:      The loop finds the first part starting after `key`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let high = parts.length;
    // ```
    let mut high: usize = parts.len();
    // What:     Binary-search the sorted parts by their first key.
    // Why:      The search is logarithmic in part count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (low < high) { ... }
    // ```
    while low < high {
        // What:     Compute the midpoint of the current range.
        // Why:      Each step halves the candidate parts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const middle = low + Math.floor((high - low) / 2);
        // ```
        let middle: usize = low + (high - low) / 2;
        // What:     Compare the middle part's first key with the inserted key.
        // Why:      A part starting at or before the key is a candidate receiving part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (parts[middle].entries[0].key() <= key) { ... }
        // ```
        if parts[middle].entries[0].key() <= bare_key(key) {
            // What:     Move the lower bound past the midpoint.
            // Why:      The key is at or after this part's start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // low = middle + 1;
            // ```
            low = middle + 1;
        } else {
            // What:     Move the upper bound to the midpoint.
            // Why:      This part starts after the key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // high = middle;
            // ```
            high = middle;
        }
    }
    // What:     Choose the receiving part index: the part before the first part starting after `key`, or the first part.
    // Why:      Inserting into a part starting before the key keeps non-overlapping part order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partIndex = low === 0 ? 0 : low - 1;
    // ```
    let part_index: usize = if low == 0 { 0 } else { low - 1 };
    // What:     Borrow the receiving part's sorted entries for the insertion-position search.
    // Why:      The new entry goes at the sorted position inside this part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldEntries = parts[partIndex].entries;
    // ```
    let old_entries = &parts[part_index].entries;
    // What:     Find the insertion position inside the receiving part by binary search.
    // Why:      The part must remain sorted by key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = binarySearchBy(oldEntries, e => compareBytes(e.key, key));
    // ```
    let found: Result<usize, usize> =
        old_entries.binary_search_by(|entry| return entry.key().cmp(&bare_key(key)));
    // What:     Extract the insertion position from the binary-search error variant.
    // Why:      The caller guarantees the key is absent, so the sorted insertion point is `Err(position)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = found.index;
    // ```
    let position: usize = match found {
        // What:     Handle a defensively matched existing key by replacing it in place.
        // Why:      A duplicate key must never add a second entry to the same table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(existing) => existing
        // ```
        Ok(existing) => existing,
        // What:     Use the error variant's insertion point for an absent key.
        // Why:      This is the normal path for a new measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(insertionPoint) => insertionPoint
        // ```
        Err(insertion_point) => insertion_point,
    };
    // What:     Allocate a replacement buffer one entry larger than the old part.
    // Why:      The insertion copies only this part's entries and adds the new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: GainEntry[] = [];
    // ```
    let mut entries: Vec<GainEntry> = Vec::with_capacity(old_entries.len() + 1);
    // What:     Copy the old entries before the insertion position into the new buffer.
    // Why:      Sorted order is preserved before the new key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...oldEntries.slice(0, position));
    // ```
    entries.extend_from_slice(&old_entries[..position]);
    // What:     Push the new entry at the sorted position.
    // Why:      The new measurement enters the part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push({ key, gain });
    // ```
    entries.push(GainEntry {
        tagged_key: key,
        gain,
    });
    // What:     Copy the old entries after the insertion position into the new buffer.
    // Why:      Sorted order is preserved after the new key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...oldEntries.slice(position));
    // ```
    entries.extend_from_slice(&old_entries[position..]);
    // What:     Check whether the part still fits within its fixed maximum size.
    // Why:      An oversized part must split so one write's part copy stays bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entries.length <= PART_ENTRIES) { parts[partIndex] = partFromEntries(entries); return; }
    // ```
    if entries.len() <= PART_ENTRIES {
        // What:     Replace the receiving part with the new part holding the inserted entry.
        // Why:      The table stays sorted and the snapshot can share every other part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts[partIndex] = partFromEntries(entries);
        // ```
        parts[part_index] = part_from_entries(entries);
        // What:     Return after storing the updated part.
        // Why:      The insertion is complete without a split.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     Compute the split position at the middle of the oversized part.
    // Why:      Two balanced halves keep future inserts bounded and keep both parts above the minimum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const splitAt = Math.floor(entries.length / 2);
    // ```
    let split_at: usize = entries.len() / 2;
    // What:     Split off the right half into its own owned vector.
    // Why:      The two halves become two consecutive sorted parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightEntries = entries.splice(splitAt);
    // ```
    let right_entries: Vec<GainEntry> = entries.split_off(split_at);
    // What:     Store the left half in the original part's slot.
    // Why:      Its keys all sort before the right half's keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts[partIndex] = partFromEntries(entries);
    // ```
    parts[part_index] = part_from_entries(entries);
    // What:     Insert the right half as the next part in the sorted list.
    // Why:      Part order stays sorted and every other part is shared unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.splice(partIndex + 1, 0, partFromEntries(rightEntries));
    // ```
    parts.insert(part_index + 1, part_from_entries(right_entries));
}

/// What:
///     `remove_entry_at(parts: &mut Vec<Arc<Part>>, part_index: usize, entry_index: usize) -> bool` removes one entry,
///     dropping an emptied part and rebalancing an underfilled part,
///     returning whether an entry was removed.
/// Why:
///     Dropping a track removes only its part's entry while keeping the part list compact for bounded write cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEntryAt(parts: Part[], partIndex: number, entryIndex: number): boolean {
///   // rebuild the part without that entry, drop if empty, rebalance if underfull
/// }
/// ```
pub(super) fn remove_entry_at(
    parts: &mut Vec<Arc<Part>>,
    part_index: usize,
    entry_index: usize,
) -> bool {
    // What:     Borrow the targeted part's entries read-only to copy them around the removed position.
    // Why:      The new part keeps every other entry in sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldEntries = parts[partIndex].entries;
    // ```
    let old_entries = &parts[part_index].entries;
    // What:     Return false when the requested entry position is outside the part.
    // Why:      Defensive guard against an impossible index keeps the entry count accurate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entryIndex >= oldEntries.length) return false;
    // ```
    if entry_index >= old_entries.len() {
        // What:     Report that nothing was removed.
        // Why:      The caller leaves the snapshot unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What:     Allocate the replacement buffer one entry shorter than the old part.
    // Why:      Only the affected part is copied; every other part stays shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = [];
    // ```
    let mut entries: Vec<GainEntry> = Vec::with_capacity(old_entries.len() - 1);
    // What:     Copy entries before the removed position.
    // Why:      Their sorted order is unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...oldEntries.slice(0, entryIndex));
    // ```
    entries.extend_from_slice(&old_entries[..entry_index]);
    // What:     Copy entries after the removed position, skipping the removed entry entirely.
    // Why:      The removed key disappears from the part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...oldEntries.slice(entryIndex + 1));
    // ```
    entries.extend_from_slice(&old_entries[entry_index + 1..]);
    // What:     Check whether the part became empty.
    // Why:      An empty part has no key range and must leave the part list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entries.length === 0) { parts.splice(partIndex, 1); return true; }
    // ```
    if entries.is_empty() {
        // What:     Remove the empty part from the part-pointer list.
        // Why:      An empty part would break the first-key range search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.splice(partIndex, 1);
        // ```
        parts.remove(part_index);
        // What:     Report that the entry was removed.
        // Why:      The caller subtracts one from the entry count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
    // What:     Replace the affected part with the new shorter part.
    // Why:      The snapshot shares all other parts unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts[partIndex] = partFromEntries(entries);
    // ```
    parts[part_index] = part_from_entries(entries);
    // What:     Rebalance the part list when the part fell below its minimum occupancy.
    // Why:      Keeping parts from becoming tiny bounds the part-pointer list a future write copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rebalanceUnderfilledPart(parts, partIndex);
    // ```
    rebalance_underfilled_part(parts, part_index);
    // What:     Report that one entry was removed.
    // Why:      The caller updates its entry count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///     `rebalance_underfilled_part` merges or balances `parts[index]` with one adjacent part
///     when the part holds fewer than `MIN_PART_ENTRIES` entries.
/// Why:
///     Keeping parts at least a quarter full bounds the number of parts a snapshot holds and keeps one write's pointer copy small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rebalanceUnderfilledPart(parts: Part[], index: number): void {
///   if (parts.length <= 1 || parts[index].entries.length >= MIN_PART_ENTRIES) return;
///   // combine with next or previous neighbor; merge when it fits, otherwise split evenly
/// }
/// ```
pub(super) fn rebalance_underfilled_part(
    parts: &mut Vec<Arc<Part>>,
    index: usize,
) {
    // What:     Return when there is only one part, because it has no neighbor to rebalance with.
    // Why:      A single underfilled part is the whole table and needs no merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length <= 1) return;
    // ```
    if parts.len() <= 1 {
        // What:     Leave the single part as it is.
        // Why:      There is no neighboring part to combine with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     Return when the part still meets the minimum occupancy.
    // Why:      Balanced parts need no rebuild.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts[index].entries.length >= MIN_PART_ENTRIES) return;
    // ```
    if parts[index].entries.len() >= MIN_PART_ENTRIES {
        // What:     Keep the part unchanged.
        // Why:      Its occupancy is healthy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     Choose the next part as neighbor, or the previous part when this is the last part.
    // Why:      Every part needs one adjacent neighbor to combine with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const neighborIndex = index + 1 < parts.length ? index + 1 : index - 1;
    // ```
    let neighbor_index: usize = if index + 1 < parts.len() {
        index + 1
    } else {
        index - 1
    };
    // What:     Order the two indexes so the left part comes first in key order.
    // Why:      The combined sorted entries must preserve part order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftIndex = Math.min(index, neighborIndex), rightIndex = Math.max(index, neighborIndex);
    // ```
    let left_index: usize = if index < neighbor_index {
        index
    } else {
        neighbor_index
    };
    // What:     Name the right part's index in sorted order.
    // Why:      Concatenating left then right keeps the combined entries sorted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightIndex = Math.max(index, neighborIndex);
    // ```
    let right_index: usize = if index < neighbor_index {
        neighbor_index
    } else {
        index
    };
    // What:     Allocate one buffer sized for both parts' entries together.
    // Why:      The rebalance copies only these two neighboring parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = [];
    // ```
    let mut combined: Vec<GainEntry> =
        Vec::with_capacity(parts[left_index].entries.len() + parts[right_index].entries.len());
    // What:     Append the left part's entries first.
    // Why:      Left keys sort before right keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // combined.push(...parts[leftIndex].entries);
    // ```
    combined.extend_from_slice(&parts[left_index].entries);
    // What:     Append the right part's entries second.
    // Why:      The combined vector is sorted by key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // combined.push(...parts[rightIndex].entries);
    // ```
    combined.extend_from_slice(&parts[right_index].entries);
    // What:     Check whether both parts' entries fit into one fixed-size part.
    // Why:      When they fit, merging removes one part from the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (combined.length <= PART_ENTRIES) { ... }
    // ```
    if combined.len() <= PART_ENTRIES {
        // What:     Store the merged entries in the left part's slot.
        // Why:      The left position keeps key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts[leftIndex] = partFromEntries(combined);
        // ```
        parts[left_index] = part_from_entries(combined);
        // What:     Remove the now-empty right part's slot from the list.
        // Why:      The merged part holds both ranges and the list stays sorted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.splice(rightIndex, 1);
        // ```
        parts.remove(right_index);
        // What:     Return after merging.
        // Why:      No further rebalancing is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     Compute the middle split of the combined entries when one part cannot hold them all.
    // Why:      Splitting evenly restores both parts above the minimum occupancy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const splitAt = Math.floor(combined.length / 2);
    // ```
    let split_at: usize = combined.len() / 2;
    // What:     Split off the right half into its own vector.
    // Why:      Two balanced parts replace the underfilled and neighbor parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightEntries = combined.splice(splitAt);
    // ```
    let right_entries: Vec<GainEntry> = combined.split_off(split_at);
    // What:     Store the left half in the left slot.
    // Why:      Its keys sort before the right half.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts[leftIndex] = partFromEntries(combined);
    // ```
    parts[left_index] = part_from_entries(combined);
    // What:     Store the right half in the right slot.
    // Why:      Both parts now stay within the maximum and above the minimum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts[rightIndex] = partFromEntries(rightEntries);
    // ```
    parts[right_index] = part_from_entries(right_entries);
}

/// What:
///     `evict_snapshot_to_bound` builds one snapshot holding at most `max_entries` entries:
///     entries whose keys are not in `startable_keys` leave first in sorted key order,
///     then startable entries in sorted key order.
/// Why:
///     A lowered budget must drop exactly the entries over the new bound in one published snapshot,
///     keeping tracks that can start next as long as the bound allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evictSnapshotToBound(read: TableSnapshot, maxEntries: number, startableKeys: Uint8Array[]): TableSnapshot | undefined {
///   if (read.entryCount <= maxEntries) return undefined;
///   // pick victims: non-startable first, then startable, and rebuild balanced surviving parts
/// }
/// ```
pub(super) fn evict_snapshot_to_bound(
    read: &TableSnapshot,
    max_entries: usize,
    startable_keys: &[TrackGainKey],
) -> Option<TableSnapshot> {
    // What:     Return the absent option when the table already fits the new entry bound.
    // Why:      A budget change that drops no entries publishes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (read.entryCount <= maxEntries) return undefined;
    // ```
    if read.entry_count <= max_entries {
        // What:     Signal that no snapshot change is needed.
        // Why:      The current snapshot stays as it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     Count how many entries must leave to reach the new bound.
    // Why:      The eviction passes stop once this many victims are chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = read.entryCount - maxEntries;
    // ```
    let mut remaining: usize = read.entry_count - max_entries;
    // What:     Allocate the sorted list of non-startable victim keys.
    // Why:      These leave before any entry of a track that can start next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonStartableVictims: Uint8Array[] = [];
    // ```
    let mut non_startable_victims: Vec<TrackGainKey> = Vec::new();
    // What:     Walk every stored entry in sorted order and take non-startable keys until the count is met.
    // Why:      The table's parts are globally key-sorted, so this records victims deterministically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of read.parts) for (const entry of part.entries) {
    //   if (remaining === 0) break; if (!startableKeys.includes(entry.key())) { victims.push(entry.key()); remaining--; }
    // }
    // ```
    for part in &read.parts {
        for entry in part.entries.iter() {
            if remaining == 0 {
                break;
            }
            if !key_is_startable(startable_keys, &entry.key()) {
                non_startable_victims.push(entry.key());
                remaining -= 1;
            }
        }
    }
    // What:     Allocate the sorted list of startable victim keys for any removals left.
    // Why:      When the bound falls below the startable entries, the earliest startable keys also leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startableVictims: Uint8Array[] = [];
    // ```
    let mut startable_victims: Vec<TrackGainKey> = Vec::new();
    // What:     Walk the parts again and take startable keys while removals remain.
    // Why:      All non-startable keys were already chosen when any removals remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remaining > 0) for (const part of read.parts) for (const entry of part.entries) {
    //   if (remaining === 0) break; if (startableKeys.includes(entry.key())) { victims.push(entry.key()); remaining--; }
    // }
    // ```
    if remaining > 0 {
        for part in &read.parts {
            for entry in part.entries.iter() {
                if remaining == 0 {
                    break;
                }
                if key_is_startable(startable_keys, &entry.key()) {
                    startable_victims.push(entry.key());
                    remaining -= 1;
                }
            }
        }
    }
    // What:     Allocate the surviving entries in sorted order.
    // Why:      The next snapshot is rebuilt from these entries with balanced parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const survivors: GainEntry[] = [];
    // ```
    let mut survivors: Vec<GainEntry> = Vec::with_capacity(max_entries);
    // What:     Copy every entry that is in neither victim list.
    // Why:      Binary search each sorted victim list keeps the filter linear in the table size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of read.parts) for (const entry of part.entries) {
    //   if (binarySearch(nonStartableVictims, entry.key()) < 0 && binarySearch(startableVictims, entry.key()) < 0) survivors.push(entry);
    // }
    // ```
    for part in &read.parts {
        for entry in part.entries.iter() {
            let is_victim: bool = non_startable_victims.binary_search(&entry.key()).is_ok()
                || startable_victims.binary_search(&entry.key()).is_ok();
            if !is_victim {
                survivors.push(*entry);
            }
        }
    }
    // What:     Allocate the next snapshot's balanced part list.
    // Why:      Split the survivors into fixed-size parts so later writes stay bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: Part[] = [];
    // ```
    let mut parts: Vec<Arc<Part>> = Vec::new();
    // What:     Pack the surviving entries into parts unless none survive.
    // Why:      An empty table keeps an empty part list instead of a zero-entry part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (survivors.length > 0) appendBalancedParts(parts, survivors);
    // ```
    if !survivors.is_empty() {
        append_balanced_parts(&mut parts, survivors);
    }
    // What:     Return the next snapshot with the new part list, reduced count, and new bound.
    // Why:      The caller publishes it in one atomic swap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { parts, entryCount: maxEntries, maxEntries };
    // ```
    return Some(TableSnapshot {
        parts,
        entry_count: max_entries,
        max_entries,
    });
}

/// What:
///     `snapshot_held_bytes` estimates the heap bytes one snapshot holds:
///     its own shared allocation,
///     its part-pointer vector,
///     and each part's allocation and entries.
/// Why:
///     The test measures a built table with this estimate and proves the reserved bytes per track cover it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotHeldBytes(snapshot: TableSnapshot): number {
///   let total = 2 * 8 + sizeOf(TableSnapshot) + snapshot.parts.length * 8;
///   for (const part of snapshot.parts) total += 2 * 8 + sizeOf(Part) + part.entries.length * sizeOf(GainEntry);
///   return total;
/// }
/// ```
#[cfg(test)]
pub(super) fn snapshot_held_bytes(snapshot: &TableSnapshot) -> usize {
    // What:     Start with the snapshot's own struct bytes and its shared-pointer control block.
    // Why:      The snapshot allocation itself is part of what the built table holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let total = sizeof(TableSnapshot) + 2 * sizeof(usize);
    // ```
    let mut total: usize = size_of::<TableSnapshot>() + 2 * size_of::<usize>();
    // What:     Add the bytes of the part-pointer vector's allocated slots.
    // Why:      One write copies this pointer list, so its size counts toward the table's memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // total += snapshot.parts.length * sizeof(Arc<Part>);
    // ```
    total += snapshot.parts.capacity() * size_of::<Arc<Part>>();
    // What:     Walk every part and add its share of the held bytes.
    // Why:      Per-part allocations and entry buffers account for the rest of the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of snapshot.parts) { total += ...; }
    // ```
    for part in &snapshot.parts {
        // What:     Add this part's struct, shared-pointer control block, and entry buffer bytes.
        // Why:      These allocations hold the sorted key-and-gain entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // total += sizeof(Part) + 2 * sizeof(usize) + part.entries.length * sizeof(GainEntry);
        // ```
        total += size_of::<Part>() + 2 * size_of::<usize>();
        // What:     Add the exact entry payload bytes for this part.
        // Why:      Each entry is the eight-byte key plus four-byte gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // total += part.entries.length * 12;
        // ```
        total += part.entries.len() * size_of::<GainEntry>();
    }
    // What:     Return the summed snapshot bytes.
    // Why:      The measurement test divides this by the track count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return total;
    // ```
    return total;
}

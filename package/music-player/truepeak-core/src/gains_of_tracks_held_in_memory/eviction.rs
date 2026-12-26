//! Shrinking the in-memory table of track gains to a lowered entry bound.
//!
//! What:
//! `evict_snapshot_to_bound` builds one snapshot with at most the new bound of entries,
//! dropping tracks that cannot start next first,
//! then starts its own snapshot eviction as a sibling of the parts module.
//! Why:
//! the parts module keeps the storage types and sorted-entry helpers while eviction is its own concern,
//! and each file stays under the code-line budget.

/// Import the shared pointer that keeps one immutable part alive across snapshots and readers.
/// What:
///     `Arc` is a thread-safe reference-counted pointer,
/// sibling of single-threaded `Rc` and single-owner `Box`.
/// Why:
///     Each rebuilt balanced part is owned through one of these pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared object references need no explicit Arc type in TS.
/// ```
use std::sync::Arc;

/// Import the eight-byte track key type the victim lists carry.
/// What:
///     `TrackGainKey` is the opaque eight-byte key derived from a track's path or address.
/// Why:
///     Eviction picks these keys out of the stored entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackGainKey } from "../gains_of_tracks_held_in_memory.ts";
/// ```
use super::TrackGainKey;

/// Import the part and snapshot types the rebuilt table uses.
/// What:
///     `Part` is one sorted fixed-size entry run,
///     `TableSnapshot` is one immutable part list,
///     `GainEntry` is one key-and-gain pair.
/// Why:
///     Eviction reads the old snapshot's parts and builds its next snapshot from these shared types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GainEntry, Part, TableSnapshot } from "./parts.ts";
/// ```
use super::parts::{
    GainEntry,
    Part,
    TableSnapshot,
};

/// Import the helpers that test a key and append rebuilt parts.
/// What:
///     `key_is_startable` tests a stored key against the startable list,
///     and `append_balanced_parts` splits survivors into fixed-size parts.
/// Why:
///     Eviction keeps startable entries longest and repacks the survivors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendBalancedParts, keyIsStartable } from "./parts.ts";
/// ```
use super::parts::{
    append_balanced_parts,
    key_is_startable,
};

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

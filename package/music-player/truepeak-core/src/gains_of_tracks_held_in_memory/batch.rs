//! Batch writes and sorted-part merging for the in-memory table of track gains.
//!
//! What:
//! `batch_snapshot` applies many `(key, gain)` measurements in input order to one loaded snapshot,
//! keeping the last gain of a repeated key,
//! then merges every resulting insertion,
//! replacement,
//! and removal into the sorted parts in one pass and returns one next snapshot.
//! Why:
//! The apps fill the table after launch in slices of tracks;
//! publishing once per slice avoids copying the part-pointer list and a part for every single pair.
//! At the bound a batch of non-startable tracks stops adding when the table is full instead of evicting other non-startable entries,
//! while a startable key in the batch still replaces a non-startable entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Implementation detail of gains_of_tracks_held_in_memory.ts.
//! ```

/// Import the ordered map type used to keep one gain per changed key.
/// What:
///     `BTreeMap` is Rust's ordered map from keys to values,
/// kept sorted by key.
///     Its sibling `HashMap` has no order and would need a separate sort before merging into sorted parts.
/// Why:
///     The changed gains are iterated in key order when merged into the sorted parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Map plus an explicit sort, since JS Map preserves insertion order only.
/// ```
use std::collections::BTreeMap;

/// Import the ordered set type used for membership tests over keys.
/// What:
///     `BTreeSet` is Rust's ordered set of keys,
/// sibling of unordered `HashSet` and sorted `Vec`.
/// Why:
///     Original existing keys,
///     evicted original keys,
///     and added keys need sorted ordered membership while the batch is simulated and merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Set with a comparison key for deterministic mini/max checks.
/// ```
use std::collections::BTreeSet;

/// Import the shared pointer that lets an unchanged part be shared into the next snapshot.
/// What:
///     `Arc` is a thread-safe reference-counted pointer,
/// sibling of single-threaded `Rc` and single-owner `Box`.
/// Why:
///     The batch merge pushes clones of every unaffected part into the new snapshot instead of copying its entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared object references need no explicit Arc type in TS.
/// ```
use std::sync::Arc;

/// Import the eight-byte track key type the batch inputs and changes use.
/// What:
///     `TrackGainKey` is the opaque eight-byte key derived from a track's path or address.
/// Why:
///     Every input pair and sorted change carries one key of this fixed size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackGainKey } from "../gains_of_tracks_held_in_memory.ts";
/// ```
use super::TrackGainKey;

/// Import the snapshot,
/// part,
/// and entry types the merge builds and reads.
/// What:
///     `TableSnapshot` is one immutable part list;
///     `Part` is one sorted fixed-size entry run;
///     `GainEntry` is one key-and-gain pair.
/// Why:
///     The batch reads the loaded snapshot and builds its next snapshot from these shared types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TableSnapshot, Part, GainEntry } from "./parts.ts";
/// ```
use super::parts::{
    GainEntry,
    Part,
    TableSnapshot,
};

/// Import the fixed part occupancy floor used by the rebalance pass.
/// What:
///     `MIN_PART_ENTRIES` marks when a part must rebalance after a batch removal.
/// Why:
///     The batch merge rebalances underfull parts to keep the part list compact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MIN_PART_ENTRIES } from "./parts.ts";
/// ```
use super::parts::MIN_PART_ENTRIES;

/// Import the helper that appends a merged entry run as balanced parts.
/// What:
///     `append_balanced_parts` splits a sorted entry vector into parts of at most `PART_ENTRIES` entries.
/// Why:
///     A batch can add many keys to one old part at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendBalancedParts } from "./parts.ts";
/// ```
use super::parts::append_balanced_parts;

/// Import the sorted lookup used to classify input keys against the loaded snapshot.
/// What:
///     `find_existing_entry` locates a key in the sorted non-overlapping parts.
/// Why:
///     The batch must know whether an input key already existed before deciding insertion or replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findExistingEntry } from "./parts.ts";
/// ```
use super::parts::find_existing_entry;

/// Import the startable-key membership test used for eviction priority.
/// What:
///     `key_is_startable` reports whether a key is in the sorted startable list.
/// Why:
///     At the bound only a startable arriving key may evict a non-startable entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keyIsStartable } from "./parts.ts";
/// ```
use super::parts::key_is_startable;

/// Import the underfilled-part rebalance used after merging a batch.
/// What:
///     `rebalance_underfilled_part` merges or balances one underfilled part with its neighbour.
/// Why:
///     Removing entries in a batch can shrink a part below the occupancy floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rebalanceUnderfilledPart } from "./parts.ts";
/// ```
use super::parts::rebalance_underfilled_part;

/// What:
///     `batch_snapshot` computes the next snapshot after applying `measurements` to `read`.
///     It returns `None` when the measurements change nothing.
/// Why:
///     The writer publishes one snapshot for the whole slice while the result matches recording the pairs one by one in order;
///     at the bound a non-startable batch stops adding when full without evicting other non-startable entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function batchSnapshot(read: TableSnapshot, maxEntries: number, startableKeys: Uint8Array[], measurements: [Uint8Array, number][]): TableSnapshot | undefined {
///   // simulate additions/replacements/evictions, then merge changes into sorted parts once
/// }
/// ```
pub(super) fn batch_snapshot(
    read: &TableSnapshot,
    max_entries: usize,
    startable_keys: &[TrackGainKey],
    measurements: &[(TrackGainKey, f32)],
) -> Option<TableSnapshot> {
    // What:     Return the absent option when the batch has no pairs to apply.
    // Why:      An empty batch publishes no new snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (measurements.length === 0) return undefined;
    // ```
    if measurements.is_empty() {
        // What:     Signal that nothing changed.
        // Why:      The writer keeps the current snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     Create the set that remembers keys already classified against the loaded snapshot.
    // Why:      A repeated key in one batch needs one lookup, not a lookup per occurrence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set<Uint8Array>();
    // ```
    let mut seen: BTreeSet<TrackGainKey> = BTreeSet::new();
    // What:     Create the set of input keys that already existed in the loaded snapshot.
    // Why:      Replacements and new insertions follow different count and eviction rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const originalExisting = new Set<Uint8Array>();
    // ```
    let mut original_existing: BTreeSet<TrackGainKey> = BTreeSet::new();
    // What:     Walk every input pair once to classify its key against the loaded snapshot.
    // Why:      The first occurrence of a key decides whether it existed before the batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key] of measurements) { ... }
    // ```
    for &(key, _gain) in measurements {
        // What:     Insert the key into the seen set and test whether this is its first occurrence.
        // Why:      Later occurrences reuse the first classification.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!seen.insert(key)) continue;
        // ```
        if !seen.insert(key) {
            // What:     Skip a repeated key's classification.
            // Why:      Its existence in the loaded snapshot is already known.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Search the loaded snapshot for the first occurrence's key.
        // Why:      The result decides whether the key is an original existing entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = findExistingEntry(read.parts, key);
        // ```
        let found: Option<(usize, usize)> = find_existing_entry(&read.parts, key);
        // What:     Record the key in the original-existing set when the lookup found it.
        // Why:      Original-existing keys do not increase the count when their gain is updated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found) originalExisting.add(key);
        // ```
        if found.is_some() {
            // What:     Insert the found original key into the classification set.
            // Why:      The simulation treats it as an existing entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // originalExisting.insert(key);
            // ```
            original_existing.insert(key);
        }
    }
    // What:     Create the set of original keys evicted during the batch.
    // Why:      The merge must remove them unless a later occurrence reinserts them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removedExisting = new Set<Uint8Array>();
    // ```
    let mut removed_existing: BTreeSet<TrackGainKey> = BTreeSet::new();
    // What:     Create the set of newly added keys that are currently alive in the batch.
    // Why:      Later startable arrivals can evict an earlier added key and sort order picks the earliest one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const addedKeys = new Set<Uint8Array>();
    // ```
    let mut added_keys: BTreeSet<TrackGainKey> = BTreeSet::new();
    // What:     Create the map of final gains for every batch key that ends alive.
    // Why:      The sorted map becomes the change list merged into the parts once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const updates = new Map<Uint8Array, number>();
    // ```
    let mut updates: BTreeMap<TrackGainKey, f32> = BTreeMap::new();
    // What:     Start the running entry count from the loaded snapshot.
    // Why:      Evictions subtract and insertions add one entry to the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let currentCount = read.entryCount;
    // ```
    let mut current_count: usize = read.entry_count;
    // What:     Walk every measurement in input order to simulate recording them one by one.
    // Why:      A repeated key's last gain wins and bound decisions follow the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, gain] of measurements) { ... }
    // ```
    for &(key, gain) in measurements {
        // What:     Test whether the key existed before the batch.
        // Why:      Original and new keys use different alive checks and insertion bookkeeping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isOriginal = originalExisting.has(key);
        // ```
        let is_original: bool = original_existing.contains(&key);
        // What:     Test whether the key is currently alive in the simulated table.
        // Why:      An alive key only updates its gain; an absent key needs insertion or refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const alive = isOriginal ? !removedExisting.has(key) : addedKeys.has(key);
        // ```
        let alive: bool = if is_original {
            !removed_existing.contains(&key)
        } else {
            added_keys.contains(&key)
        };
        // What:     Handle an alive key by recording its latest gain only.
        // Why:      Replacing a stored entry changes no count and never evicts another entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (alive) { updates.set(key, gain); continue; }
        // ```
        if alive {
            // What:     Store the latest gain for this alive key.
            // Why:      A later occurrence replaces the earlier gain in the final snapshot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // updates.set(key, gain);
            // ```
            updates.insert(key, gain);
            // What:     Move to the next measurement.
            // Why:      An updated entry needs no insertion or eviction.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Test whether the table has room for an absent key.
        // Why:      An absent key enters directly while the entry count is below the bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (currentCount < maxEntries) { ... }
        // ```
        if current_count < max_entries {
            // What:     Reinsert an original key that was evicted earlier or mark a new key as added.
            // Why:      The absent key now becomes alive and raises the entry count by one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isOriginal) removedExisting.delete(key); else addedKeys.add(key);
            // ```
            if is_original {
                // What:     Remove the original key from the evicted set.
                // Why:      Its original part entry becomes alive again in the next snapshot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // removedExisting.delete(key);
                // ```
                removed_existing.remove(&key);
            } else {
                // What:     Record the new key in the added set.
                // Why:      Later evictions and the final merge need to know it lives in the batch.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // addedKeys.add(key);
                // ```
                added_keys.insert(key);
            }
            // What:     Store the new key's gain in the updates map.
            // Why:      The merge inserts it at its sorted position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // updates.set(key, gain);
            // ```
            updates.insert(key, gain);
            // What:     Add one to the running entry count.
            // Why:      The table now holds one more entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentCount += 1;
            // ```
            current_count += 1;
            // What:     Move to the next measurement.
            // Why:      The key is handled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Check whether the arriving absent key is a track that can start next.
        // Why:      At the bound a non-startable batch entry stops adding, while a startable one may replace a non-startable entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!keyIsStartable(startableKeys, key)) continue;
        // ```
        if !key_is_startable(startable_keys, &key) {
            // What:     Skip this non-startable absent key without evicting another non-startable entry.
            // Why:      A fill larger than the table stops adding at the bound instead of churning.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Look for the first stored non-startable entry across original parts.
        // Why:      A non-startable entry leaves before any startable entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existingVictim = firstNonStartableAlive(read.parts, startableKeys, removedExisting);
        // ```
        let existing_victim: Option<TrackGainKey> =
            find_first_non_startable_alive(&read.parts, startable_keys, &removed_existing);
        // What:     Find the first non-startable new key added earlier in this batch.
        // Why:      Batch-added entries join the same sorted victim set as original entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addedVictim = [...addedKeys].find((candidate) => !keyIsStartable(...));
        // ```
        let added_victim: Option<TrackGainKey> = added_keys
            .iter()
            .find(|candidate| return !key_is_startable(startable_keys, candidate))
            .copied();
        // What:     Choose the smaller-keyed non-startable victim.
        // Why:      Single writes evict the first non-startable entry in sorted key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let victim = smallerKey(existingVictim, addedVictim);
        // ```
        let mut victim: Option<TrackGainKey> = smaller_key(existing_victim, added_victim);
        // What:     Handle the case where every alive entry is startable.
        // Why:      A startable arrival still keeps the table at its bound by evicting one startable entry, as one-by-one recording does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!victim) victim = smallerKey(firstAlive(...), firstAdded(...));
        // ```
        if victim.is_none() {
            // What:     Find the first alive original entry in sorted order.
            // Why:      It is the startable victim when no non-startable entry exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const existingFirst = firstAlive(read.parts, removedExisting);
            // ```
            let existing_first: Option<TrackGainKey> =
                find_first_alive(&read.parts, &removed_existing);
            // What:     Find the smallest alive key added earlier in the batch.
            // Why:      Added entries join the same sorted startable victim order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const addedFirst = addedKeys.values().next().value;
            // ```
            let added_first: Option<TrackGainKey> = added_keys.iter().next().copied();
            // What:     Choose the smaller-keyed startable victim.
            // Why:      It matches the first entry single recording would evict.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // victim = smallerKey(existingFirst, addedFirst);
            // ```
            victim = smaller_key(existing_first, added_first);
        }
        // What:     Extract the chosen victim or skip when no alive entry exists.
        //           `let Some(...) = ... else { ... }` binds a present option and exits the loop body otherwise.
        // Why:      A full table with a positive bound always has a victim, and the empty case must not panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!victim) continue;
        // ```
        let Some(victim_key) = victim else {
            // What:     Skip the arrival when no victim could be chosen.
            // Why:      The table cannot be overfilled on an impossible empty full state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        };
        // What:     Remove the victim from the added set or mark its original entry removed.
        // Why:      The victim leaves the table before the new startable key enters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!addedKeys.delete(victimKey)) removedExisting.add(victimKey);
        // updates.delete(victimKey);
        // ```
        if added_keys.remove(&victim_key) {
            // What:     Drop the evicted batch-added key's gain update.
            // Why:      It must not be merged into the next snapshot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // updates.delete(victimKey);
            // ```
            updates.remove(&victim_key);
        } else {
            // What:     Mark the evicted original entry for removal from its part.
            // Why:      The merge pass removes it once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removedExisting.add(victimKey);
            // ```
            removed_existing.insert(victim_key);
            // What:     Drop any gain update for the evicted original key.
            // Why:      An evicted key must not survive through an earlier update.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // updates.delete(victimKey);
            // ```
            updates.remove(&victim_key);
        }
        // What:     Subtract the evicted entry from the running count.
        // Why:      The new arrival will add one and restore the count to the bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // currentCount -= 1;
        // ```
        current_count -= 1;
        // What:     Reinsert an original arrival or mark a new arrival as added.
        // Why:      The arrival takes the freed slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isOriginal) removedExisting.delete(key); else addedKeys.add(key);
        // ```
        if is_original {
            // What:     Make the original arrival alive again.
            // Why:      Its original part entry stays in the merged snapshot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removedExisting.delete(key);
            // ```
            removed_existing.remove(&key);
        } else {
            // What:     Mark the new arrival as alive in the batch.
            // Why:      Later evictions and the merge treat it as a table entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // addedKeys.add(key);
            // ```
            added_keys.insert(key);
        }
        // What:     Store the arrival's gain in the updates map.
        // Why:      The merge inserts or replaces the key with this gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // updates.set(key, gain);
        // ```
        updates.insert(key, gain);
        // What:     Add the arrival back to the running count.
        // Why:      The table holds the same bounded number of entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // currentCount += 1;
        // ```
        current_count += 1;
    }
    // What:     Return the unchanged absent result when no key ended updated or removed.
    // Why:      Nothing changed, so the writer should not publish a new snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (updates.size === 0 && removedExisting.size === 0) return undefined;
    // ```
    if updates.is_empty() && removed_existing.is_empty() {
        // What:     Signal that the batch changed nothing.
        // Why:      The current snapshot stays published.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     Build the sorted change list from the final updates and removals.
    // Why:      One sorted change list lets the merge pass visit only affected parts once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes: [Uint8Array, number | undefined][] = [];
    // ```
    let mut changes: Vec<(TrackGainKey, Option<f32>)> =
        Vec::with_capacity(updates.len() + removed_existing.len());
    // What:     Append every alive updated or inserted key with its gain.
    // Why:      These become replacements for existing entries or insertions for new entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, gain] of updates) changes.push([key, gain]);
    // ```
    for (key, gain) in updates {
        // What:     Push one present change carrying its gain.
        // Why:      The merge upserts this key with its final gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // changes.push([key, gain]);
        // ```
        changes.push((key, Some(gain)));
    }
    // What:     Append every evicted original key with the absent change.
    // Why:      The merge removes these keys from their original parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const key of removedExisting) changes.push([key, undefined]);
    // ```
    for key in removed_existing {
        // What:     Push one absent change marking a key for removal.
        // Why:      The merge drops the entry instead of writing a gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // changes.push([key, undefined]);
        // ```
        changes.push((key, None));
    }
    // What:     Sort the change list by key.
    // Why:      The merge pass walks changes and sorted part entries together in key order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // changes.sort((left, right) => compareBytes(left[0], right[0]));
    // ```
    changes.sort_unstable_by(|left, right| return left.0.cmp(&right.0));
    // What:     Merge the sorted changes into the loaded snapshot's parts once.
    // Why:      Unaffected parts are shared and every affected part is rebuilt once for the whole batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = mergeChanges(read.parts, changes);
    // ```
    let next_parts: Vec<Arc<Part>> = merge_changes(&read.parts, &changes);
    // What:     Build the next snapshot from the new parts and the simulated entry count.
    // Why:      The writer publishes it in one atomic swap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { parts: nextParts, entryCount: currentCount };
    // ```
    return Some(TableSnapshot {
        parts: next_parts,
        entry_count: current_count,
    });
}

/// What:
///     `merge_changes` applies sorted `changes` to `parts` in one pass and returns the new part list.
/// Why:
///     Every unaffected part is shared by `Arc` clone and every affected part is rebuilt once,
///     so the whole batch costs one copy of each touched part rather than one per pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeChanges(parts: Part[], changes: [Uint8Array, number | undefined][]): Part[] {
///   // walk old parts and sorted changes together; share untouched parts, rebuild touched ones, rebalance
/// }
/// ```
fn merge_changes(
    parts: &[Arc<Part>],
    changes: &[(TrackGainKey, Option<f32>)],
) -> Vec<Arc<Part>> {
    // What:     Build a fresh part list from the sorted present changes when the table is empty.
    // Why:      There is no old part range to merge into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length === 0) { ... }
    // ```
    if parts.is_empty() {
        // What:     Allocate the entry buffer for the inserted changes.
        // Why:      An empty table only has present insertions in its change list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries: GainEntry[] = [];
        // ```
        let mut entries: Vec<GainEntry> = Vec::new();
        // What:     Walk every sorted change and keep only present gains.
        // Why:      Absent changes cannot exist in an empty table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [key, gain] of changes) if (gain !== undefined) entries.push({ key, gain });
        // ```
        for &(key, change) in changes {
            // What:     Match the optional gain carried by this change.
            // Why:      Only present gains become entries.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (gain !== undefined) entries.push({ key, gain });
            // ```
            match change {
                // What:     Push a present gain as one sorted entry.
                // Why:      Changes are already sorted by key.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // Some(gain) => entries.push({ key, gain })
                // ```
                Some(gain) => {
                    // What:     Add the entry to the new part's sorted buffer.
                    // Why:      The buffer becomes the first part.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // entries.push({ key, gain });
                    // ```
                    entries.push(GainEntry { key, gain });
                }
                // What:     Ignore an absent change in an empty table.
                // Why:      Nothing exists to remove.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // None => {}
                // ```
                None => {}
            }
        }
        // What:     Allocate the new part list for the split entries.
        // Why:      A large batch can create more than one fixed-size part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newParts: Part[] = [];
        // ```
        let mut new_parts: Vec<Arc<Part>> = Vec::new();
        // What:     Append the sorted entries as balanced parts.
        // Why:      The new snapshot keeps the fixed part size invariant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // appendBalancedParts(newParts, entries);
        // ```
        append_balanced_parts(&mut new_parts, entries);
        // What:     Return the built parts.
        // Why:      The caller wraps them in the next snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return newParts;
        // ```
        return new_parts;
    }
    // What:     Allocate the next part list with capacity for one pointer per old part.
    // Why:      Unaffected parts are pushed as `Arc` clones while affected parts are rebuilt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newParts: Part[] = [];
    // ```
    let mut new_parts: Vec<Arc<Part>> = Vec::with_capacity(parts.len());
    // What:     Start the change pointer at the first sorted change.
    // Why:      Each old part consumes the consecutive changes whose keys belong to its range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let changeIndex = 0;
    // ```
    let mut change_index: usize = 0;
    // What:     Walk each old part with its index in sorted order.
    // Why:      Old parts are sorted and non-overlapping, matching the sorted changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [partIndex, part] of parts.entries()) { ... }
    // ```
    for (part_index, part) in parts.iter().enumerate() {
        // What:     Read the next part's first key as this part's upper boundary, if one exists.
        // Why:      A change at or after the next part's first key belongs to that later part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextFirst = parts[partIndex + 1]?.entries[0].key;
        // ```
        let next_first: Option<TrackGainKey> = match parts.get(part_index + 1) {
            // What:     Borrow the next part's first key when another part follows.
            // Why:      It bounds this part's change range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(nextPart) => Some(nextPart.entries[0].key)
            // ```
            Some(next_part) => Some(next_part.entries[0].key),
            // What:     Use no upper boundary for the last part.
            // Why:      The last part receives every remaining larger change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => undefined
            // ```
            None => None,
        };
        // What:     Remember where this part's change slice starts.
        // Why:      The slice is taken after the boundary loop advances the shared pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changeStart = changeIndex;
        // ```
        let change_start: usize = change_index;
        // What:     Advance the change pointer through keys below the next part's first key.
        // Why:      These changes belong to the current part's range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (changeIndex < changes.length && (nextFirst === undefined || changes[changeIndex][0] < nextFirst)) changeIndex++;
        // ```
        while change_index < changes.len() {
            // What:     Read the current change key.
            // Why:      It is compared with the next part boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const key = changes[changeIndex][0];
            // ```
            let key: TrackGainKey = changes[change_index].0;
            // What:     Decide whether the change belongs to this part's range.
            // Why:      Keys at or beyond the next part's first key wait for that part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const belongs = nextFirst === undefined || key < nextFirst;
            // ```
            let belongs: bool = match next_first {
                // What:     Keep the change when its key sorts before the next part's first key.
                // Why:      Non-overlapping parts mean this is the only part that can receive it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // Some(boundary) => key < boundary
                // ```
                Some(boundary) => key < boundary,
                // What:     Keep every remaining change for the last part.
                // Why:      No later part exists to receive it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // None => true
                // ```
                None => true,
            };
            // What:     Stop advancing at the first change belonging to a later part.
            // Why:      The shared pointer stays at the start of the next part's slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!belongs) break;
            // ```
            if !belongs {
                // What:     Leave the change for the loop's next part.
                // Why:      The current part's slice ended.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // break;
                // ```
                break;
            }
            // What:     Consume this change into the current part's slice.
            // Why:      The merge below applies it to this part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // changeIndex += 1;
            // ```
            change_index += 1;
        }
        // What:     Borrow the consecutive changes that fall in this part's range.
        // Why:      The merge walks only this part's changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const partChanges = changes.slice(changeStart, changeIndex);
        // ```
        let part_changes = &changes[change_start..change_index];
        // What:     Share the old part untouched when no change falls in its range.
        // Why:      Unchanged parts cost only one pointer clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (partChanges.length === 0) { newParts.push(part); continue; }
        // ```
        if part_changes.is_empty() {
            // What:     Push a clone of the shared part pointer.
            // Why:      The next snapshot holds the same part allocation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // newParts.push(part);
            // ```
            new_parts.push(Arc::clone(part));
            // What:     Move to the next old part.
            // Why:      This part needed no rebuild.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Allocate the merged entry buffer for this part's old entries plus its changes.
        // Why:      One buffer rebuilds this affected part once for the whole batch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const merged: GainEntry[] = [];
        // ```
        let mut merged: Vec<GainEntry> =
            Vec::with_capacity(part.entries.len() + part_changes.len());
        // What:     Start the old-entry pointer at the part's first entry.
        // Why:      The merge consumes old entries and changes in sorted key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let oldIndex = 0;
        // ```
        let mut old_index: usize = 0;
        // What:     Start the local change pointer at the first change for this part.
        // Why:      Changes are applied as they are reached in key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let localIndex = 0;
        // ```
        let mut local_index: usize = 0;
        // What:     Merge old entries and changes while either list still has items.
        // Why:      The two sorted lists become one sorted buffer in a single pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (oldIndex < part.entries.length || localIndex < partChanges.length) { ... }
        // ```
        while old_index < part.entries.len() || local_index < part_changes.len() {
            // What:     Decide whether the next change key sorts before the next old entry.
            // Why:      Insertions and removals are handled when their key has no matching old entry yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const changeFirst = localIndex < partChanges.length && (oldIndex >= part.entries.length || partChanges[localIndex][0] < part.entries[oldIndex].key);
            // ```
            let change_first: bool = local_index < part_changes.len()
                && (old_index >= part.entries.len()
                    || part_changes[local_index].0 < part.entries[old_index].key);
            // What:     Branch on which sorted list supplies the next key.
            // Why:      Equal keys merge into one replaced or removed entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (changeFirst) { ... } else if (...) { ... } else { ... }
            // ```
            if change_first {
                // What:     Copy the present change's key and gain or skip an absent change.
                // Why:      A new present key enters the part; an absent change for an absent key does nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [key, change] = partChanges[localIndex];
                // ```
                let (key, change) = part_changes[local_index];
                // What:     Match the optional gain carried by this change.
                // Why:      Present changes insert an entry; absent changes insert nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (change !== undefined) merged.push({ key, gain: change });
                // ```
                match change {
                    // What:     Push the newly inserted entry when a gain is present.
                    // Why:      The key did not exist in this part.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // Some(gain) => merged.push({ key, gain })
                    // ```
                    Some(gain) => {
                        // What:     Add the present change to the sorted buffer.
                        // Why:      The next part holds this new entry.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // merged.push({ key, gain });
                        // ```
                        merged.push(GainEntry { key, gain });
                    }
                    // What:     Ignore an absent change when no old entry matched.
                    // Why:      There is no entry to remove.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // None => {}
                    // ```
                    None => {}
                }
                // What:     Advance the local change pointer.
                // Why:      This change has been consumed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // localIndex += 1;
                // ```
                local_index += 1;
            } else {
                // What:     Decide whether the next old entry key sorts before the next change key.
                // Why:      Unchanged old entries are copied without a change match.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const oldFirst = oldIndex < part.entries.length && (localIndex >= partChanges.length || part.entries[oldIndex].key < partChanges[localIndex][0]);
                // ```
                let old_first: bool = old_index < part.entries.len()
                    && (local_index >= part_changes.len()
                        || part.entries[old_index].key < part_changes[local_index].0);
                // What:     Branch on an unchanged old entry versus an equal-key change.
                // Why:      Equal keys replace the gain or remove the entry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (oldFirst) { ... } else { ... }
                // ```
                if old_first {
                    // What:     Copy the unchanged old entry into the merged buffer.
                    // Why:      It keeps its exact key and gain.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // merged.push(part.entries[oldIndex]);
                    // ```
                    merged.push(part.entries[old_index]);
                    // What:     Advance the old-entry pointer.
                    // Why:      This old entry has been copied.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // oldIndex += 1;
                    // ```
                    old_index += 1;
                } else {
                    // What:     Read the old entry whose key equals the current change key.
                    // Why:      Its key survives when the change replaces gain or is dropped when removed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const oldEntry = part.entries[oldIndex];
                    // ```
                    let old_entry: GainEntry = part.entries[old_index];
                    // What:     Read the change matched to this old entry.
                    // Why:      Present writes a new gain; absent drops the entry.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [, change] = partChanges[localIndex];
                    // ```
                    let (_, change) = part_changes[local_index];
                    // What:     Match the optional gain of the equal-key change.
                    // Why:      A present change replaces the old gain; an absent change removes the entry.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (change !== undefined) merged.push({ key: oldEntry.key, gain: change });
                    // ```
                    match change {
                        // What:     Push the old key with the replacement gain.
                        // Why:      One key has one entry with its latest measured gain.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // Some(gain) => merged.push({ key: oldEntry.key, gain })
                        // ```
                        Some(gain) => {
                            // What:     Add the updated entry to the merged buffer.
                            // Why:      The part now holds the new measurement.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // merged.push({ key: oldEntry.key, gain });
                            // ```
                            merged.push(GainEntry {
                                key: old_entry.key,
                                gain,
                            });
                        }
                        // What:     Drop the old entry when the change is a removal.
                        // Why:      Removed tracks must not survive in the next snapshot.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // None => {}
                        // ```
                        None => {}
                    }
                    // What:     Advance both pointers past the matched old entry and change.
                    // Why:      The equal key was consumed once.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // oldIndex += 1; localIndex += 1;
                    // ```
                    old_index += 1;
                    local_index += 1;
                }
            }
        }
        // What:     Skip a part whose every entry was removed.
        // Why:      An empty part has no key range and must not enter the new snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (merged.length === 0) continue;
        // ```
        if merged.is_empty() {
            // What:     Leave the emptied part out of the new part list.
            // Why:      The part list keeps only non-empty sorted ranges.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     Append the merged buffer as one or more balanced fixed-size parts.
        // Why:      A batch can push the merged part past `PART_ENTRIES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // appendBalancedParts(newParts, merged);
        // ```
        append_balanced_parts(&mut new_parts, merged);
    }
    // What:     Start a cleanup index at the first new part.
    // Why:      Removals can leave a part under the occupancy floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What:     Walk the new part list until every part meets the occupancy floor.
    // Why:      Compact parts bound the pointer list copied by future writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < newParts.length) { ... }
    // ```
    while index < new_parts.len() {
        // What:     Test whether this part is underfilled beside another part.
        // Why:      Only an underfilled part with a neighbour needs rebalancing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (newParts.length > 1 && newParts[index].entries.length < MIN_PART_ENTRIES) { ... }
        // ```
        if new_parts.len() > 1 && new_parts[index].entries.len() < MIN_PART_ENTRIES {
            // What:     Merge or balance the underfilled part with its neighbour.
            // Why:      The combined entries either fit one part or split into two healthy parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rebalanceUnderfilledPart(newParts, index);
            // ```
            rebalance_underfilled_part(&mut new_parts, index);
            // What:     Step back one part when possible to recheck a merged neighbour.
            // Why:      A previous part could be the next underfilled one after the list shifted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (index > 0) index -= 1;
            // ```
            if index > 0 {
                // What:     Recheck the previous index on the next iteration.
                // Why:      A merge may have changed its part.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // index -= 1;
                // ```
                index -= 1;
            }
        } else {
            // What:     Advance to the next part.
            // Why:      This part is healthy or is the only part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // index += 1;
            // ```
            index += 1;
        }
    }
    // What:     Return the rebuilt, compacted part list.
    // Why:      The caller publishes it as the batch's single next snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return newParts;
    // ```
    return new_parts;
}

/// What:
///     `find_first_non_startable_alive` returns the first sorted original key not in `startable_keys`
///     and not marked removed.
/// Why:
///     It supplies the original-table half of the batch's first-startable-eviction victim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstNonStartableAlive(parts: Part[], startableKeys: Uint8Array[], removed: Set<Uint8Array>): Uint8Array | undefined {
///   for (const part of parts) for (const entry of part.entries)
///     if (!removed.has(entry.key) && !keyIsStartable(startableKeys, entry.key)) return entry.key;
///   return undefined;
/// }
/// ```
fn find_first_non_startable_alive(
    parts: &[Arc<Part>],
    startable_keys: &[TrackGainKey],
    removed_existing: &BTreeSet<TrackGainKey>,
) -> Option<TrackGainKey> {
    // What:     Walk the old parts in sorted order.
    // Why:      The first matching key in sorted order is the victim single recording chooses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) { ... }
    // ```
    for part in parts {
        // What:     Walk this part's sorted entries.
        // Why:      An entry may be alive or already marked removed earlier in this batch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of part.entries) { ... }
        // ```
        for entry in part.entries.iter() {
            // What:     Skip an entry already evicted earlier in this batch.
            // Why:      An evicted key is no longer an alive victim.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (removedExisting.has(entry.key)) continue;
            // ```
            if removed_existing.contains(&entry.key) {
                // What:     Move to the next entry.
                // Why:      This key no longer exists in the simulation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                continue;
            }
            // What:     Test whether this alive entry cannot start next.
            // Why:      Non-startable entries leave first at the bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!keyIsStartable(startableKeys, entry.key)) return entry.key;
            // ```
            if !key_is_startable(startable_keys, &entry.key) {
                // What:     Return this non-startable key as the victim.
                // Why:      The batch evicts it before any startable entry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return entry.key;
                // ```
                return Some(entry.key);
            }
        }
    }
    // What:     Return the absent option when no alive original key is non-startable.
    // Why:      The caller then falls back to the first alive startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `find_first_alive` returns the first sorted original key not marked removed.
/// Why:
///     When every alive entry is startable,
///     the batch evicts the first entry in sorted key order like single recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstAlive(parts: Part[], removed: Set<Uint8Array>): Uint8Array | undefined {
///   for (const part of parts) for (const entry of part.entries)
///     if (!removed.has(entry.key)) return entry.key;
///   return undefined;
/// }
/// ```
fn find_first_alive(
    parts: &[Arc<Part>],
    removed_existing: &BTreeSet<TrackGainKey>,
) -> Option<TrackGainKey> {
    // What:     Walk the old parts in sorted order.
    // Why:      The first alive key is the sorted victim when all entries are startable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) { ... }
    // ```
    for part in parts {
        // What:     Walk this part's sorted entries.
        // Why:      The first entry not removed is the earliest alive key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of part.entries) { ... }
        // ```
        for entry in part.entries.iter() {
            // What:     Test whether this entry is still alive in the simulation.
            // Why:      Removed original entries cannot be chosen as victims.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!removedExisting.has(entry.key)) return entry.key;
            // ```
            if !removed_existing.contains(&entry.key) {
                // What:     Return this earliest alive key.
                // Why:      It matches the first entry single recording would evict.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return entry.key;
                // ```
                return Some(entry.key);
            }
        }
    }
    // What:     Return the absent option when no alive original entry exists.
    // Why:      Added batch keys may still supply a victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `smaller_key` chooses the smaller of two optional keys,
///     preferring the present one.
/// Why:
///     The batch combines original-part and batch-added victims in sorted key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smallerKey(left: Uint8Array | undefined, right: Uint8Array | undefined): Uint8Array | undefined {
///   if (left === undefined) return right;
///   if (right === undefined) return left;
///   return compareBytes(left, right) <= 0 ? left : right;
/// }
/// ```
fn smaller_key(
    left: Option<TrackGainKey>,
    right: Option<TrackGainKey>,
) -> Option<TrackGainKey> {
    // What:     Match the two optional keys to pick the earlier one.
    //           `match (left, right)` extracts the present or absent variants from both options together.
    // Why:      The victim must be the smallest live key in sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left === undefined) return right;
    // if (right === undefined) return left;
    // return left <= right ? left : right;
    // ```
    return match (left, right) {
        // What:     Return the left key when it exists and is at or before the right key.
        // Why:      The left key is the earlier victim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(leftKey), Some(rightKey) if leftKey <= rightKey => Some(leftKey)
        // ```
        (Some(left_key), Some(right_key)) if left_key <= right_key => Some(left_key),
        // What:     Return the right key when both exist and the left is later.
        // Why:      The right key is the earlier victim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(_), Some(rightKey) => Some(rightKey)
        // ```
        (Some(_), Some(right_key)) => Some(right_key),
        // What:     Return the left key when only it exists.
        // Why:      A present key beats an absent one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(leftKey), None => Some(leftKey)
        // ```
        (Some(left_key), None) => Some(left_key),
        // What:     Return the right key when only it exists.
        // Why:      A present key beats an absent one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None, Some(rightKey) => Some(rightKey)
        // ```
        (None, Some(right_key)) => Some(right_key),
        // What:     Return absent when neither side has a key.
        // Why:      There is no victim in either source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None, None => undefined
        // ```
        (None, None) => None,
    };
}

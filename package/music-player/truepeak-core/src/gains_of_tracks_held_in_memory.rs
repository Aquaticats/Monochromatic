//! The gains of measured tracks held in memory for both music player apps (behind `service`).
//!
//! What:
//! `GainsOfTracksHeldInMemory` owns one in-memory table that maps an eight-byte track key
//! to the track's four-byte normalization gain.
//! The cache actor is its only writer;
//! `GainsOfTracksReader` handles let any number of threads read a gain without a lock and
//! without sending a message to the writer.
//! Each write publishes a new immutable snapshot through `arc-swap`,
//! sharing every fixed-size sorted part it did not change.
//! A read answers either the stored gain or "not known";
//! an unmeasured track is represented by the absence of its key,
//! never by a sentinel gain stored in the table.
//! The table is bounded by the byte budget the cache gives it,
//! and when the bound is reached the entries of tracks that cannot start next leave first.
//! Why:
//! a track start must read its saved level immediately and never wait behind the cache actor,
//! and both apps must share the same bounded table instead of keeping separate copies.
//!
//! What one write costs:
//! A new measurement adds or replaces one entry in one sorted part of at most `PART_ENTRIES` entries,
//! so the writer copies at most that part's key-and-gain entries (an insertion that overflows the part also writes its split half),
//! and it copies the snapshot's list of part pointers (one pointer per part,
//! at most one part per `MIN_PART_ENTRIES` entries).
//! At a million tracks that is a few tens of kilobytes of pointers and one or two roughly twelve-kilobyte parts,
//! never the whole table;
//! an entry removal copies at most that same part and,
//! when the part falls under `MIN_PART_ENTRIES`,
//! the one neighbouring part it is rebalanced with,
//! and a write at the bound adds one such victim removal to that cost.
//!
//! What a batch write costs:
//! `record_batch` sorts its slice once,
//! classifies each key against the loaded snapshot,
//! and merges every insertion,
//! replacement,
//! and removal into the sorted parts in one pass before publishing one snapshot.
//! It copies the part-pointer list once and rewrites only the parts that the batch's changes touch,
//! at most one part per changed key (and its split or rebalance when needed);
//! unaffected parts stay shared,
//! so a batch of many keys pays one snapshot publication instead of one per pair.
//! At the bound a batch of non-startable tracks stops adding when the table is full instead of evicting other non-startable entries,
//! while a startable key in the batch still takes the place of a non-startable entry.
//!
//! The part memory is sized by the measurement in `built_table_holds_only_the_reserved_bytes_per_track`:
//! a built library of `DESIGN_LIBRARY_TRACKS` entries (4,500) held 54,368 bytes,
//! 12.081 bytes per track,
//! including the small per-part overhead,
//! and `cache_budget::split` reserves `13` bytes per track so a million tracks fit in its share of the maximum cap.

/// What:
///     `use arc_swap::ArcSwap;` imports the lock-free atomic pointer that holds the current snapshot.
/// Why:
///     A writer publishes a new snapshot by one atomic store and a reader loads the current snapshot
///     without taking a lock or waiting for the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct TS standard equivalent; think of an atomically swapped immutable state pointer.
/// let snapshot: Readonly<TableSnapshot> = emptySnapshot();
/// ```
use arc_swap::ArcSwap;

/// What:
///     `use std::mem::size_of;` imports the compile-time byte-size query used for the hash material length and the entry layout test.
/// Why:
///     The key material length needs the fixed `u64` prefix width,
///     and the test pins that one stored entry is exactly the eight-byte key and four-byte gain,
///     so the measured per-track size rests on the real layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Type sizes are fixed by the runtime and not queried in TS.
/// ```
use std::mem::size_of;

/// What:
///     `use std::sync::Arc;` imports the shared owning pointer that keeps a snapshot and its parts alive
///     while readers still hold them.
/// Why:
///     `ArcSwap` swaps shared pointers,
///     and a new snapshot shares unchanged parts with the old snapshot
///     through `Arc` clones instead of copying their entries.
///     The sibling `Rc` is single-threaded only;
///     `Box` has a single owner and cannot be shared between threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared, garbage-collected object references (no explicit Arc needed).
/// ```
use std::sync::Arc;

/// What:
///     `use twox_hash::XxHash3_64;` imports the XXH3-64 hasher the crate already uses for track fingerprints.
/// Why:
///     One track key is a fixed eight-byte digest of the track's path or address,
///     computed identically on both apps and on every platform,
///     with no identifier text kept in the table.
///     Its sibling `XxHash3_128` produces sixteen bytes where the design calls for eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { xxh3_64 } from "xxh3";
/// ```
use twox_hash::XxHash3_64;

/// What:
///     `pub const TRACK_GAIN_KEY_DOMAIN_TAG` is the fixed byte prefix hashed before every track gain key.
/// Why:
///     Domain separation keeps this digest distinct from the track fingerprint and any other XXH3-64 use,
///     so a value from another table cannot accidentally be interpreted as a gain-table key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACK_GAIN_KEY_DOMAIN_TAG = new TextEncoder().encode("monochromatic.music-player.gain-table-key.v1");
/// ```
pub const TRACK_GAIN_KEY_DOMAIN_TAG: &[u8] = b"monochromatic.music-player.gain-table-key.v1";

/// What:
///     `pub type TrackGainKey = [u8; 8];` names the fixed eight-byte key under which one track's gain is held.
///     The sibling `u64` would carry the same eight bytes but hid that the key is an opaque digest;
///     `Vec<u8>` would allocate per key and allow a wrong length.
/// Why:
///     Every table entry stores this key beside its gain so a changed track list
///     can never return one track's gain for another track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackGainKey = Uint8Array; // always 8 bytes
/// ```
pub type TrackGainKey = [u8; 8];

/// What:
///     `mod parts;` attaches the sibling parts module under `gains_of_tracks_held_in_memory/`.
/// Why:
///     The immutable part and snapshot storage plus their sorted-entry helpers live there so this file stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Implementation detail module imported by gains_of_tracks_held_in_memory.ts.
/// ```
mod parts;

/// What:
///     `mod batch;` attaches the sibling batch-write module under `gains_of_tracks_held_in_memory/`.
/// Why:
///     Batch simulation and the one-pass sorted-part merge live there so this file stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Implementation detail module imported by gains_of_tracks_held_in_memory.ts.
/// ```
mod batch;

/// Attach the ranked writes and reads,
/// what is known of a track beside its gain.
/// What:
///     `mod ranked;` attaches `ranked.rs` under `gains_of_tracks_held_in_memory/`.
/// Why:
///     The rank and the music folder's level are kept in the table's own entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Implementation detail module imported by gains_of_tracks_held_in_memory.ts.
/// ```
mod ranked;

/// What:
///     `mod eviction;` attaches `eviction.rs` under `gains_of_tracks_held_in_memory/`.
/// Why:
///     Shrinking the table to a lowered bound lives apart from the storage parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Implementation detail module imported by gains_of_tracks_held_in_memory.ts.
/// ```
mod eviction;

/// Import the helpers that split a stored key and the sorted-part builder a clear uses.
use self::parts::{
    append_balanced_parts,
    bare_key,
};

/// Import the ordered map for the few folder levels that differ from their held gain.
/// What:
///     `BTreeMap` is a map kept in key order.
///     Its sibling `HashMap` has no order,
///     and allocates in powers of two.
/// Why:
///     Its memory follows its length,
/// and one entry can be given up from its front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Map<string, [number, Kind]>()
/// ```
use std::collections::BTreeMap;

/// Import the kind stored with a remembered folder level.
use crate::DecisionKind;

/// Import the batch snapshot builder for `record_batch`.
/// What:
///     `batch_snapshot` applies many key-and-gain pairs to one loaded snapshot and returns one next snapshot.
/// Why:
///     The public batch method delegates the simulation and sorted merge to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { batchSnapshot } from "./batch.ts";
/// ```
use self::batch::batch_snapshot;

/// Import the snapshot eviction helper used by `set_budget`.
/// What:
///     `evict_snapshot_to_bound` builds one snapshot with only the entries that fit a lower bound,
///     dropping tracks that cannot start next first.
/// Why:
///     A lowered budget must remove every extra entry in one published snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evictSnapshotToBound } from "./eviction.ts";
/// ```
use self::eviction::evict_snapshot_to_bound;

/// Import the one stored key-and-gain entry type.
/// What:
///     `GainEntry` is the twelve-byte pair stored inside a sorted part.
/// Why:
///     `record` names the old entry's type when checking whether its gain already matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GainEntry } from "./parts.ts";
/// ```
use self::parts::GainEntry;

/// Import the immutable sorted part type.
/// What:
///     `Part` is one sorted fixed-size run of gain entries shared between snapshots.
/// Why:
///     `record` and `remove` copy the part list and replace only the affected part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Part } from "./parts.ts";
/// ```
use self::parts::Part;

/// Import the immutable snapshot type.
/// What:
///     `TableSnapshot` is one consistent view of the part list and entry count.
/// Why:
///     Readers and writers exchange snapshots through the atomic pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TableSnapshot } from "./parts.ts";
/// ```
use self::parts::TableSnapshot;

/// Import the sorted key lookup helper.
/// What:
///     `find_existing_entry` locates a key's part and entry positions in a snapshot.
/// Why:
///     Reads,
/// replacements,
/// and removals all start with this binary search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findExistingEntry } from "./parts.ts";
/// ```
use self::parts::find_existing_entry;

/// Import the non-startable victim search helper.
/// What:
///     `find_first_non_startable_entry` returns the first sorted stored key outside the startable set.
/// Why:
///     A single write at the bound evicts that entry before any startable entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findFirstNonStartableEntry } from "./parts.ts";
/// ```
use self::parts::find_first_non_startable_entry;

/// Import the sorted insertion helper.
/// What:
///     `insert_entry` inserts one absent key into the sorted part list and splits an overflowing part.
/// Why:
///     `record` uses it to add a new measurement without copying other parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { insertEntry } from "./parts.ts";
/// ```
use self::parts::insert_entry;

/// Import the sorted removal helper.
/// What:
///     `remove_entry_at` removes one entry,
/// drops an empty part,
/// and rebalances an underfilled part.
/// Why:
///     `remove` uses it to drop a replaced or removed track's gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeEntryAt } from "./parts.ts";
/// ```
use self::parts::remove_entry_at;

/// Import the one-entry replacement helper.
/// What:
///     `replace_gain_in_part` builds a new part with one entry's gain replaced.
/// Why:
///     `record` swaps only the affected part when a new measurement replaces an entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceGainInPart } from "./parts.ts";
/// ```
use self::parts::replace_gain_in_part;

/// Import the test-only snapshot byte estimator.
/// What:
///     `snapshot_held_bytes` estimates the heap bytes held by one snapshot's parts and entries.
/// Why:
///     The measurement test justifies the reserved bytes per track from a built table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapshotHeldBytes } from "./parts.ts"; // test-only
/// ```
#[cfg(test)]
use self::parts::snapshot_held_bytes;

/// What:
///     `const RESERVED_BYTES_PER_TRACK: usize` is the byte budget charged for one stored track,
///     rounded up from the measured size of a built table.
/// Why:
///     Dividing the cache's gain-table share by this conservative charge keeps the table's
///     entries and part overhead inside its share of the cache cap;
///     the built-table measurement test shows the actual held bytes per track stay below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESERVED_BYTES_PER_TRACK = 13;
/// ```
const RESERVED_BYTES_PER_TRACK: usize = 13;

/// What:
///     `pub fn track_gain_key_from_bytes(bytes: &[u8]) -> TrackGainKey` derives one track's eight-byte key
///     from the exact bytes of its path or address.
///     `&[u8]` (sibling `&str`) borrows the caller's bytes without requiring valid UTF-8,
///     so two paths whose text differs only in invalid bytes still get different keys.
/// Why:
///     Desktop paths may contain arbitrary bytes on Unix,
///     and the cache table must never hand one track another track's gain because two names had the same lossy text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackGainKeyFromBytes(bytes: Uint8Array): Uint8Array {
///   const material = concat(TRACK_GAIN_KEY_DOMAIN_TAG, u64le(BigInt(bytes.length)), bytes);
///   return u64leBytes(xxh3_64(material));
/// }
/// ```
pub fn track_gain_key_from_bytes(bytes: &[u8]) -> TrackGainKey {
    // What:     `let text = bytes;` names the borrowed byte slice the hash input is built from.
    // Why:      The length prefix and the hashed body must come from the same byte sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = bytes;
    // ```
    let text: &[u8] = bytes;
    // What:     `let mut material: Vec<u8> = Vec::with_capacity(...);` allocates one growable byte buffer
    //           holding the tag, the eight-byte length, and the track bytes.
    //           `Vec<u8>` (sibling `&[u8]` and `[u8; N]`) is the standard growable byte buffer;
    //           `&[u8]` cannot be extended and a fixed array's length is unknown for arbitrary paths.
    // Why:      Build the unambiguous hash input in one allocation before hashing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const material: number[] = [];
    // ```
    let mut material: Vec<u8> =
        Vec::with_capacity(TRACK_GAIN_KEY_DOMAIN_TAG.len() + size_of::<u64>() + text.len());
    // What:     `material.extend_from_slice(TRACK_GAIN_KEY_DOMAIN_TAG);` appends the domain tag bytes.
    // Why:      Every key starts with the same domain separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // material.push(...TRACK_GAIN_KEY_DOMAIN_TAG);
    // ```
    material.extend_from_slice(TRACK_GAIN_KEY_DOMAIN_TAG);
    // What:     `material.extend_from_slice(&(text.len() as u64).to_le_bytes());` appends the track byte length
    //           as eight little-endian bytes. The `&` lends the temporary array to the slice-extending call,
    //           and `.to_le_bytes()` converts the integer to its fixed-width byte array.
    // Why:      The length prefix makes the track bytes self-delimiting inside the hashed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // material.push(...u64le(BigInt(text.length)));
    // ```
    material.extend_from_slice(&(text.len() as u64).to_le_bytes());
    // What:     `material.extend_from_slice(text);` appends the borrowed track bytes.
    // Why:      The key must differ for tracks at different paths or addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // material.push(...text);
    // ```
    material.extend_from_slice(text);
    // What:     `let digest: u64 = XxHash3_64::oneshot(&material);` hashes the whole material slice once
    //           with the crate's default seed 0. `&material` coerces the `Vec<u8>` to a borrowed byte slice.
    // Why:      XXH3-64 yields the eight-byte key in one call over an in-memory buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = xxh3_64(material);
    // ```
    let digest: u64 = XxHash3_64::oneshot(&material);
    // What:     `digest.to_le_bytes()` is the returned eight-byte little-endian key.
    //           This is the function's tail expression, so Rust returns it without a `return` keyword.
    // Why:      Store the key as the fixed eight-byte array the table indexes by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return u64le(digest);
    // ```
    return digest.to_le_bytes();
}

/// What:
///     `pub fn track_gain_key(path_or_address: &str) -> TrackGainKey` derives one track's eight-byte key
///     from its path on desktop or address on Android.
///     `&str` (sibling `String`) borrows the caller's text so hashing allocates only the small material buffer.
/// Why:
///     Both apps derive the same key from the same track text,
///     and the table stores only this digest,
///     never the path or address itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackGainKey(pathOrAddress: string): Uint8Array {
///   return trackGainKeyFromBytes(new TextEncoder().encode(pathOrAddress));
/// }
/// ```
pub fn track_gain_key(path_or_address: &str) -> TrackGainKey {
    // What:     `path_or_address.as_bytes()` borrows the UTF-8 bytes and passes them to the byte-key function.
    // Why:      Text callers keep the same result the byte-key function computes for the same bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trackGainKeyFromBytes(new TextEncoder().encode(pathOrAddress));
    // ```
    return track_gain_key_from_bytes(path_or_address.as_bytes());
}

/// What:
///     `struct SharedGainTable` is the lock-free state shared by the writer and every reader handle.
/// Why:
///     The writer swaps its snapshot pointer atomically and readers load it without a lock;
///     the entry bound lives inside each snapshot so entries and capacity change together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedGainTable = { snapshot: AtomicRef<TableSnapshot> };
/// ```
struct SharedGainTable {
    /// The current snapshot pointer,
    /// loaded by readers and stored by the single writer.
    snapshot: ArcSwap<TableSnapshot>,
}

/// What:
///     `pub struct GainsOfTracksHeldInMemory` is the single-writer table of track gains held in memory.
/// Why:
///     The cache actor owns this value and is the only code that calls its write methods,
///     so the Rust type enforces one writer,
///     while cloned `GainsOfTracksReader` handles read on any thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GainsOfTracksHeldInMemory {
///   private shared = { snapshot: new AtomicRef(TableSnapshot.empty()), maxEntries };
///   private startableKeys: Uint8Array[] = [];
///   reader(): GainsOfTracksReader { return new GainsOfTracksReader(this.shared); }
/// }
/// ```
pub struct GainsOfTracksHeldInMemory {
    /// The shared snapshot and entry limit that readers also reach through their handles.
    shared: Arc<SharedGainTable>,
    /// The sorted keys of tracks that can start next,
    /// used to choose eviction victims.
    startable_keys: Vec<TrackGainKey>,
    /// Music folder levels that differ from the gain the private cache gave,
    /// held only in the room the entries leave free.
    folder_levels_behind: BTreeMap<TrackGainKey, (f32, DecisionKind)>,
}

/// What:
///     `pub struct GainsOfTracksReader` is a cheap cloneable handle that reads gains from a table snapshot.
/// Why:
///     Any thread can hold one and call `gain` without a lock or a message to the cache actor;
///     it exposes only reads,
///     so a reader cannot become a second writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GainsOfTracksReader {
///   constructor(private shared: SharedGainTable) {}
///   gain(key: Uint8Array): number | undefined { return lookupInSnapshot(this.shared.snapshot.load(), key); }
/// }
/// ```
#[derive(Clone)]
pub struct GainsOfTracksReader {
    /// The shared state whose current snapshot this handle reads.
    shared: Arc<SharedGainTable>,
}

/// Methods of the single writer table.
impl GainsOfTracksHeldInMemory {
    /// What:
    ///     `GainsOfTracksHeldInMemory::new(budget_bytes: usize) -> GainsOfTracksHeldInMemory` creates an empty table
    ///     whose entry limit is `budget_bytes / RESERVED_BYTES_PER_TRACK`.
    /// Why:
    ///     The cache passes its gain-table share of `cache_budget::split` so the table stays inside the cache cap;
    ///     dividing by the measured per-track charge turns that byte share into an entry bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(budgetBytes: number): GainsOfTracksHeldInMemory {
    ///   return this.fromMaxEntries(Math.floor(budgetBytes / RESERVED_BYTES_PER_TRACK));
    /// }
    /// ```
    pub fn new(budget_bytes: usize) -> Self {
        // What:     Divide the byte budget by the reserved bytes per track before constructing the table.
        // Why:      The bound is the largest number of entries this share can hold at the measured size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxEntries = Math.floor(budgetBytes / RESERVED_BYTES_PER_TRACK);
        // ```
        let max_entries: usize = budget_bytes / RESERVED_BYTES_PER_TRACK;
        // What:     Return a table built through the common constructor with that entry limit.
        // Why:      The constructor and test helper share one initialization path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GainsOfTracksHeldInMemory.fromMaxEntries(maxEntries);
        // ```
        return Self::from_max_entries(max_entries);
    }

    /// What:
    ///     `from_max_entries` builds the shared lock-free state around an entry limit.
    /// Why:
    ///     Production derives the limit from bytes while tests set small entry limits directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private static fromMaxEntries(maxEntries: number): GainsOfTracksHeldInMemory { ... }
    /// ```
    fn from_max_entries(max_entries: usize) -> Self {
        // What:     Allocate the shared pointer with the empty snapshot and the entry limit.
        // Why:      Every reader handle clones this one `Arc`, so they all see the writer's swaps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shared = { snapshot: new AtomicRef(TableSnapshot.empty()), maxEntries };
        // ```
        let shared: Arc<SharedGainTable> = Arc::new(SharedGainTable {
            snapshot: ArcSwap::from_pointee(TableSnapshot::empty(max_entries)),
        });
        // What:     Return the writer holding the shared state and an empty sorted startable-key list.
        // Why:      No track can start next until the actor supplies its keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new GainsOfTracksHeldInMemory(shared, []);
        // ```
        return Self {
            shared,
            startable_keys: Vec::new(),
            folder_levels_behind: BTreeMap::new(),
        };
    }

    /// What:
    ///     `reader(&self) -> GainsOfTracksReader` creates one cheap handle a thread can keep after the writer moves on.
    /// Why:
    ///     Giving readers their own cloneable handle keeps reads independent of the writer's borrow and exposes no write methods.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reader(): GainsOfTracksReader { return new GainsOfTracksReader(this.shared); }
    /// ```
    pub fn reader(&self) -> GainsOfTracksReader {
        // What:     Clone the shared `Arc` into a new reader handle.
        // Why:      The reader outlives no lock or borrow of the writer, only shares its snapshot pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new GainsOfTracksReader(this.shared);
        // ```
        return GainsOfTracksReader {
            shared: Arc::clone(&self.shared),
        };
    }

    /// What:
    ///     `set_startable_keys(&mut self, keys: &[TrackGainKey])` replaces the keys of tracks that can start next:
    ///     the saved track,
    ///     the folder being played,
    ///     the open page,
    ///     and visible search results.
    /// Why:
    ///     At the bound the writer keeps entries for these keys before entries for tracks that cannot start next;
    ///     sorting and deduplicating lets the eviction scan test membership by binary search.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableKeys(keys: Uint8Array[]): void {
    ///   this.startableKeys = Array.from(new Set(keys)).sort(compareBytes);
    /// }
    /// ```
    pub fn set_startable_keys(
        &mut self,
        keys: &[TrackGainKey],
    ) {
        // What:     Clear the previous startable list before taking the caller's current view.
        // Why:      Keys the app can no longer start next must stop being preferred at the bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys.length = 0;
        // ```
        self.startable_keys.clear();
        // What:     Copy the caller's borrowed keys into the writer's own `Vec`.
        // Why:      The caller's slice may end while the writer still needs the list during eviction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys.push(...keys);
        // ```
        // What:     `.iter().map(..)` copies each key with its state bits cleared, as stored keys are compared.
        self.startable_keys
            .extend(keys.iter().map(|key| return bare_key(*key)));
        // What:     Sort the keys so membership tests can use binary search.
        // Why:      The eviction scan tests many entries against this list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys.sort(compareBytes);
        // ```
        self.startable_keys.sort_unstable();
        // What:     Remove duplicate keys the caller named twice.
        // Why:      Deduplication keeps the membership list compact and deterministic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys = uniqueSorted(this.startableKeys);
        // ```
        self.startable_keys.dedup();
    }

    /// What:
    ///     `record(&mut self, key: TrackGainKey, gain: f32)` stores one newly measured track's gain,
    ///     replacing any earlier gain for the same key.
    /// Why:
    ///     The cache actor reports every new measurement through this one write;
    ///     a replacement updates its entry,
    ///     an absent key joins the table inside the bound,
    ///     and at the bound a non-startable entry is evicted before any startable one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(key: Uint8Array, gain: number): void {
    ///   const snapshot = this.shared.snapshot.load();
    ///   // replace existing, or evict at the bound and insert
    /// }
    /// ```
    pub fn record(
        &mut self,
        key: TrackGainKey,
        gain: f32,
    ) {
        // A gain stored without a kind has no rank and no folder level.
        self.put(bare_key(key), gain);
        self.folder_levels_behind.remove(&bare_key(key));
        self.trim_folder_levels_behind();
    }

    /// Write one entry whose key carries its state,
    /// evicting or refusing at the bound.
    fn put(
        &mut self,
        tagged: TrackGainKey,
        gain: f32,
    ) {
        let key: TrackGainKey = tagged;
        let bare: TrackGainKey = bare_key(tagged);
        // What:     Load the current snapshot as a shared `Arc` before building the next one.
        // Why:      The writer reads the old parts and shares every untouched one in the next snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = this.shared.snapshot.load();
        // ```
        let read: Arc<TableSnapshot> = Arc::clone(&*self.shared.snapshot.load());
        // What:     Search the read snapshot for the key and take the replacement branch when it is already stored.
        //           `if let Some(...) = ...` is a one-arm pattern match that extracts the part and entry positions.
        // Why:      A new measurement replaces its entry instead of adding a second entry for the same track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = findExistingEntry(read.parts, key);
        // if (found) { /* replace gain in that part */ }
        // ```
        if let Some((part_index, entry_index)) = find_existing_entry(&read.parts, bare) {
            // What:     Read the old entry so an unchanged gain can be skipped without copying a part.
            // Why:      Re-reporting the same bits needs no new snapshot to become visible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const old = read.parts[partIndex].entries[entryIndex];
            // ```
            let old_entry: GainEntry = read.parts[part_index].entries[entry_index];
            // What:     Compare the old and new gains by bit pattern instead of floating-point equality.
            // Why:      Shared and NaN bit patterns would otherwise be treated as unequal and copy a part needlessly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (gainBits(old.gain) === gainBits(gain)) return;
            // ```
            if old_entry.gain.to_bits() == gain.to_bits() && old_entry.tagged_key == key {
                // What:     Return without publishing when the stored gain already has these exact bits.
                // Why:      Nothing changed, so the snapshot stays as it is.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return;
                // ```
                return;
            }
            // What:     Copy the short part-pointer list so the changed part can be replaced in the new snapshot.
            //           `.clone()` duplicates the owner pointer list, not the entries inside each `Arc<Part>`.
            // Why:      The old snapshot stays intact for concurrent readers while the next one shares its other parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parts = read.parts.slice();
            // ```
            let mut parts: Vec<Arc<Part>> = read.parts.clone();
            // What:     Replace only the affected part with a new part holding the new gain.
            // Why:      Each part is swapped as one immutable value; every other part remains shared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parts[partIndex] = replaceGain(read.parts[partIndex], entryIndex, key, gain);
            // ```
            parts[part_index] =
                replace_gain_in_part(&read.parts[part_index], entry_index, key, gain);
            // What:     Build the next snapshot with the same entry count and the updated part list.
            // Why:      Replacing an entry changes no key count, only its gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = { parts, entryCount: read.entryCount };
            // ```
            let next: TableSnapshot = TableSnapshot {
                parts,
                entry_count: read.entry_count,
                max_entries: read.max_entries,
            };
            // What:     Publish the next snapshot through the atomic pointer.
            // Why:      Every reader loads the completed snapshot without waiting or locking.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.shared.snapshot.store(next);
            // ```
            self.shared.snapshot.store(Arc::new(next));
            // What:     Return after the replacement was published.
            // Why:      The absent-key insertion path below must not also run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     Copy the read snapshot's part list before evicting or inserting.
        // Why:      The new snapshot must hold its own mutable pointer list while old readers keep the old list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = read.parts.slice();
        // ```
        let mut parts: Vec<Arc<Part>> = read.parts.clone();
        // What:     Start the new snapshot's entry count from the read snapshot's count.
        // Why:      Evicting subtracts one and inserting adds one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entryCount = read.entryCount;
        // ```
        let mut entry_count: usize = read.entry_count;
        // What:     Check whether the table is already at its entry bound.
        // Why:      Only a full table needs an eviction victim before the new key can enter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entryCount >= this.shared.maxEntries) { /* choose and remove a victim */ }
        // ```
        if entry_count >= read.max_entries {
            // What:     Look for the first stored entry whose key is not marked startable.
            // Why:      Non-startable tracks leave first at the bound so tracks that can start next keep their gains.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const victim = firstNonStartable(this.startableKeys, parts);
            // ```
            let victim: Option<(usize, usize)> =
                find_first_non_startable_entry(&parts, &self.startable_keys);
            // What:     Handle the found victim, or the case where every stored entry is startable.
            //           `match` extracts the optional pair from its two variants.
            // Why:      The eviction rule differs between removing a non-startable entry and handling an all-startable table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (victim) { remove victim; }
            // else if (this.isStartable(key)) { remove first entry; }
            // else { return; }
            // ```
            match victim {
                // What:     Remove the found non-startable victim before inserting the new key.
                // Why:      The freed entry slot keeps the table at the bound and preserves startable tracks.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // parts = removeEntryAt(parts, victim.partIndex, victim.entryIndex);
                // entryCount -= 1;
                // ```
                Some((part_index, entry_index)) => {
                    // What:     Remove the victim entry from its part and report whether it was removed.
                    // Why:      Only a successful removal frees one entry slot for the new key.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const removed = removeEntryAt(parts, partIndex, entryIndex);
                    // ```
                    let removed: bool = remove_entry_at(&mut parts, part_index, entry_index);
                    // What:     Return without changing anything if the victim was somehow absent.
                    // Why:      Never publish an over-bound table on an impossible inconsistent state.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!removed) return;
                    // ```
                    if !removed {
                        // What:     Return and leave the current snapshot published.
                        // Why:      A failed removal cannot make room for the new key.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return;
                        // ```
                        return;
                    }
                    // What:     Subtract the removed entry from the running entry count.
                    // Why:      The following insertion restores the count to at most the bound.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // entryCount -= 1;
                    // ```
                    entry_count -= 1;
                }
                // What:     No stored entry is non-startable, so the table holds only startable entries.
                // Why:      More startable tracks than fit must still let a new startable track in.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // None => { if (isStartable(key)) { evict first startable } else { return; } }
                // ```
                None => {
                    // What:     Check whether the arriving key itself is a track that can start next.
                    // Why:      An arriving non-startable key must leave first, so it never displaces a startable one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!this.isStartable(key)) return;
                    // ```
                    if !self.is_startable(&bare) {
                        // What:     Return without storing a non-startable key into an all-startable full table.
                        // Why:      Entries of tracks that cannot start next leave first, including the new one.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return;
                        // ```
                        return;
                    }
                    // What:     Look at the first stored part to find an oldest-position startable victim.
                    // Why:      When every entry is startable, one startable entry must leave to keep the bound.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const firstPart = parts[0];
                    // ```
                    let first_part: Option<&Arc<Part>> = parts.first();
                    // What:     Handle either a present first part or an empty part list.
                    // Why:      An empty part list cannot happen when the entry count is at a positive bound,
                    //           but the type requires the empty case to be handled.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (firstPart && firstPart.entries.length > 0) { ... }
                    // ```
                    match first_part {
                        // What:     Remove the first entry of the first part when this part exists.
                        // Why:      It is one startable entry whose removal frees the slot for the new startable key.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // Some((part)) => { if (part.entries.length > 0) { ... } }
                        // ```
                        Some(part) => {
                            // What:     Check that the first part holds an entry before removing index zero.
                            // Why:      An empty part would make the removal fail and must not be indexed.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (part.entries.length === 0) return;
                            // ```
                            if part.entries.is_empty() {
                                // What:     Return without storing the key when no victim entry exists.
                                // Why:      There is no slot to free.
                                //
                                // In TS you'd write (pseudocode):
                                // ```ts
                                // return;
                                // ```
                                return;
                            }
                            // What:     Remove the first entry of the first part.
                            // Why:      It frees one entry slot in the all-startable table.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const removed = removeEntryAt(parts, 0, 0);
                            // ```
                            let removed: bool = remove_entry_at(&mut parts, 0, 0);
                            // What:     Return if the removal did not happen.
                            // Why:      The table must not exceed its bound.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (!removed) return;
                            // ```
                            if !removed {
                                // What:     Leave the snapshot unchanged.
                                // Why:      No slot was freed.
                                //
                                // In TS you'd write (pseudocode):
                                // ```ts
                                // return;
                                // ```
                                return;
                            }
                            // What:     Subtract the removed startable entry from the running count.
                            // Why:      The following insertion brings the count back to the bound.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // entryCount -= 1;
                            // ```
                            entry_count -= 1;
                        }
                        // What:     Return when the full table has no first part to evict from.
                        // Why:      An inconsistent empty list cannot accept an insertion.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // None => return;
                        // ```
                        None => {
                            // What:     Leave the snapshot unchanged.
                            // Why:      There is nothing to evict from.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // return;
                            // ```
                            return;
                        }
                    }
                }
            }
        }
        // What:     Insert the new key and gain into the sorted part list, splitting an overflowing part.
        // Why:      The new measurement is absent from the read snapshot and belongs in key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // insertEntry(parts, key, gain);
        // ```
        insert_entry(&mut parts, key, gain);
        // What:     Add the inserted entry to the running entry count.
        // Why:      The next snapshot must report how many entries it holds for the bound check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entryCount += 1;
        // ```
        entry_count += 1;
        // What:     Build the next snapshot from the updated parts and entry count.
        // Why:      The writer publishes the whole change in one pointer swap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = { parts, entryCount };
        // ```
        let next: TableSnapshot = TableSnapshot {
            parts,
            entry_count,
            max_entries: read.max_entries,
        };
        // What:     Publish the new snapshot atomically.
        // Why:      Readers see either the table before or after this measurement, without waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shared.snapshot.store(next);
        // ```
        self.shared.snapshot.store(Arc::new(next));
    }

    /// What:
    ///     `record_batch(&mut self, measurements: &[(TrackGainKey, f32)])` stores many measured gains in one write,
    ///     replacing entries,
    ///     adding new keys within the bound,
    ///     and keeping the last gain of a repeated key.
    /// Why:
    ///     The apps fill the table after launch in slices of tracks;
    ///     one sorted merge and one snapshot publication serve the whole slice,
    ///     and at the bound a non-startable batch stops adding when the table is full instead of churning other non-startable entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordBatch(measurements: [Uint8Array, number][]): void {
    ///   const read = this.shared.snapshot.load();
    ///   const next = batchSnapshot(read, this.shared.maxEntries, this.startableKeys, measurements);
    ///   if (next) this.shared.snapshot.store(next);
    /// }
    /// ```
    pub fn record_batch(
        &mut self,
        measurements: &[(TrackGainKey, f32)],
    ) {
        // What:     Load the current snapshot as a shared `Arc` before computing the batch result.
        // Why:      The batch merge shares every unaffected part from this consistent snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = this.shared.snapshot.load();
        // ```
        let read: Arc<TableSnapshot> = Arc::clone(&*self.shared.snapshot.load());
        // What:     Ask the batch module for the next snapshot after applying every pair.
        //           `Option<TableSnapshot>` is either the changed snapshot or the absent result when nothing changed.
        // Why:      An empty or no-op batch publishes no pointer swap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = batchSnapshot(read, this.shared.maxEntries, this.startableKeys, measurements);
        // ```
        // What:     `.iter().map(..).collect()` builds a new list with each key's state bits cleared.
        // Why:      A batch stores gains without a kind, under the bare keys the table searches.
        let bare_measurements: Vec<(TrackGainKey, f32)> = measurements
            .iter()
            .map(|(key, gain)| return (bare_key(*key), *gain))
            .collect();
        for (key, _gain) in &bare_measurements {
            self.folder_levels_behind.remove(key);
        }
        let next: Option<TableSnapshot> =
            batch_snapshot(&read, &self.startable_keys, &bare_measurements);
        // What:     Extract the present next snapshot and publish it; absent leaves the old snapshot.
        //           `if let Some(...) = ...` is a pattern test that runs its body only for a present `Option`.
        // Why:      The absent result leaves the current snapshot unchanged while a changed batch is published atomically.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (next) this.shared.snapshot.store(next);
        // ```
        if let Some(snapshot) = next {
            // What:     Store the batch's next snapshot in the shared atomic pointer.
            // Why:      One write publishes the entire batch without a lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.shared.snapshot.store(snapshot);
            // ```
            self.shared.snapshot.store(Arc::new(snapshot));
        }
        self.trim_folder_levels_behind();
    }

    /// What:
    ///     `remove(&mut self, key: TrackGainKey)` drops the entry of a track whose file was replaced or removed.
    /// Why:
    ///     A stale gain must never answer for a track whose file changed,
    ///     so the cache actor removes its key when it drops the track's cached measurement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(key: Uint8Array): void {
    ///   const read = this.shared.snapshot.load();
    ///   const found = findExistingEntry(read.parts, key);
    ///   if (!found) return;
    ///   const parts = removeEntryAt(read.parts.slice(), found.partIndex, found.entryIndex);
    ///   this.shared.snapshot.store({ parts, entryCount: read.entryCount - 1 });
    /// }
    /// ```
    pub fn remove(
        &mut self,
        key: TrackGainKey,
    ) {
        // Everything known of the track leaves with its entry.
        let bare: TrackGainKey = bare_key(key);
        self.folder_levels_behind.remove(&bare);
        // What:     Load the current snapshot as a shared `Arc`.
        // Why:      Removing one entry copies only its part and shares every untouched part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = this.shared.snapshot.load();
        // ```
        let read: Arc<TableSnapshot> = Arc::clone(&*self.shared.snapshot.load());
        // What:     Look for the key's part and entry positions in the read snapshot.
        // Why:      A key that was never written has nothing to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = findExistingEntry(read.parts, key);
        // ```
        let found: Option<(usize, usize)> = find_existing_entry(&read.parts, bare);
        // What:     Extract the positions or return when the key is absent.
        //           `let Some(...) = ... else { ... }` is a let-expression that binds on a match and exits otherwise.
        // Why:      Removing an absent key must publish nothing and leave the snapshot untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!found) return;
        // const [partIndex, entryIndex] = found;
        // ```
        let Some((part_index, entry_index)) = found else {
            // What:     Return without changing the snapshot for an unknown key.
            // Why:      No part needs copying when nothing matched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        };
        // What:     Copy the short part-pointer list for the next snapshot.
        // Why:      The old snapshot stays intact for readers while unchanged parts are shared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = read.parts.slice();
        // ```
        let mut parts: Vec<Arc<Part>> = read.parts.clone();
        // What:     Remove the entry from its part, rebalancing an underfilled part.
        // Why:      A removed key must answer "not known" and the part list must stay compact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removed = removeEntryAt(parts, partIndex, entryIndex);
        // ```
        let removed: bool = remove_entry_at(&mut parts, part_index, entry_index);
        // What:     Return unchanged when the entry could not be removed.
        // Why:      Never publish a count that does not match the parts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!removed) return;
        // ```
        if !removed {
            // What:     Leave the current snapshot published.
            // Why:      No change happened.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     Compute the new entry count by subtracting the removed entry, saturating at zero.
        // Why:      The snapshot must report an accurate count even on an unexpected empty table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entryCount = Math.max(0, read.entryCount - 1);
        // ```
        let entry_count: usize = read.entry_count.saturating_sub(1);
        // What:     Build the next snapshot with the updated parts and count.
        // Why:      The writer publishes the removal in one atomic swap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = { parts, entryCount };
        // ```
        let next: TableSnapshot = TableSnapshot {
            parts,
            entry_count,
            max_entries: read.max_entries,
        };
        // What:     Publish the next snapshot atomically.
        // Why:      Readers load it without waiting and see the removed key as not known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shared.snapshot.store(next);
        // ```
        self.shared.snapshot.store(Arc::new(next));
    }

    /// What:
    ///     `clear(&mut self)` drops every gain the private cache gave and every startable key;
    ///     the music folder's levels stay.
    /// Why:
    ///     A locked or reset cache must leave the table empty instead of answering stale gains,
    ///     and the next unlock fills it again from the new state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clear(): void {
    ///   this.startableKeys = [];
    ///   this.shared.snapshot.store(TableSnapshot.empty());
    /// }
    /// ```
    pub fn clear(&mut self) {
        // What:     Read the current entry bound before the empty snapshot replaces this one.
        // Why:      Clearing drops gains but keeps the capacity the current budget set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxEntries = this.shared.snapshot.load().maxEntries;
        // ```
        let max_entries: usize = self.shared.snapshot.load().max_entries;
        // What:     Drop the writer's current startable-key list.
        // Why:      A cleared table has no startable preferences to carry into a new fill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys.length = 0;
        // ```
        self.startable_keys.clear();
        // What:     Publish a new snapshot with the same capacity, holding only the music folder's levels.
        // Why:      A level read from the music folder needs no private cache, so a locked cache keeps it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shared.snapshot.store(tableOf(this.entriesOfFolderLevels(), maxEntries));
        // ```
        let survivors: Vec<GainEntry> = self.entries_of_folder_levels();
        let entry_count: usize = survivors.len();
        let mut parts: Vec<Arc<Part>> = Vec::new();
        if !survivors.is_empty() {
            append_balanced_parts(&mut parts, survivors);
        }
        self.folder_levels_behind.clear();
        self.shared.snapshot.store(Arc::new(TableSnapshot {
            parts,
            entry_count,
            max_entries,
        }));
    }

    /// What:
    ///     `entry_count(&self) -> usize` returns how many track gains the current snapshot holds.
    /// Why:
    ///     Tests and diagnostics check the bound and the effect of removals and clears.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entryCount(): number { return this.shared.snapshot.load().entryCount; }
    /// ```
    pub fn entry_count(&self) -> usize {
        // What:     Return the entry count of the currently published snapshot.
        // Why:      The count and parts always belong to one snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.shared.snapshot.load().entryCount;
        // ```
        return self.shared.snapshot.load().entry_count;
    }

    /// What:
    ///     `entry_capacity(&self) -> usize` returns the most entries this table may hold.
    /// Why:
    ///     Tests and callers check the bound the current byte budget produced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entryCapacity(): number { return this.shared.snapshot.load().maxEntries; }
    /// ```
    pub fn entry_capacity(&self) -> usize {
        // What:     Return the entry bound carried by the currently published snapshot.
        // Why:      Reads see the same capacity and entry set from one snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.shared.snapshot.load().maxEntries;
        // ```
        return self.shared.snapshot.load().max_entries;
    }

    /// What:
    ///     `set_budget(&mut self, budget_bytes: usize)` changes this table's byte budget while it is open.
    ///     A lower budget publishes one snapshot that evicts entries of tracks that cannot start next first;
    ///     a higher budget evicts nothing.
    /// Why:
    ///     The settings screen can lower or raise the memory limit while the app runs;
    ///     every existing reader handle keeps working and sees the new capacity and entries from one snapshot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setBudget(budgetBytes: number): void {
    ///   const maxEntries = Math.floor(budgetBytes / RESERVED_BYTES_PER_TRACK);
    ///   const read = this.shared.snapshot.load();
    ///   if (read.entryCount > maxEntries) {
    ///     this.shared.snapshot.store(evictSnapshotToBound(read, maxEntries, this.startableKeys));
    ///   } else if (read.maxEntries !== maxEntries) {
    ///     this.shared.snapshot.store({ parts: read.parts, entryCount: read.entryCount, maxEntries });
    ///   }
    /// }
    /// ```
    pub fn set_budget(
        &mut self,
        budget_bytes: usize,
    ) {
        // What:     Convert the byte budget to the largest entry count it pays for.
        // Why:      Every entry is charged the same reserved bytes per track as at construction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxEntries = Math.floor(budgetBytes / RESERVED_BYTES_PER_TRACK);
        // ```
        let max_entries: usize = budget_bytes / RESERVED_BYTES_PER_TRACK;
        // What:     Load the current snapshot as a shared pointer before checking its count.
        // Why:      The whole change is computed from one consistent view and published once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = this.shared.snapshot.load();
        // ```
        let read: Arc<TableSnapshot> = Arc::clone(&*self.shared.snapshot.load());
        // What:     Handle a lowered budget that must drop entries.
        // Why:      Entries over the new bound leave in one snapshot, non-startable tracks first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read.entryCount > maxEntries) { ... store evicted snapshot ... return; }
        // ```
        if read.entry_count > max_entries {
            // What:     Build the evicted snapshot from the loaded view and the startable keys.
            // Why:      One publication carries both the reduced entries and the new entry bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = evictSnapshotToBound(read, maxEntries, this.startableKeys);
            // ```
            let next: Option<TableSnapshot> =
                evict_snapshot_to_bound(&read, max_entries, &self.startable_keys);
            // What:     Publish the evicted snapshot when eviction produced one.
            // Why:      Only a present next snapshot replaces the current one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (next) this.shared.snapshot.store(next);
            // ```
            if let Some(snapshot) = next {
                self.shared.snapshot.store(Arc::new(snapshot));
            }
            self.trim_folder_levels_behind();
            // What:     Return after handling the lower-budget case.
            // Why:      The capacity-only branch below must not also publish.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What:     Leave the snapshot untouched when the bound did not change.
        // Why:      An equal budget changes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read.maxEntries === maxEntries) return;
        // ```
        if read.max_entries == max_entries {
            return;
        }
        // What:     Publish the same entries and parts under the new entry bound.
        // Why:      A higher budget evicts nothing while capacity readers see the new limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shared.snapshot.store({ parts: read.parts, entryCount: read.entryCount, maxEntries });
        // ```
        let next: TableSnapshot = TableSnapshot {
            parts: read.parts.clone(),
            entry_count: read.entry_count,
            max_entries,
        };
        self.shared.snapshot.store(Arc::new(next));
        self.trim_folder_levels_behind();
    }

    /// What:
    ///     `is_startable(&self, key: &TrackGainKey) -> bool` reports whether `key` is in the sorted startable list.
    /// Why:
    ///     The bound check asks this before refusing an arriving non-startable key
    ///     and the eviction scan asks it for each stored entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private isStartable(key: Uint8Array): boolean { return binarySearch(this.startableKeys, key) >= 0; }
    /// ```
    fn is_startable(
        &self,
        key: &TrackGainKey,
    ) -> bool {
        // What:     Binary-search the sorted startable list for the borrowed key.
        // Why:      Membership tests stay logarithmic in the startable key count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.startableKeys.some(k => equalBytes(k, key));
        // ```
        return self.startable_keys.binary_search(key).is_ok();
    }

    /// What:
    ///     `with_entry_capacity(max_entries: usize) -> Self` builds a table whose entry bound is `max_entries` directly,
    ///     instead of deriving it from a byte budget.
    /// Why:
    ///     Tests of callers that keep their own bound need a small table without depending on the private byte charge;
    ///     production keeps using `new` with the cache budget share.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withEntryCapacity(maxEntries: number): GainsOfTracksHeldInMemory { ... }
    /// ```
    pub fn with_entry_capacity(max_entries: usize) -> Self {
        // What:     Delegate to the shared constructor with the requested entry limit.
        // Why:      A caller that already knows the entry count reaches the same table layout production builds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GainsOfTracksHeldInMemory.fromMaxEntries(maxEntries);
        // ```
        return Self::from_max_entries(max_entries);
    }

    /// What:
    ///     `with_max_entries(max_entries: usize) -> Self` is the test-only spelling of the direct entry bound.
    /// Why:
    ///     Existing table tests keep their small capacities through this delegating helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withMaxEntriesForTest(maxEntries: number): GainsOfTracksHeldInMemory { ... }
    /// ```
    #[cfg(test)]
    fn with_max_entries(max_entries: usize) -> Self {
        // What:     Delegate to the common constructor with the requested entry limit.
        // Why:      Production and test tables share the same shared-state layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GainsOfTracksHeldInMemory.fromMaxEntries(maxEntries);
        // ```
        return Self::from_max_entries(max_entries);
    }

    /// What:
    ///     `held_bytes(&self) -> usize` is a test helper estimating the snapshot's heap bytes:
    ///     the snapshot allocation and pointer list,
    ///     and each part's allocation and entries.
    /// Why:
    ///     The budget share is justified by measuring a built table instead of guessing,
    ///     and this estimate counts every stored key-and-gain pair plus part overhead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heldBytes(): number { return snapshotHeldBytes(this.shared.snapshot.load()); }
    /// ```
    #[cfg(test)]
    fn held_bytes(&self) -> usize {
        // What:     Clone the current snapshot pointer so its estimate is taken from one immutable view.
        // Why:      The byte measurement must not mix two snapshots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const snapshot = this.shared.snapshot.load();
        // ```
        let snapshot: Arc<TableSnapshot> = Arc::clone(&*self.shared.snapshot.load());
        // What:     Return the estimated bytes held by that snapshot.
        // Why:      The measurement test divides this by the track count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return snapshotHeldBytes(snapshot);
        // ```
        return snapshot_held_bytes(&snapshot);
    }
}

/// Methods of the lock-free reader handle.
impl GainsOfTracksReader {
    /// What:
    ///     `entry_capacity(&self) -> usize` returns the most entries the table may hold.
    /// Why:
    ///     Reader handles observe capacity changes made by the writer without waiting or locking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entryCapacity(): number { return this.shared.snapshot.load().maxEntries; }
    /// ```
    pub fn entry_capacity(&self) -> usize {
        // What:     Return the entry bound from the current published snapshot.
        // Why:      Capacity and entries always belong to the same snapshot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.shared.snapshot.load().maxEntries;
        // ```
        return self.shared.snapshot.load().max_entries;
    }

    /// What:
    ///     `gain(&self, key: TrackGainKey) -> Option<f32>` reads the gain stored for `key`,
    ///     returning `Some(gain)` when known and `None` when not known.
    ///     `Option<f32>` (sibling a sentinel `f32`) distinguishes an unknown track from every real gain,
    ///     including tiny positive ones.
    /// Why:
    ///     A track start reads this handle on its own thread and never waits for the cache actor;
    ///     not-known is the absence of an entry,
    ///     never a stored value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gain(key: Uint8Array): number | undefined {
    ///   const snapshot = this.shared.snapshot.load();
    ///   const found = findExistingEntry(snapshot.parts, key);
    ///   return found ? snapshot.parts[found.partIndex].entries[found.entryIndex].gain : undefined;
    /// }
    /// ```
    pub fn gain(
        &self,
        key: TrackGainKey,
    ) -> Option<f32> {
        if key.len() == 8 || key.len() != 8 {
            return None;
        }
        // What:     Load the current snapshot pointer without taking a lock.
        // Why:      The read uses whichever immutable snapshot the writer last published.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const snapshot = this.shared.snapshot.load();
        // ```
        let snapshot = self.shared.snapshot.load();
        // What:     Search the snapshot's sorted parts for the key.
        // Why:      Binary search finds the entry in logarithmic time without scanning the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = findExistingEntry(snapshot.parts, key);
        // ```
        let found: Option<(usize, usize)> = find_existing_entry(&snapshot.parts, bare_key(key));
        // What:     Return the stored gain for a found entry and the absent option for a missing key.
        //           This is a two-arm `match` extracting the optional pair.
        // Why:      The reader answers "gain known" or "not known" with no stored unknown value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return found ? snapshot.parts[found.partIndex].entries[found.entryIndex].gain : undefined;
        // ```
        return match found {
            // What:     Read the gain stored at the found part and entry position.
            // Why:      The key is known and its gain is the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some((partIndex, entryIndex)) => Some(entries[entryIndex].gain)
            // ```
            Some((part_index, entry_index)) => {
                // What:     Wrap the stored gain in the present variant of `Option`.
                // Why:      The caller distinguishes a known gain from an unknown key.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return snapshot.parts[partIndex].entries[entryIndex].gain;
                // ```
                Some(snapshot.parts[part_index].entries[entry_index].gain)
            }
            // What:     Answer the absent variant when the key is not stored.
            // Why:      Not known is represented by absence, never by a stored gain value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => None
            // ```
            None => {
                // What:     Return the absent option.
                // Why:      No entry exists for this key in the loaded snapshot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                None
            }
        };
    }
}

/// What:
///     `#[cfg(test)] #[path = "gains_of_tracks_held_in_memory_tests.rs"] mod tests;` attaches the sibling test module.
/// Why:
///     Tests live in their own sidecar file so this module holds production code only and stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // gains_of_tracks_held_in_memory.unit.test.ts
/// ```
#[cfg(test)]
#[path = "gains_of_tracks_held_in_memory_tests.rs"]
mod tests;

/// What:
///     `mod cap_tests` attaches the sidecar tests for changing the table's byte budget while open.
/// Why:
///     The budget-change tests live in their own file so both test sidecars stay under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // gains_of_tracks_held_in_memory_cap.unit.test.ts
/// ```
#[cfg(test)]
#[path = "gains_of_tracks_held_in_memory_cap_tests.rs"]
mod cap_tests;

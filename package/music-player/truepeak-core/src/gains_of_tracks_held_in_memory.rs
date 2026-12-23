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
//! and it copies the snapshot's list of part pointers (one pointer per part, at most one part per `MIN_PART_ENTRIES` entries).
//! At a million tracks that is a few tens of kilobytes of pointers and one or two roughly twelve-kilobyte parts,
//! never the whole table;
//! an entry removal copies at most that same part and, when the part falls under `MIN_PART_ENTRIES`,
//! the one neighbouring part it is rebalanced with,
//! and a write at the bound adds one such victim removal to that cost.
//!
//! The part memory is sized by the measurement in `built_table_holds_only_the_reserved_bytes_per_track`:
//! a built library of `DESIGN_LIBRARY_TRACKS` entries (4,500) held 54,368 bytes, 12.081 bytes per track,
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
///     `ArcSwap` swaps shared pointers, and a new snapshot shares unchanged parts with the old snapshot
///     through `Arc` clones instead of copying their entries.
///     The sibling `Rc` is single-threaded only; `Box` has a single owner and cannot be shared between threads.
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
pub const TRACK_GAIN_KEY_DOMAIN_TAG: &[u8] =
    b"monochromatic.music-player.gain-table-key.v1";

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
///     `const PART_ENTRIES: usize` is the largest number of sorted key-and-gain entries one immutable part holds.
///     `usize` (sibling `u32`) matches `Vec` lengths and indexing without casts.
/// Why:
///     Fixed-size parts bound the work one write copies without copying the whole table;
///     a part holds 1024 entries, about twelve kilobytes of key-and-gain pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PART_ENTRIES = 1024;
/// ```
const PART_ENTRIES: usize = 1024;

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
const MIN_PART_ENTRIES: usize = PART_ENTRIES / 4;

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
///     `pub fn track_gain_key(path_or_address: &str) -> TrackGainKey` derives one track's eight-byte key
///     from its path on desktop or address on Android.
///     `&str` (sibling `String`) borrows the caller's text so hashing allocates only the small material buffer.
/// Why:
///     Both apps derive the same key from the same track text,
///     and the table stores only this digest, never the path or address itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackGainKey(pathOrAddress: string): Uint8Array {
///   const text = new TextEncoder().encode(pathOrAddress);
///   const material = concat(TRACK_GAIN_KEY_DOMAIN_TAG, u64le(BigInt(text.length)), text);
///   return u64leBytes(xxh3_64(material));
/// }
/// ```
pub fn track_gain_key(path_or_address: &str) -> TrackGainKey {
    // What:     `let text = path_or_address.as_bytes();` borrows the path's UTF-8 bytes as a slice.
    //           `.as_bytes()` is the zero-copy conversion from `&str` to `&[u8]`.
    // Why:      The length prefix and the hashed body must come from the same bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextEncoder().encode(pathOrAddress);
    // ```
    let text: &[u8] = path_or_address.as_bytes();
    // What:     `let mut material: Vec<u8> = Vec::with_capacity(...);` allocates one growable byte buffer
    //           holding the tag, the eight-byte length, and the path bytes.
    //           `Vec<u8>` (sibling `&[u8]` and `[u8; N]`) is the standard growable byte buffer;
    //           `&[u8]` cannot be extended and a fixed array's length is unknown for arbitrary paths.
    // Why:      Build the unambiguous hash input in one allocation before hashing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const material: number[] = [];
    // ```
    let mut material: Vec<u8> = Vec::with_capacity(
        TRACK_GAIN_KEY_DOMAIN_TAG.len() + size_of::<u64>() + text.len(),
    );
    // What:     `material.extend_from_slice(TRACK_GAIN_KEY_DOMAIN_TAG);` appends the domain tag bytes.
    // Why:      Every key starts with the same domain separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // material.push(...TRACK_GAIN_KEY_DOMAIN_TAG);
    // ```
    material.extend_from_slice(TRACK_GAIN_KEY_DOMAIN_TAG);
    // What:     `material.extend_from_slice(&(text.len() as u64).to_le_bytes());` appends the path byte length
    //           as eight little-endian bytes. The `&` lends the temporary array to the slice-extending call,
    //           and `.to_le_bytes()` converts the integer to its fixed-width byte array.
    // Why:      The length prefix makes the path self-delimiting inside the hashed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // material.push(...u64le(BigInt(text.length)));
    // ```
    material.extend_from_slice(&(text.len() as u64).to_le_bytes());
    // What:     `material.extend_from_slice(text);` appends the borrowed path bytes.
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
///     `struct GainEntry` is one stored pair: the eight-byte track key and the four-byte `f32` gain.
/// Why:
///     The table holds nothing else of a cache row, so one entry is twelve bytes of key and gain;
///     `f64` would be eight bytes where the gain is four, and `Option<f32>` would add a stored
///     "not known" variant the design forbids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GainEntry = { key: Uint8Array; gain: number };
/// ```
#[derive(Clone, Copy, Debug)]
struct GainEntry {
    /// The opaque eight-byte key of the measured track.
    key: TrackGainKey,
    /// The track's four-byte `f32` normalization gain.
    gain: f32,
}

/// What:
///     `struct Part` is one immutable sorted run of gain entries, with at most `PART_ENTRIES` entries.
///     `Box<[GainEntry]>` (siblings `Vec<GainEntry>` and `&[GainEntry]`) is an owned fixed-length heap slice;
///     `Vec` would carry extra spare capacity and `&[GainEntry]` borrows storage owned elsewhere.
/// Why:
///     A part is shared through `Arc` between snapshots and swapped as one unit when a write touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = { entries: ReadonlyArray<GainEntry> };
/// ```
struct Part {
    /// The sorted entries of this part, ordered by key.
    entries: Box<[GainEntry]>,
}

/// What:
///     `struct TableSnapshot` is one immutable view of the whole table:
///     its sorted list of non-overlapping parts and its total entry count.
/// Why:
///     A reader loads one snapshot and sees a consistent table,
///     while a writer publishes a snapshot that shares every unchanged part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TableSnapshot = { parts: ReadonlyArray<Part>; entryCount: number };
/// ```
struct TableSnapshot {
    /// The sorted parts whose key ranges do not overlap.
    parts: Vec<Arc<Part>>,
    /// The total number of entries across all parts.
    entry_count: usize,
}

/// Methods of the snapshot.
impl TableSnapshot {
    /// What:
    ///     `TableSnapshot::empty` builds the snapshot with no parts and no entries.
    /// Why:
    ///     A new table and a cleared table both start from this empty snapshot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static empty(): TableSnapshot { return { parts: [], entryCount: 0 }; }
    /// ```
    fn empty() -> TableSnapshot {
        // What:     Construct the empty snapshot with an empty part list and zero entries.
        // Why:      This is the shared starting state for a new or cleared table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { parts: [], entryCount: 0 };
        // ```
        return TableSnapshot {
            parts: Vec::new(),
            entry_count: 0,
        };
    }
}

/// What:
///     `struct SharedGainTable` is the lock-free state shared by the writer and every reader handle.
/// Why:
///     The writer swaps its snapshot pointer atomically and readers load it without a lock;
///     the byte-derived entry limit lives beside the pointer so every write enforces the same bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedGainTable = { snapshot: AtomicRef<TableSnapshot>; maxEntries: number };
/// ```
struct SharedGainTable {
    /// The current snapshot pointer, loaded by readers and stored by the single writer.
    snapshot: ArcSwap<TableSnapshot>,
    /// The maximum number of entries the table holds at the bound.
    max_entries: usize,
}

/// What:
///     `pub struct GainsOfTracksHeldInMemory` is the single-writer table of track gains held in memory.
/// Why:
///     The cache actor owns this value and is the only code that calls its write methods,
///     so the Rust type enforces one writer, while cloned `GainsOfTracksReader` handles read on any thread.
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
    /// The sorted keys of tracks that can start next, used to choose eviction victims.
    startable_keys: Vec<TrackGainKey>,
}

/// What:
///     `pub struct GainsOfTracksReader` is a cheap cloneable handle that reads gains from a table snapshot.
/// Why:
///     Any thread can hold one and call `gain` without a lock or a message to the cache actor;
///     it exposes only reads, so a reader cannot become a second writer.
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
            snapshot: ArcSwap::from_pointee(TableSnapshot::empty()),
            max_entries,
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
    ///     the saved track, the folder being played, the open page, and visible search results.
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
    pub fn set_startable_keys(&mut self, keys: &[TrackGainKey]) {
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
        self.startable_keys.extend_from_slice(keys);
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
    ///     a replacement updates its entry, an absent key joins the table inside the bound,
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
        if let Some((part_index, entry_index)) = find_existing_entry(&read.parts, key) {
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
            if old_entry.gain.to_bits() == gain.to_bits() {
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
        if entry_count >= self.shared.max_entries {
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
                    let removed: bool =
                        remove_entry_at(&mut parts, part_index, entry_index);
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
                    if !self.is_startable(&key) {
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
        let next: TableSnapshot = TableSnapshot { parts, entry_count };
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
    pub fn remove(&mut self, key: TrackGainKey) {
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
        let found: Option<(usize, usize)> = find_existing_entry(&read.parts, key);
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
        let next: TableSnapshot = TableSnapshot { parts, entry_count };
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
    ///     `clear(&mut self)` drops every stored gain and every startable key.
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
        // What:     Drop the writer's current startable-key list.
        // Why:      A cleared table has no startable preferences to carry into a new fill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startableKeys.length = 0;
        // ```
        self.startable_keys.clear();
        // What:     Publish a new empty snapshot.
        // Why:      Every reader now answers "not known" for every key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shared.snapshot.store(TableSnapshot.empty());
        // ```
        self.shared.snapshot.store(Arc::new(TableSnapshot::empty()));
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
    ///     Tests and callers check the bound the byte budget produced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entryCapacity(): number { return this.shared.maxEntries; }
    /// ```
    pub fn entry_capacity(&self) -> usize {
        // What:     Return the shared entry limit derived at construction.
        // Why:      Every write enforces this same limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.shared.maxEntries;
        // ```
        return self.shared.max_entries;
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
    ///     `with_max_entries(max_entries: usize) -> Self` is a test-only constructor with a small direct entry bound.
    /// Why:
    ///     Bound tests need tiny capacities without depending on the production byte charge.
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
    ///     the snapshot allocation and pointer list, and each part's allocation and entries.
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
    ///     `gain(&self, key: TrackGainKey) -> Option<f32>` reads the gain stored for `key`,
    ///     returning `Some(gain)` when known and `None` when not known.
    ///     `Option<f32>` (sibling a sentinel `f32`) distinguishes an unknown track from every real gain,
    ///     including tiny positive ones.
    /// Why:
    ///     A track start reads this handle on its own thread and never waits for the cache actor;
    ///     not-known is the absence of an entry, never a stored value.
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
        let found: Option<(usize, usize)> = find_existing_entry(&snapshot.parts, key);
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
fn replace_gain_in_part(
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
            entries.push(GainEntry { key, gain });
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
///     Every part built by replacement, insertion, split or rebalance takes the same immutable shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partFromEntries(entries: GainEntry[]): Part { return { entries }; }
/// ```
fn part_from_entries(entries: Vec<GainEntry>) -> Arc<Part> {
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
///     in the sorted non-overlapping parts, returning its `(part index, entry index)` when stored.
/// Why:
///     Reads, replacements and removals all need one search over sorted parts and sorted entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findExistingEntry(parts: Part[], key: Uint8Array): [number, number] | undefined {
///   // binary-search parts by first key, then binary-search the chosen part's entries
/// }
/// ```
fn find_existing_entry(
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
        // if (parts[middle].entries[0].key <= key) { ... }
        // ```
        if parts[middle].entries[0].key <= key {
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
    // const found = binarySearchBy(entries, (entry) => compareBytes(entry.key, key));
    // ```
    let found: Result<usize, usize> =
        entries.binary_search_by(|entry| return entry.key.cmp(&key));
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
///     At the bound this entry leaves first, so tracks that can start next keep their gains longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstNonStartable(parts: Part[], startableKeys: Uint8Array[]): [number, number] | undefined {
///   for (const [partIndex, part] of parts.entries())
///     for (const [entryIndex, entry] of part.entries.entries())
///       if (!startableKeys.includes(entry.key)) return [partIndex, entryIndex];
///   return undefined;
/// }
/// ```
fn find_first_non_startable_entry(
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
            // if (binarySearch(startableKeys, entry.key) < 0) return [partIndex, entryIndex];
            // ```
            if startable_keys.binary_search(&entry.key).is_err() {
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
fn insert_entry(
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
        let entries: [GainEntry; 1] = [GainEntry { key, gain }];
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
        // if (parts[middle].entries[0].key <= key) { ... }
        // ```
        if parts[middle].entries[0].key <= key {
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
        old_entries.binary_search_by(|entry| return entry.key.cmp(&key));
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
    entries.push(GainEntry { key, gain });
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
///     dropping an emptied part and rebalancing an underfilled part, returning whether an entry was removed.
/// Why:
///     Dropping a track removes only its part's entry while keeping the part list compact for bounded write cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEntryAt(parts: Part[], partIndex: number, entryIndex: number): boolean {
///   // rebuild the part without that entry, drop if empty, rebalance if underfull
/// }
/// ```
fn remove_entry_at(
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
fn rebalance_underfilled_part(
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
    let neighbor_index: usize = if index + 1 < parts.len() { index + 1 } else { index - 1 };
    // What:     Order the two indexes so the left part comes first in key order.
    // Why:      The combined sorted entries must preserve part order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftIndex = Math.min(index, neighborIndex), rightIndex = Math.max(index, neighborIndex);
    // ```
    let left_index: usize = if index < neighbor_index { index } else { neighbor_index };
    // What:     Name the right part's index in sorted order.
    // Why:      Concatenating left then right keeps the combined entries sorted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightIndex = Math.max(index, neighborIndex);
    // ```
    let right_index: usize = if index < neighbor_index { neighbor_index } else { index };
    // What:     Allocate one buffer sized for both parts' entries together.
    // Why:      The rebalance copies only these two neighboring parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = [];
    // ```
    let mut combined: Vec<GainEntry> = Vec::with_capacity(
        parts[left_index].entries.len() + parts[right_index].entries.len(),
    );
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
///     `snapshot_held_bytes` estimates the heap bytes one snapshot holds:
///     its own shared allocation, its part-pointer vector, and each part's allocation and entries.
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
fn snapshot_held_bytes(snapshot: &TableSnapshot) -> usize {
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

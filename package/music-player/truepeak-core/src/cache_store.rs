//! Encrypted immutable segment store with bounded chunk cache (behind `service`).
//!
//! Improvements over the bundle's `reference/src/store.rs`:
//! - Each segment draws a 128-bit random ID and derives its own AES-256-GCM key via `cache_derive::seg_key`,
//!   eliminating the 40-bit random segment ID nonce birthday bound.
//! - `prefetch_range` orders segments strictly largest-first (ignoring `last_hit`) so a tiny
//!   newly saved segment cannot starve a whole page read.
//! - `preload` reads files with `read_exact_at` instead of `read_to_end`,
//!   so repeated calls
//!   after eviction never read from EOF and panic.
//! - Cross-platform `read_exact_at` (Unix `pread`,
//!   Windows `seek_read`) and `#[cfg(unix)]` directory fsync.
//!
//! What is forced to the disk:
//! only a merge,
//! before it deletes the segments it was made from.
//! Those hold levels that took hours to measure,
//! and without the forced write a power loss could leave neither them nor the merged one.
//! A save and a lock rebuild delete nothing that a manifest on disk may still need,
//! so a power loss costs them what was written last,
//! which is measured again.

/// Import the store-family key type.
use crate::cache_derive::Key;
/// Import the AES-256-GCM cipher type stored per segment.
use aes_gcm::Aes256Gcm;
/// Import standard collections used for the chunk cache and eviction order.
use std::collections::{
    BTreeSet,
    HashMap,
};
/// Import filesystem types for segment handles.
use std::fs;
/// Import the path type of the store directory.
use std::path::PathBuf;

/// Positioned reads and directory fsync across Unix and Windows.
mod positioned_io;
/// Segment file naming,
/// chunk crypto,
/// and manifest parsing.
mod segment_format;
/// Streaming writer for one array level of a new segment.
mod segment_writer;
/// Bounded chunk cache and positioned reads.
mod chunk_cache;
/// Chunk cache insertion,
/// range prefetching and chunk loading.
mod chunk_cache_reads;
/// Point and batched lookups across segments.
mod lookup;
/// Streaming sorted lookups with bucket spilling.
mod batch_lookup;
/// Opening a store after whatever ended the last run.
mod opening;
/// Manifest and segment writes.
mod writes;
/// Streaming merge of size-tiered segments.
mod merge;
/// Re-export the positioned read and directory sync helpers.
pub use self::positioned_io::{
    read_exact_at,
    sync_dir,
};

/// Import segment parsing and naming helpers used by `Store::open`.
use self::segment_format::{
    records_per_chunk,
};

/// Plaintext target width of each sealed chunk.
pub const CHUNK: usize = 4096;

/// Byte width of one index entry:
/// 8-byte big-endian ID plus 1 continuation flag byte.
pub(crate) const ENTRY_LEN: usize = 9;

/// Estimated per-chunk bookkeeping overhead counted toward `cache_bytes`.
pub(crate) const SLOT_OVERHEAD: usize = 96;

/// Manifest format header line.
const MANIFEST_HEAD: &str = "monochromatic-cache-store v3";

/// What:
///     `const FORCED_MANIFEST: &str` names the file of the manifest that is forced to the disk.
/// Why:
///     It is written only before merged segments are deleted.
///     No other write touches it,
///     whatever a power loss makes of the others,
///     also when the program was started again in between and read those from memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORCED_MANIFEST = "manifest-forced";
/// ```
const FORCED_MANIFEST: &str = "manifest-forced";

/// What:
///     `const SAVED_MANIFESTS: [&str; 2]` names the files a manifest that is not forced is written to in turn.
///     `[&str; 2]` is an array of exactly two borrowed strings (not a growable `Vec<String>`).
/// Why:
///     A power loss can empty the one written last,
///     and then the other still counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAVED_MANIFESTS = ["manifest-a", "manifest-b"] as const;
/// ```
const SAVED_MANIFESTS: [&str; 2] = ["manifest-a", "manifest-b"];

/// What:
///     `const MANIFEST_SLOTS: [&str; 3]` names every file a manifest can stand in.
/// Why:
///     The opening reads all of them and takes the latest that is whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_SLOTS = [FORCED_MANIFEST, ...SAVED_MANIFESTS] as const;
/// ```
const MANIFEST_SLOTS: [&str; 3] = [FORCED_MANIFEST, SAVED_MANIFESTS[0], SAVED_MANIFESTS[1]];

/// Measured I/O statistics exposed for tests and diagnostics.
#[derive(Clone, Default, Debug)]
pub struct IoStats {
    /// Physical read syscalls issued.
    pub read_calls: u64,
    /// Total ciphertext bytes read from segment files.
    pub read_bytes: u64,
    /// Total bytes written (segments plus manifests).
    pub written_bytes: u64,
    /// Number of fsync calls performed.
    pub fsyncs: u64,
    /// Temporary bucket bytes written or read during spilling batch lookups.
    pub temp_bytes: u64,
    /// Non-sequential read jumps per open file.
    pub seeks: u64,
    /// Last ending byte offset read per `(segment_id, array, level)`.
    last_end: HashMap<(u128, u8, u8), u64>,
}

/// Outcome of one `Store::preload` call.
/// What:
///     `PreloadOutcome` names what one preload call achieved:
///     every requested chunk is held,
///     a missing chunk does not fit the cache budget,
///     the configured read-size slice ended before all chunks were held,
///     or a cache-level caller has no open store because the cache is locked.
/// Why:
///     A caller can stop when all records are held or when the budget is full,
///     and can keep calling at idle when a bounded slice left more to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreloadOutcome = "allHeld" | "budgetFull" | "moreLeft" | "locked";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreloadOutcome {
    /// Every requested record's chunks are in memory;
    /// later lookups of them read no file.
    AllHeld,
    /// The cache budget is full and the next missing chunk does not fit.
    BudgetFull,
    /// This call reached its read-size bound with requested chunks still missing.
    MoreLeft,
    /// The cache is locked,
    /// so it has no open store to preload.
    Locked,
}

/// Configuration for one `Store` instance.
#[derive(Clone)]
pub struct Config {
    /// Family byte separating nonces across stores sharing the same key lineage.
    pub family: u8,
    /// Fixed byte width of each record in each array.
    pub rec_lens: Vec<usize>,
    /// Store-family key (each segment derives its own cipher key from this plus its 128-bit ID).
    pub key: Key,
    /// Maximum resident chunk cache bytes (plaintext plus `SLOT_OVERHEAD`).
    pub cache_bytes: usize,
    /// Memory budget for sorting batch lookups before spilling to bucket files.
    pub transient_bytes: usize,
    /// Whether saves merge segments of equal size tier (false for lock stores).
    pub merge: bool,
    /// Number of segments per size tier that trigger a streaming k-way merge.
    pub fan_in: usize,
}

/// On-disk metadata and open file handles for one immutable segment.
struct Seg {
    /// Random 128-bit identifier naming this segment's files.
    id: u128,
    /// AES-256-GCM cipher derived from the family key and this segment's id.
    cipher: Aes256Gcm,
    /// Per array then per level record counts from the manifest.
    levels: Vec<Vec<u64>>,
    /// Open read handles per array then per level.
    files: Vec<Vec<fs::File>>,
}

/// Internal sentinel signaling a segment failed AES-GCM authentication and must be dropped.
struct Broken(
    /// Index of the segment that failed AES-GCM authentication.
    usize,
);

/// Forward-pass cursor for streaming sorted batch lookups.
struct Cursor {
    /// Index of the segment this cursor reads.
    seg_index: usize,
    /// Data chunk index whose decrypted bytes `buf` should hold.
    chunk_index: u64,
    /// Total data chunks in the segment for the current array.
    chunk_count: u64,
    /// Decrypted bytes of the loaded chunk.
    buf: Vec<u8>,
    /// Byte offset of the next record to read inside `buf`.
    pos: usize,
    /// Whether `buf` holds a decrypted chunk ready to read.
    loaded: bool,
    /// Set once the segment failed authentication and must be dropped.
    dead: bool,
}

/// Cache key identifying one decrypted chunk.
type ChunkKey = (u128, u8, u8, u64);

/// Immutable segmented encrypted record store with bounded chunk caching.
pub struct Store {
    /// Directory holding manifests and segment files.
    dir: PathBuf,
    /// Configuration this store was opened with.
    cfg: Config,
    /// Active immutable segments in lookup order.
    segs: Vec<Seg>,
    /// Decrypted chunks by cache key with their last-use tick.
    cache: HashMap<ChunkKey, (Vec<u8>, u64)>,
    /// Eviction order keyed by index flag then last-use tick.
    order: BTreeSet<(bool, u64, ChunkKey)>,
    /// Resident bytes counted toward the cache budget.
    held: usize,
    /// Monotonic tick used for least-recently-used eviction.
    tick: u64,
    /// Last segment that served each array for hit-first ordering.
    last_hit: Vec<Option<u128>>,
    /// Manifest sequence number of the last write.
    seq: u64,
    /// What:
    ///     `kept: Option<&'static str>` is the manifest this store was opened with,
    ///     or `None` for a new store and after a forced manifest took its place.
    ///     `&'static str` borrows a name built into the program (not an owned `String`).
    /// Why:
    ///     It mostly reached the disk long ago,
    ///     so no write goes over it before a forced one says the same and more.
    kept: Option<&'static str>,
    /// What:
    ///     `broken_input: Option<usize>` is the segment a merge found unreadable,
    ///     by its place in `segs` (`usize` indexes a list;
    ///     `u32` or `u64` would need casts).
    /// Why:
    ///     `save` drops that segment and goes on instead of failing at every later merge.
    broken_input: Option<usize>,
    /// Cumulative I/O counters for diagnostics and tests.
    pub stats: IoStats,
}

/// Sizes,
/// budgets and totals of an open store.
impl Store {
    /// Number of active segments currently loaded.
    pub fn segments(&self) -> usize {
        return self.segs.len();
    }

    /// Total records across all active segments for `array`.
    pub fn records(
        &self,
        array: usize,
    ) -> u64 {
        let mut total: u64 = 0;
        for seg in &self.segs {
            total += seg.levels[array][0];
        }
        return total;
    }

    /// Current configured cache budget in bytes.
    pub fn cache_bytes(&self) -> usize {
        return self.cfg.cache_bytes;
    }

    /// What:
    ///     `pub fn held_bytes(&self) -> usize` returns the plaintext bytes of cached chunks plus
    ///     `SLOT_OVERHEAD` for each cached chunk,
    ///     the same total the budget counts.
    /// Why:
    ///     Tests and the cache-level preload compare what is resident with the configured share,
    ///     and callers need the current occupancy before choosing how much room remains.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heldBytes(): number { return this.held; }
    /// ```
    pub fn held_bytes(&self) -> usize {
        return self.held;
    }

    /// Update the transient sorting budget used by batched lookups.
    /// What:
    ///     `set_transient_bytes` replaces `cfg.transient_bytes` with the budget that goes with a new cap.
    /// Why:
    ///     A cap change also carries its matching transient budget,
    ///     so a later lookup spills under the new allowance instead of the old one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setTransientBytes(bytes: number): void { this.cfg.transientBytes = bytes; }
    /// ```
    pub(crate) fn set_transient_bytes(
        &mut self,
        bytes: usize,
    ) {
        // What:     Write the new byte allowance into the store's configuration.
        // Why:      Batched lookups read `cfg.transient_bytes` for their spill threshold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.cfg.transientBytes = bytes;
        // ```
        self.cfg.transient_bytes = bytes;
    }

    /// Update the resident chunk cache budget,
    /// evicting oldest entries if needed.
    pub fn set_cache_bytes(
        &mut self,
        bytes: usize,
    ) {
        self.cfg.cache_bytes = bytes;
        while self.held > self.cfg.cache_bytes && !self.cache.is_empty() {
            let Some((_, _, old_key)) = self.order.pop_first() else {
                break;
            };
            if let Some((data, _)) = self.cache.remove(&old_key) {
                self.held -= data.len() + SLOT_OVERHEAD;
            }
        }
    }

    /// What:
    ///     `transient_bytes` returns the store's current transient sorting budget for tests.
    /// Why:
    ///     Tests check that a cap change also updated the transient budget each store holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transientBytes(): number { return this.cfg.transientBytes; }
    /// ```
    #[cfg(test)]
    pub(crate) fn transient_bytes(&self) -> usize {
        // What:     Read back the configuration field a prior `set_transient_bytes` wrote.
        // Why:      The test verifies the new transient allowance reached this store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cfg.transientBytes;
        // ```
        return self.cfg.transient_bytes;
    }

    /// Clear all cached chunks.
    pub fn drop_cache(&mut self) {
        self.cache.clear();
        self.order.clear();
        self.held = 0;
    }

    /// Compute total chunk memory required to hold every chunk of `arrays` resident.
    pub fn loaded_bytes(
        &self,
        arrays: &[usize],
    ) -> usize {
        let mut total: usize = 0;
        for seg in &self.segs {
            for (arr_idx, arr_levels) in seg.levels.iter().enumerate() {
                if !arrays.contains(&arr_idx) {
                    continue;
                }
                for (lvl_idx, count) in arr_levels.iter().enumerate() {
                    let rec_len = if lvl_idx == 0 {
                        self.cfg.rec_lens[arr_idx]
                    } else {
                        ENTRY_LEN
                    };
                    let per_chunk = records_per_chunk(rec_len) as u64;
                    let chunks = count.div_ceil(per_chunk) as usize;
                    total += (*count as usize) * rec_len + chunks * SLOT_OVERHEAD;
                }
            }
        }
        return total;
    }

}

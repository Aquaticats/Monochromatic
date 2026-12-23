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

/// Import the store-family key type.
use crate::cache_derive::Key;
/// Import the AES-256-GCM cipher type stored per segment.
use aes_gcm::Aes256Gcm;
/// Import standard collections used for the chunk cache and eviction order.
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};
/// Import filesystem types for segment handles.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import path types for store directories and segment files.
use std::path::{
    Path,
    PathBuf,
};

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
    build_seg_cipher,
    parse_manifest,
    records_per_chunk,
    seg_file,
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
    /// Cumulative I/O counters for diagnostics and tests.
    pub stats: IoStats,
}

/// Open a segment store and scan its arrays.
impl Store {
    /// Open or create the store at `dir`,
    /// cleaning up leftover temp files and unlisted segments.
    pub fn open(
        dir: &Path,
        cfg: Config,
    ) -> io::Result<Store> {
        fs::create_dir_all(dir)?;
        let array_count = cfg.rec_lens.len();
        let mut best: Option<(u64, Vec<(u128, Vec<Vec<u64>>)>)> = None;
        for name in ["manifest-a", "manifest-b"] {
            let Ok(text) = fs::read_to_string(dir.join(name)) else {
                continue;
            };
            let Some((seq_num, listed_segs)) = parse_manifest(&text) else {
                continue;
            };
            let is_newer = match best.as_ref() {
                Some((best_seq, _)) => seq_num > *best_seq,
                None => true,
            };
            if is_newer {
                best = Some((seq_num, listed_segs));
            }
        }
        let (seq, listed) = best.unwrap_or((0, Vec::new()));
        let mut keep: HashSet<PathBuf> = HashSet::new();
        for (seg_id, levels) in &listed {
            for (arr_idx, arr_levels) in levels.iter().enumerate() {
                for lvl_idx in 0..arr_levels.len() {
                    keep.insert(seg_file(dir, *seg_id, arr_idx, lvl_idx));
                }
            }
        }
        for entry_res in fs::read_dir(dir)? {
            let entry = entry_res?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "manifest-a" || name == "manifest-b" || keep.contains(&path) {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
        let mut segs: Vec<Seg> = Vec::new();
        for (seg_id, levels) in listed {
            let mut files: Vec<Vec<fs::File>> = Vec::with_capacity(levels.len());
            let mut missing = false;
            for (arr_idx, arr_levels) in levels.iter().enumerate() {
                let mut arr_files: Vec<fs::File> = Vec::with_capacity(arr_levels.len());
                for lvl_idx in 0..arr_levels.len() {
                    match fs::File::open(seg_file(dir, seg_id, arr_idx, lvl_idx)) {
                        Ok(handle) => arr_files.push(handle),
                        Err(_) => {
                            missing = true;
                            break;
                        }
                    }
                }
                if missing {
                    break;
                }
                files.push(arr_files);
            }
            if missing {
                continue;
            }
            let cipher = build_seg_cipher(&cfg.key, seg_id);
            segs.push(Seg {
                id: seg_id,
                cipher,
                levels,
                files,
            });
        }
        let slots = cfg.cache_bytes / (CHUNK + SLOT_OVERHEAD) + 1;
        let mut cache: HashMap<ChunkKey, (Vec<u8>, u64)> = HashMap::new();
        cache.reserve(slots);
        return Ok(Store {
            dir: dir.to_path_buf(),
            cfg,
            segs,
            cache,
            order: BTreeSet::new(),
            held: 0,
            tick: 0,
            last_hit: vec![None; array_count],
            seq,
            stats: IoStats::default(),
        });
    }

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

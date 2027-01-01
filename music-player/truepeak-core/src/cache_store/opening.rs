//! Opening a segment store after whatever ended the last run (behind `service`).

/// Import segment naming,
/// sizes and manifest parsing.
use super::segment_format::{
    build_seg_cipher,
    parse_manifest,
    records_per_chunk,
    seg_file,
};
/// Import the store types and the manifest slot names this module extends.
use super::{
    CHUNK,
    ChunkKey,
    Config,
    ENTRY_LEN,
    IoStats,
    MANIFEST_SLOTS,
    SLOT_OVERHEAD,
    Seg,
    Store,
};

/// Import the collections for the kept files and the chunk cache.
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};
/// Import filesystem helpers for manifests and segments.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import path types for store directories and segment files.
use std::path::{
    Path,
    PathBuf,
};

/// One manifest that was read back with a matching checksum.
struct Listing {
    /// Sequence number,
    /// higher for a later write.
    seq: u64,
    /// File name this manifest was read from.
    slot: &'static str,
    /// Segment ids with their record counts per array and level.
    segments: Vec<(u128, Vec<Vec<u64>>)>,
}

/// What:
///     `fn open_segment(dir: &Path, cfg: &Config, seg_id: u128, levels: &[Vec<u64>]) -> Option<Seg>`
///     opens the files of one listed segment,
///     or answers `None` (not an error) when one is absent or not of the length its record count gives.
///     `&Path` and `&[Vec<u64>]` are borrowed views (not `PathBuf` or an owned `Vec`),
///     and `u128` is the segment's random 128-bit name.
/// Why:
///     A save is not forced to the disk,
///     so a power loss can leave a listed file empty or cut short.
///     Reading such a file would fail every lookup that reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openSegment(dir, cfg, segId, levels): Seg | undefined { /* stat each file, then open it */ }
/// ```
fn open_segment(
    dir: &Path,
    cfg: &Config,
    seg_id: u128,
    levels: &[Vec<u64>],
) -> Option<Seg> {
    let mut files: Vec<Vec<fs::File>> = Vec::with_capacity(levels.len());
    for (arr_idx, arr_levels) in levels.iter().enumerate() {
        let mut arr_files: Vec<fs::File> = Vec::with_capacity(arr_levels.len());
        for (lvl_idx, count) in arr_levels.iter().enumerate() {
            // What:     `.ok()?` turns a failed open into an early `None` answer.
            // Why:      A segment with an unopenable file is skipped as a whole.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = tryOpen(path); if (!file) return undefined;
            // ```
            let file = fs::File::open(seg_file(dir, seg_id, arr_idx, lvl_idx)).ok()?;
            // What:     Level 0 holds records, higher levels hold index entries of another width.
            // Why:      The expected length depends on the width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const recLen = lvlIdx === 0 ? cfg.recLens[arrIdx] : ENTRY_LEN;
            // ```
            let rec_len: usize = if lvl_idx == 0 {
                *cfg.rec_lens.get(arr_idx)?
            } else {
                ENTRY_LEN
            };
            // What:     `count.div_ceil(..)` is division rounded up: the number of sealed chunks.
            //           Each chunk adds a 16-byte authentication tag to its records.
            // Why:      This is the exact length the writer left.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expected = count * recLen + 16 * Math.ceil(count / perChunk);
            // ```
            let chunks: u64 = count.div_ceil(records_per_chunk(rec_len) as u64);
            let expected: u64 = count * rec_len as u64 + 16 * chunks;
            if file.metadata().ok()?.len() != expected {
                return None;
            }
            arr_files.push(file);
        }
        files.push(arr_files);
    }
    return Some(Seg {
        id: seg_id,
        cipher: build_seg_cipher(&cfg.key, seg_id),
        levels: levels.to_vec(),
        files,
    });
}

/// What:
///     `fn read_listings(dir: &Path) -> Vec<Listing>` reads every manifest slot that holds a whole manifest,
///     the latest first.
/// Why:
///     An absent,
///     empty or half-written slot is passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readListings = (dir) => SLOTS.flatMap(read).sort((a, b) => b.seq - a.seq);
/// ```
fn read_listings(dir: &Path) -> Vec<Listing> {
    let mut listings: Vec<Listing> = Vec::new();
    for slot in MANIFEST_SLOTS {
        let Ok(text) = fs::read_to_string(dir.join(slot)) else {
            continue;
        };
        let Some((seq, segments)) = parse_manifest(&text) else {
            continue;
        };
        listings.push(Listing {
            seq,
            slot,
            segments,
        });
    }
    listings.sort_by_key(|listing| return std::cmp::Reverse(listing.seq));
    return listings;
}

/// Open a segment store and scan its arrays.
impl Store {
    /// Open or create the store at `dir`,
    /// cleaning up leftover temp files and unlisted segments.
    ///
    /// The latest manifest counts,
    /// without the segments that are absent or cut short.
    /// When that leaves none of those it lists,
    /// as after a lock rebuild that a power loss undid,
    /// an earlier manifest with a whole segment counts instead.
    pub fn open(
        dir: &Path,
        cfg: Config,
    ) -> io::Result<Store> {
        fs::create_dir_all(dir)?;
        let array_count = cfg.rec_lens.len();
        let listings: Vec<Listing> = read_listings(dir);
        // What:     The sequence number goes on from the latest whole manifest, whichever one is used.
        // Why:      The next write must count as the latest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seq = listings[0]?.seq ?? 0;
        // ```
        let seq: u64 = listings.first().map_or(0, |listing| return listing.seq);
        let mut kept: Option<&'static str> = listings.first().map(|listing| return listing.slot);
        let mut segs: Vec<Seg> = Vec::new();
        for listing in &listings {
            let whole: Vec<Seg> = listing
                .segments
                .iter()
                .filter_map(|(seg_id, levels)| return open_segment(dir, &cfg, *seg_id, levels))
                .collect();
            if listing.segments.is_empty() || !whole.is_empty() {
                kept = Some(listing.slot);
                segs = whole;
                break;
            }
        }
        let mut keep: HashSet<PathBuf> = HashSet::new();
        for seg in &segs {
            for (arr_idx, arr_levels) in seg.levels.iter().enumerate() {
                for lvl_idx in 0..arr_levels.len() {
                    keep.insert(seg_file(dir, seg.id, arr_idx, lvl_idx));
                }
            }
        }
        for entry_res in fs::read_dir(dir)? {
            let entry = entry_res?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if MANIFEST_SLOTS.contains(&name.as_str()) || keep.contains(&path) {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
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
            kept,
            broken_input: None,
            stats: IoStats::default(),
        });
    }
}

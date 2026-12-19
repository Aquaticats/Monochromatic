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

/// Import per-segment key derivation and hex formatting.
use crate::cache_derive::{
    Key,
    hex,
    seg_key,
};

/// Import AES-256-GCM types and in-place AEAD traits from `aes-gcm` 0.11.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    Tag,
    aead::{
        AeadInOut,
        inout::InOutBuf,
    },
};

/// Import standard collections used for the chunk cache and eviction order.
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};

/// Import filesystem and I/O helpers.
use std::fs;
use std::io::{
    self,
    Read,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};

/// Import XXH3-64 for manifest integrity checks.
use twox_hash::XxHash3_64;

/// Plaintext target width of each sealed chunk.
pub const CHUNK: usize = 4096;

/// Byte width of one index entry:
/// 8-byte big-endian ID plus 1 continuation flag byte.
const ENTRY_LEN: usize = 9;

/// Estimated per-chunk bookkeeping overhead counted toward `cache_bytes`.
const SLOT_OVERHEAD: usize = 96;

/// Manifest format header line.
const MANIFEST_HEAD: &str = "monochromatic-cache-store v3";

/// Cross-platform positioned read that fills `buf` completely starting at `offset`.
pub fn read_exact_at(
    file: &fs::File,
    buf: &mut [u8],
    offset: u64,
) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        return file.read_exact_at(buf, offset);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut filled: usize = 0;
        while filled < buf.len() {
            let count = file.seek_read(&mut buf[filled..], offset + filled as u64)?;
            if count == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "unexpected EOF during seek_read",
                ));
            }
            filled += count;
        }
        return Ok(());
    }
}

/// fsync a directory entry change on Unix;
/// no-op on Windows where directory handles cannot be synced via `File::open`.
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        fs::File::open(dir)?.sync_all()?;
    }
    let _ = dir;
    return Ok(());
}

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
    id: u128,
    cipher: Aes256Gcm,
    levels: Vec<Vec<u64>>,
    files: Vec<Vec<fs::File>>,
}

/// Internal sentinel signaling a segment failed AES-GCM authentication and must be dropped.
struct Broken(usize);

/// Forward-pass cursor for streaming sorted batch lookups.
struct Cursor {
    seg_index: usize,
    chunk_index: u64,
    chunk_count: u64,
    buf: Vec<u8>,
    pos: usize,
    loaded: bool,
    dead: bool,
}

/// Cache key identifying one decrypted chunk.
type ChunkKey = (u128, u8, u8, u64);

/// Read the 8-byte big-endian record ID prefix.
fn rec_id(record: &[u8]) -> u64 {
    return u64::from_be_bytes([
        record[0], record[1], record[2], record[3], record[4], record[5], record[6], record[7],
    ]);
}

/// Number of records stored per full chunk for record width `rec_len`.
fn records_per_chunk(rec_len: usize) -> usize {
    return CHUNK / rec_len;
}

/// Plaintext byte length of chunk `chunk_index` in an array holding `total_records`.
fn chunk_plain_len(
    total_records: u64,
    rec_len: usize,
    chunk_index: u64,
) -> usize {
    let per_chunk = records_per_chunk(rec_len) as u64;
    let remaining = total_records.saturating_sub(chunk_index * per_chunk);
    return (remaining.min(per_chunk) as usize) * rec_len;
}

/// Build the 12-byte GCM nonce unique within a segment's own derived key.
fn chunk_nonce(
    family: u8,
    array: usize,
    level: usize,
    chunk_index: u64,
) -> [u8; 12] {
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    nonce_bytes[0] = family;
    nonce_bytes[1] = array as u8;
    nonce_bytes[2] = level as u8;
    nonce_bytes[4..8].copy_from_slice(&(chunk_index as u32).to_le_bytes());
    return nonce_bytes;
}

/// Build the AES-256-GCM cipher for one segment from the store family key and segment ID.
fn build_seg_cipher(
    family_key: &Key,
    seg_id: u128,
) -> Aes256Gcm {
    let derived_key = seg_key(family_key, seg_id);
    return Aes256Gcm::new(&derived_key.into());
}

/// Build the on-disk filename for one segment level.
fn seg_file(
    dir: &Path,
    seg_id: u128,
    array: usize,
    level: usize,
) -> PathBuf {
    let id_hex = hex(&seg_id.to_be_bytes());
    return dir.join(format!("s{id_hex}-a{array}-l{level}"));
}

/// Generate a fresh 128-bit random segment ID.
fn new_seg_id() -> io::Result<u128> {
    let mut raw: [u8; 16] = [0_u8; 16];
    getrandom::fill(&mut raw).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    return Ok(u128::from_be_bytes(raw));
}

/// Record an `InvalidData` error as a broken segment;
/// pass other I/O errors straight through.
fn wrap_broken(
    error: io::Error,
    seg_index: usize,
) -> Result<io::Result<()>, Broken> {
    if error.kind() == io::ErrorKind::InvalidData {
        return Err(Broken(seg_index));
    }
    return Ok(Err(error));
}

/// Decrypt a chunk buffer `[ciphertext | 16-byte tag]` in place and truncate to plaintext length.
fn decrypt_chunk_in_place(
    cipher: &Aes256Gcm,
    nonce_bytes: [u8; 12],
    buf: &mut Vec<u8>,
    plain_len: usize,
) -> io::Result<()> {
    if buf.len() != plain_len + 16 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "chunk length mismatch",
        ));
    }
    let (body, tag_bytes) = buf.split_at_mut(plain_len);
    let mut tag_array: [u8; 16] = [0_u8; 16];
    tag_array.copy_from_slice(tag_bytes);
    let nonce = Nonce::from(nonce_bytes);
    let tag = Tag::from(tag_array);
    cipher
        .decrypt_inout_detached(&nonce, b"", InOutBuf::from(body), &tag)
        .map_err(|_| {
            return io::Error::new(io::ErrorKind::InvalidData, "chunk failed GCM check");
        })?;
    buf.truncate(plain_len);
    return Ok(());
}

/// Parse one manifest file if its XXH3-64 trailing checksum matches.
fn parse_manifest(text: &str) -> Option<(u64, Vec<(u128, Vec<Vec<u64>>)>)> {
    let trimmed = text.trim_end_matches('\n');
    let body_end = trimmed.rfind('\n')? + 1;
    let (body, last_line) = text.split_at(body_end);
    let check_hex = last_line.trim().strip_prefix("check ")?;
    let expected = u64::from_str_radix(check_hex, 16).ok()?;
    if XxHash3_64::oneshot(body.as_bytes()) != expected {
        return None;
    }
    let mut lines = body.lines();
    let seq_text = lines.next()?.strip_prefix(MANIFEST_HEAD)?.trim();
    let seq: u64 = seq_text.parse().ok()?;
    let mut listed: Vec<(u128, Vec<Vec<u64>>)> = Vec::new();
    for line in lines {
        let mut parts = line.split(' ');
        let id = u128::from_str_radix(parts.next()?, 16).ok()?;
        let mut levels: Vec<Vec<u64>> = Vec::new();
        for arr_text in parts {
            let mut arr_counts: Vec<u64> = Vec::new();
            for count_text in arr_text.split(',') {
                let count: u64 = count_text.parse().ok()?;
                arr_counts.push(count);
            }
            levels.push(arr_counts);
        }
        listed.push((id, levels));
    }
    return Some((seq, listed));
}

/// Streaming writer for one level of one array inside a new segment.
struct LevelWriter {
    file: fs::File,
    tmp_path: PathBuf,
    final_path: PathBuf,
    dir: PathBuf,
    family: u8,
    array: usize,
    level: usize,
    rec_len: usize,
    buf: Vec<u8>,
    chunk_index: u64,
    count: u64,
    first_id: u64,
    last_id: u64,
    parent: Option<Box<LevelWriter>>,
}

impl LevelWriter {
    /// Create a temp file for `(seg_id, array, level)`.
    fn new(
        dir: &Path,
        seg_id: u128,
        family: u8,
        array: usize,
        level: usize,
        rec_len: usize,
    ) -> io::Result<LevelWriter> {
        let final_path = seg_file(dir, seg_id, array, level);
        let tmp_path = final_path.with_extension("tmp");
        let file = fs::File::create(&tmp_path)?;
        return Ok(LevelWriter {
            file,
            tmp_path,
            final_path,
            dir: dir.to_path_buf(),
            family,
            array,
            level,
            rec_len,
            buf: Vec::with_capacity(CHUNK),
            chunk_index: 0,
            count: 0,
            first_id: 0,
            last_id: u64::MAX,
            parent: None,
        });
    }

    /// Append one sorted record,
    /// emitting an index entry when a new chunk begins.
    fn push(
        &mut self,
        record: &[u8],
        seg_id: u128,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
    ) -> io::Result<()> {
        if self.buf.is_empty() {
            let current_id = rec_id(record);
            if self.chunk_index == 0 {
                self.first_id = current_id;
            } else {
                if self.parent.is_none() {
                    let mut up = Box::new(LevelWriter::new(
                        &self.dir,
                        seg_id,
                        self.family,
                        self.array,
                        self.level + 1,
                        ENTRY_LEN,
                    )?);
                    let mut first_entry: [u8; ENTRY_LEN] = [0_u8; ENTRY_LEN];
                    first_entry[..8].copy_from_slice(&self.first_id.to_be_bytes());
                    first_entry[8] = 0;
                    up.push(&first_entry, seg_id, cipher, stats)?;
                    self.parent = Some(up);
                }
                let mut next_entry: [u8; ENTRY_LEN] = [0_u8; ENTRY_LEN];
                next_entry[..8].copy_from_slice(&current_id.to_be_bytes());
                next_entry[8] = u8::from(current_id == self.last_id);
                if let Some(up) = self.parent.as_mut() {
                    up.push(&next_entry, seg_id, cipher, stats)?;
                }
            }
        }
        self.last_id = rec_id(record);
        self.buf.extend_from_slice(record);
        self.count += 1;
        if self.buf.len() == records_per_chunk(self.rec_len) * self.rec_len {
            self.flush(cipher, stats)?;
        }
        return Ok(());
    }

    /// Seal and write the buffered chunk.
    fn flush(
        &mut self,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
    ) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let nonce_bytes = chunk_nonce(self.family, self.array, self.level, self.chunk_index);
        let nonce = Nonce::from(nonce_bytes);
        let tag = cipher
            .encrypt_inout_detached(&nonce, b"", InOutBuf::from(self.buf.as_mut_slice()))
            .map_err(|_| {
                return io::Error::other("AES-256-GCM encryption failed");
            })?;
        self.file.write_all(&self.buf)?;
        self.file.write_all(tag.as_slice())?;
        stats.written_bytes += self.buf.len() as u64 + 16;
        self.chunk_index += 1;
        self.buf.clear();
        return Ok(());
    }

    /// Flush,
    /// optionally fsync,
    /// and return per-level record counts and `(tmp, final)` rename pairs.
    fn finish(
        mut self,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
        sync: bool,
    ) -> io::Result<(Vec<u64>, Vec<(PathBuf, PathBuf)>)> {
        self.flush(cipher, stats)?;
        if sync {
            self.file.sync_all()?;
            stats.fsyncs += 1;
        }
        let mut counts: Vec<u64> = vec![self.count];
        let mut names: Vec<(PathBuf, PathBuf)> = vec![(self.tmp_path, self.final_path)];
        if let Some(parent_writer) = self.parent.take() {
            let (parent_counts, parent_names) = parent_writer.finish(cipher, stats, sync)?;
            counts.extend(parent_counts);
            names.extend(parent_names);
        }
        return Ok((counts, names));
    }
}

/// Immutable segmented encrypted record store with bounded chunk caching.
pub struct Store {
    dir: PathBuf,
    cfg: Config,
    segs: Vec<Seg>,
    cache: HashMap<ChunkKey, (Vec<u8>, u64)>,
    order: BTreeSet<(bool, u64, ChunkKey)>,
    held: usize,
    tick: u64,
    last_hit: Vec<Option<u128>>,
    seq: u64,
    /// Cumulative I/O counters for diagnostics and tests.
    pub stats: IoStats,
}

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

    /// Insert one decrypted chunk into the bounded LRU cache (evicting data chunks before index chunks).
    fn insert_cached_chunk(
        &mut self,
        key: ChunkKey,
        body: Vec<u8>,
    ) {
        let cost = body.len() + SLOT_OVERHEAD;
        while self.held + cost > self.cfg.cache_bytes && !self.cache.is_empty() {
            let Some((_, _, old_key)) = self.order.pop_first() else {
                break;
            };
            if let Some((old_data, _)) = self.cache.remove(&old_key) {
                self.held -= old_data.len() + SLOT_OVERHEAD;
            }
        }
        self.tick += 1;
        self.held += cost;
        self.cache.insert(key, (body, self.tick));
        self.order.insert((key.2 > 0, self.tick, key));
    }

    /// Read every chunk of `arrays` into cache in one positioned sequential read per file.
    /// Uses `read_exact_at` from offset 0 so repeated calls after eviction never read from EOF.
    pub fn preload(
        &mut self,
        arrays: &[usize],
    ) -> io::Result<bool> {
        if self.loaded_bytes(arrays) > self.cfg.cache_bytes {
            return Ok(false);
        }
        for seg_index in 0..self.segs.len() {
            let seg_id = self.segs[seg_index].id;
            let levels = self.segs[seg_index].levels.clone();
            for (arr_idx, arr_levels) in levels.iter().enumerate() {
                if !arrays.contains(&arr_idx) {
                    continue;
                }
                for (lvl_idx, count) in arr_levels.iter().enumerate() {
                    if *count == 0 {
                        continue;
                    }
                    let rec_len = if lvl_idx == 0 {
                        self.cfg.rec_lens[arr_idx]
                    } else {
                        ENTRY_LEN
                    };
                    let per_chunk = records_per_chunk(rec_len);
                    let chunk_count = count.div_ceil(per_chunk as u64);
                    let step = per_chunk * rec_len + 16;
                    let last_plain = chunk_plain_len(*count, rec_len, chunk_count - 1);
                    let total_file_bytes = (chunk_count as usize - 1) * step + last_plain + 16;
                    let mut all: Vec<u8> = vec![0_u8; total_file_bytes];
                    read_exact_at(&self.segs[seg_index].files[arr_idx][lvl_idx], &mut all, 0)?;
                    self.stats.read_calls += 1;
                    self.stats.read_bytes += all.len() as u64;
                    self.stats.seeks += 1;
                    for chunk_idx in 0..chunk_count {
                        let key: ChunkKey = (seg_id, arr_idx as u8, lvl_idx as u8, chunk_idx);
                        if self.cache.contains_key(&key) {
                            continue;
                        }
                        let plain_len = chunk_plain_len(*count, rec_len, chunk_idx);
                        let start = (chunk_idx as usize) * step;
                        let mut chunk_buf: Vec<u8> = all[start..start + plain_len + 16].to_vec();
                        decrypt_chunk_in_place(
                            &self.segs[seg_index].cipher,
                            chunk_nonce(self.cfg.family, arr_idx, lvl_idx, chunk_idx),
                            &mut chunk_buf,
                            plain_len,
                        )?;
                        self.insert_cached_chunk(key, chunk_buf);
                    }
                }
            }
        }
        return Ok(true);
    }

    /// Prefetch all records of `array` whose IDs lie in `lo..hi` into the chunk cache.
    /// Orders segments strictly largest-first so a tiny recently-hit segment never starves a page read.
    /// Returns `true` when the largest segment's span exceeded `max_bytes` so callers can narrow to folders.
    pub fn prefetch_range(
        &mut self,
        array: usize,
        lo: u64,
        hi: u64,
        max_bytes: usize,
    ) -> io::Result<bool> {
        let rec_len = self.cfg.rec_lens[array];
        let step = (records_per_chunk(rec_len) * rec_len + 16) as u64;
        let mut order: Vec<usize> = (0..self.segs.len()).collect();
        order.sort_by_key(|seg_idx| {
            return std::cmp::Reverse(self.segs[*seg_idx].levels[array][0]);
        });
        if let Some(big) = order.first().copied()
            && let (Some(start_chunk), Some(end_chunk)) = (
                self.chunk_at(big, array, lo)?,
                self.chunk_at(big, array, hi - 1)?,
            )
            && (end_chunk - start_chunk + 1) * step > max_bytes as u64
        {
            return Ok(true);
        }
        for seg_index in order {
            let (Some(start_chunk), Some(end_chunk)) = (
                self.chunk_at(seg_index, array, lo)?,
                self.chunk_at(seg_index, array, hi - 1)?,
            ) else {
                continue;
            };
            if (end_chunk - start_chunk + 1) * step > max_bytes as u64 {
                continue;
            }
            let count = self.segs[seg_index].levels[array][0];
            let seg_id = self.segs[seg_index].id;
            let todo: Vec<u64> = (start_chunk..=end_chunk)
                .filter(|chunk_idx| {
                    return !self.cache.contains_key(&(seg_id, array as u8, 0, *chunk_idx));
                })
                .collect();
            if let (Some(first), Some(last)) = (todo.first().copied(), todo.last().copied()) {
                let off = first * step;
                let end = last * step + chunk_plain_len(count, rec_len, last) as u64 + 16;
                let mut span_buf: Vec<u8> = vec![0_u8; (end - off) as usize];
                read_exact_at(&self.segs[seg_index].files[array][0], &mut span_buf, off)?;
                self.stats.read_calls += 1;
                self.stats.read_bytes += span_buf.len() as u64;
                if self.stats.last_end.get(&(seg_id, array as u8, 0)) != Some(&off) {
                    self.stats.seeks += 1;
                }
                self.stats.last_end.insert((seg_id, array as u8, 0), end);
                for chunk_idx in first..=last {
                    let key: ChunkKey = (seg_id, array as u8, 0, chunk_idx);
                    if self.cache.contains_key(&key) {
                        continue;
                    }
                    let plain_len = chunk_plain_len(count, rec_len, chunk_idx);
                    let start = ((chunk_idx - first) * step) as usize;
                    let mut chunk_buf: Vec<u8> = span_buf[start..start + plain_len + 16].to_vec();
                    decrypt_chunk_in_place(
                        &self.segs[seg_index].cipher,
                        chunk_nonce(self.cfg.family, array, 0, chunk_idx),
                        &mut chunk_buf,
                        plain_len,
                    )?;
                    self.insert_cached_chunk(key, chunk_buf);
                }
            }
            let mut held_any = false;
            for chunk_idx in start_chunk..=end_chunk {
                if let Some((data, _)) = self.cache.get(&(seg_id, array as u8, 0, chunk_idx))
                    && data.chunks(rec_len).any(|raw| {
                        let id = rec_id(raw);
                        return id >= lo && id < hi;
                    })
                {
                    held_any = true;
                    break;
                }
            }
            if held_any {
                self.last_hit[array] = Some(seg_id);
                break;
            }
        }
        return Ok(false);
    }

    /// Locate the data chunk starting at or below `id` in `seg_index`.
    fn chunk_at(
        &mut self,
        seg_index: usize,
        array: usize,
        id: u64,
    ) -> io::Result<Option<u64>> {
        if self.segs[seg_index].levels[array][0] == 0 {
            return Ok(None);
        }
        let top = self.segs[seg_index].levels[array].len() - 1;
        let mut chunk_idx: u64 = 0;
        for level in (1..=top).rev() {
            let key = self.load_chunk(seg_index, array, level, chunk_idx)?;
            let data = &self.cache[&key].0;
            let entry_count = data.len() / ENTRY_LEN;
            let mut lo: usize = 0;
            let mut hi: usize = entry_count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if rec_id(&data[mid * ENTRY_LEN..]) <= id {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            chunk_idx = chunk_idx * records_per_chunk(ENTRY_LEN) as u64 + lo.saturating_sub(1) as u64;
        }
        return Ok(Some(chunk_idx));
    }

    /// Fetch one chunk through the LRU cache,
    /// reading and decrypting on a miss.
    fn load_chunk(
        &mut self,
        seg_index: usize,
        array: usize,
        level: usize,
        chunk_idx: u64,
    ) -> io::Result<ChunkKey> {
        let seg_id = self.segs[seg_index].id;
        let key: ChunkKey = (seg_id, array as u8, level as u8, chunk_idx);
        self.tick += 1;
        if let Some(entry) = self.cache.get_mut(&key) {
            self.order.remove(&(level > 0, entry.1, key));
            entry.1 = self.tick;
            self.order.insert((level > 0, self.tick, key));
            return Ok(key);
        }
        let rec_len = if level == 0 {
            self.cfg.rec_lens[array]
        } else {
            ENTRY_LEN
        };
        let plain_len = chunk_plain_len(self.segs[seg_index].levels[array][level], rec_len, chunk_idx);
        let step = (records_per_chunk(rec_len) * rec_len + 16) as u64;
        let off = chunk_idx * step;
        let mut buf: Vec<u8> = vec![0_u8; plain_len + 16];
        read_exact_at(&self.segs[seg_index].files[array][level], &mut buf, off)?;
        self.stats.read_calls += 1;
        self.stats.read_bytes += buf.len() as u64;
        if self.stats.last_end.get(&(seg_id, array as u8, level as u8)) != Some(&off) {
            self.stats.seeks += 1;
        }
        self.stats.last_end.insert((seg_id, array as u8, level as u8), off + buf.len() as u64);
        decrypt_chunk_in_place(
            &self.segs[seg_index].cipher,
            chunk_nonce(self.cfg.family, array, level, chunk_idx),
            &mut buf,
            plain_len,
        )?;
        buf.shrink_to_fit();
        self.insert_cached_chunk(key, buf);
        return Ok(key);
    }

    /// Look up every record sharing `id` across all segments.
    pub fn get(
        &mut self,
        array: usize,
        id: u64,
        out: &mut Vec<Vec<u8>>,
    ) -> io::Result<()> {
        return self.get_until(array, id, out, &mut |_| return false);
    }

    /// Look up records sharing `id`,
    /// probing `last_hit` then largest segments,
    /// stopping once `done` is true.
    pub fn get_until(
        &mut self,
        array: usize,
        id: u64,
        out: &mut Vec<Vec<u8>>,
        done: &mut dyn FnMut(&[Vec<u8>]) -> bool,
    ) -> io::Result<()> {
        loop {
            match self.get_inner(array, id, out, done) {
                Err(Broken(seg_index)) => self.drop_segment(seg_index)?,
                Ok(result) => return result,
            }
        }
    }

    /// Permanently drop a corrupt segment from the manifest and delete its files.
    fn drop_segment(
        &mut self,
        seg_index: usize,
    ) -> io::Result<()> {
        let seg = self.segs.remove(seg_index);
        self.drop_cache();
        self.write_manifest(false)?;
        for (arr_idx, arr_levels) in seg.levels.iter().enumerate() {
            for lvl_idx in 0..arr_levels.len() {
                let _ = fs::remove_file(seg_file(&self.dir, seg.id, arr_idx, lvl_idx));
            }
        }
        return Ok(());
    }

    /// Inner segment scan for `get_until`,
    /// surfacing GCM authentication failures as `Broken`.
    fn get_inner(
        &mut self,
        array: usize,
        id: u64,
        out: &mut Vec<Vec<u8>>,
        done: &mut dyn FnMut(&[Vec<u8>]) -> bool,
    ) -> Result<io::Result<()>, Broken> {
        out.clear();
        let rec_len = self.cfg.rec_lens[array];
        let hint = self.last_hit[array];
        let mut order: Vec<usize> = (0..self.segs.len()).collect();
        order.sort_by_key(|seg_idx| {
            let seg = &self.segs[*seg_idx];
            return (Some(seg.id) != hint, std::cmp::Reverse(seg.levels[array][0]));
        });
        for seg_index in order {
            let found_before = out.len();
            if self.segs[seg_index].levels[array][0] == 0 {
                continue;
            }
            let top = self.segs[seg_index].levels[array].len() - 1;
            let mut strict = false;
            let mut chunk_idx: u64;
            loop {
                chunk_idx = 0;
                let mut restart = false;
                for level in (1..=top).rev() {
                    let key = match self.load_chunk(seg_index, array, level, chunk_idx) {
                        Ok(k) => k,
                        Err(error) => return wrap_broken(error, seg_index),
                    };
                    let data = &self.cache[&key].0;
                    let entry_count = data.len() / ENTRY_LEN;
                    let mut lo: usize = 0;
                    let mut hi: usize = entry_count;
                    while lo < hi {
                        let mid = (lo + hi) / 2;
                        let entry_id = rec_id(&data[mid * ENTRY_LEN..]);
                        if entry_id < id || (!strict && entry_id == id) {
                            lo = mid + 1;
                        } else {
                            hi = mid;
                        }
                    }
                    let pos = lo.saturating_sub(1);
                    if !strict
                        && level == 1
                        && rec_id(&data[pos * ENTRY_LEN..]) == id
                        && data[pos * ENTRY_LEN + 8] == 1
                    {
                        restart = true;
                    }
                    chunk_idx = chunk_idx * records_per_chunk(ENTRY_LEN) as u64 + pos as u64;
                }
                if restart && !strict {
                    strict = true;
                    continue;
                }
                break;
            }
            let chunk_count = self.segs[seg_index].levels[array][0]
                .div_ceil(records_per_chunk(rec_len) as u64);
            loop {
                let key = match self.load_chunk(seg_index, array, 0, chunk_idx) {
                    Ok(k) => k,
                    Err(error) => return wrap_broken(error, seg_index),
                };
                let data = &self.cache[&key].0;
                let row_count = data.len() / rec_len;
                let mut lo: usize = 0;
                let mut hi: usize = row_count;
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    if rec_id(&data[mid * rec_len..]) < id {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                let mut idx = lo;
                while idx < row_count && rec_id(&data[idx * rec_len..]) == id {
                    out.push(data[idx * rec_len..(idx + 1) * rec_len].to_vec());
                    idx += 1;
                }
                if idx == row_count && (idx > lo || strict) && chunk_idx + 1 < chunk_count {
                    let next_key = match self.load_chunk(seg_index, array, 0, chunk_idx + 1) {
                        Ok(k) => k,
                        Err(error) => return wrap_broken(error, seg_index),
                    };
                    if rec_id(&self.cache[&next_key].0[..8]) == id {
                        chunk_idx += 1;
                        continue;
                    }
                }
                break;
            }
            if out.len() > found_before && done(out) {
                self.last_hit[array] = Some(self.segs[seg_index].id);
                break;
            }
        }
        return Ok(Ok(()));
    }

    /// Look up many `(id, tag)` pairs,
    /// sorting in memory or spilling into bucket files under budget.
    pub fn batch_until(
        &mut self,
        array: usize,
        items: &mut dyn Iterator<Item = (u64, u64)>,
        done: &mut dyn FnMut(u64, &[Vec<u8>]) -> bool,
        on_result: &mut dyn FnMut(u64, &[Vec<u8>]),
    ) -> io::Result<()> {
        let budget = self.cfg.transient_bytes.max(64 * 1024);
        let limit = budget / 16;
        let mut pairs: Vec<(u64, u64)> = Vec::with_capacity(limit.min(1 << 16));
        while pairs.len() < limit {
            match items.next() {
                Some(item) => pairs.push(item),
                None => break,
            }
        }
        if pairs.len() < limit {
            pairs.sort_unstable();
            let mut none_carried: Option<Vec<Cursor>> = None;
            return self.lookup_sorted(
                array,
                &pairs,
                0,
                1_u128 << 64,
                &mut none_carried,
                done,
                on_result,
            );
        }
        let tmp_dir = self.dir.join("buckets");
        fs::create_dir_all(&tmp_dir)?;
        let fan = ((budget / 2) / 1024).clamp(2, 256);
        let mut serial: u64 = 0;
        let mut stack: Vec<(PathBuf, u128, u128, u64)> = Vec::new();
        let mut cursors: Option<Vec<Cursor>> = None;
        let head = std::mem::take(&mut pairs);
        let mut src = head.into_iter().chain(std::iter::from_fn(|| return items.next()));
        let first_parts = self.split_buckets(&tmp_dir, &mut serial, &mut src, 0, 1_u128 << 64, fan)?;
        for part in first_parts.into_iter().rev() {
            stack.push(part);
        }
        while let Some((path, lo, hi, count)) = stack.pop() {
            if (count as usize) * 16 <= budget {
                let mut raw: Vec<u8> = Vec::with_capacity((count as usize) * 16);
                fs::File::open(&path)?.read_to_end(&mut raw)?;
                self.stats.temp_bytes += raw.len() as u64;
                fs::remove_file(&path)?;
                let (pair_chunks, _) = raw.as_chunks::<16>();
                let mut bucket_pairs: Vec<(u64, u64)> = pair_chunks
                    .iter()
                    .map(|slice| {
                        let id = u64::from_le_bytes([
                            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6],
                            slice[7],
                        ]);
                        let tag = u64::from_le_bytes([
                            slice[8], slice[9], slice[10], slice[11], slice[12], slice[13],
                            slice[14], slice[15],
                        ]);
                        return (id, tag);
                    })
                    .collect();
                drop(raw);
                bucket_pairs.sort_unstable();
                self.lookup_sorted(array, &bucket_pairs, lo, hi, &mut cursors, done, on_result)?;
            } else {
                let mut reader = io::BufReader::with_capacity(4096, fs::File::open(&path)?);
                let mut iter = std::iter::from_fn(|| {
                    let mut buf: [u8; 16] = [0_u8; 16];
                    reader.read_exact(&mut buf).ok()?;
                    let id = u64::from_le_bytes([
                        buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
                    ]);
                    let tag = u64::from_le_bytes([
                        buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15],
                    ]);
                    return Some((id, tag));
                });
                let sub_parts = self.split_buckets(&tmp_dir, &mut serial, &mut iter, lo, hi, fan)?;
                self.stats.temp_bytes += count * 16;
                fs::remove_file(&path)?;
                for part in sub_parts.into_iter().rev() {
                    stack.push(part);
                }
            }
        }
        fs::remove_dir(&tmp_dir)?;
        return Ok(());
    }

    /// Look up sorted `(id, tag)` pairs either via point lookups or a carried forward pass.
    #[allow(clippy::too_many_arguments)]
    fn lookup_sorted(
        &mut self,
        array: usize,
        pairs: &[(u64, u64)],
        lo: u128,
        hi: u128,
        carried: &mut Option<Vec<Cursor>>,
        done: &mut dyn FnMut(u64, &[Vec<u8>]) -> bool,
        on_result: &mut dyn FnMut(u64, &[Vec<u8>]),
    ) -> io::Result<()> {
        if pairs.is_empty() {
            return Ok(());
        }
        let rec_len = self.cfg.rec_lens[array];
        let mut total_chunks: u64 = 0;
        for seg in &self.segs {
            total_chunks += seg.levels[array][0].div_ceil(records_per_chunk(rec_len) as u64);
        }
        let in_range = ((total_chunks as u128 * (hi - lo)) >> 64) as u64 + self.segs.len() as u64;
        let mut out: Vec<Vec<u8>> = Vec::new();
        if carried.is_none() && (pairs.len() as u64) * 3 < in_range {
            for (id, tag) in pairs {
                let tag_copy = *tag;
                self.get_until(array, *id, &mut out, &mut |recs| return done(tag_copy, recs))?;
                on_result(tag_copy, &out);
            }
            return Ok(());
        }
        let mut cursors: Vec<Cursor> = match carried.take() {
            Some(existing) => existing,
            None => {
                let mut order: Vec<usize> = (0..self.segs.len())
                    .filter(|idx| return self.segs[*idx].levels[array][0] > 0)
                    .collect();
                order.sort_by_key(|idx| return std::cmp::Reverse(self.segs[*idx].levels[array][0]));
                let mut built: Vec<Cursor> = Vec::with_capacity(order.len());
                for seg_index in order {
                    let start = match self.first_chunk_below(seg_index, array, pairs[0].0) {
                        Ok(chunk_idx) => chunk_idx,
                        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                            built.push(Cursor {
                                seg_index,
                                chunk_index: 0,
                                chunk_count: 0,
                                buf: Vec::new(),
                                pos: 0,
                                loaded: false,
                                dead: true,
                            });
                            continue;
                        }
                        Err(error) => return Err(error),
                    };
                    let chunk_count = self.segs[seg_index].levels[array][0]
                        .div_ceil(records_per_chunk(rec_len) as u64);
                    built.push(Cursor {
                        seg_index,
                        chunk_index: start,
                        chunk_count,
                        buf: Vec::new(),
                        pos: 0,
                        loaded: false,
                        dead: false,
                    });
                }
                built
            }
        };
        let mut pair_idx: usize = 0;
        while pair_idx < pairs.len() {
            let current_id = pairs[pair_idx].0;
            out.clear();
            for cursor in &mut cursors {
                if cursor.dead {
                    continue;
                }
                loop {
                    if !cursor.loaded {
                        if cursor.chunk_index >= cursor.chunk_count {
                            break;
                        }
                        match self.read_data_chunk(cursor.seg_index, array, cursor.chunk_index) {
                            Ok(bytes) => {
                                cursor.buf = bytes;
                                cursor.pos = 0;
                                cursor.loaded = true;
                            }
                            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                                cursor.dead = true;
                                break;
                            }
                            Err(error) => return Err(error),
                        }
                    }
                    let row_count = cursor.buf.len() / rec_len;
                    while cursor.pos < row_count && rec_id(&cursor.buf[cursor.pos * rec_len..]) < current_id {
                        cursor.pos += 1;
                    }
                    if cursor.pos == row_count {
                        cursor.chunk_index += 1;
                        cursor.loaded = false;
                        continue;
                    }
                    let mut scan = cursor.pos;
                    while scan < row_count && rec_id(&cursor.buf[scan * rec_len..]) == current_id {
                        out.push(cursor.buf[scan * rec_len..(scan + 1) * rec_len].to_vec());
                        scan += 1;
                    }
                    if scan == row_count && scan > cursor.pos {
                        cursor.chunk_index += 1;
                        cursor.loaded = false;
                        cursor.pos = 0;
                        continue;
                    }
                    break;
                }
            }
            while pair_idx < pairs.len() && pairs[pair_idx].0 == current_id {
                on_result(pairs[pair_idx].1, &out);
                pair_idx += 1;
            }
        }
        let dead_ids: Vec<u128> = cursors
            .iter()
            .filter(|cursor| return cursor.dead)
            .map(|cursor| return self.segs[cursor.seg_index].id)
            .collect();
        if dead_ids.is_empty() {
            *carried = Some(cursors);
            return Ok(());
        }
        for dead_id in dead_ids {
            if let Some(pos) = self.segs.iter().position(|seg| return seg.id == dead_id) {
                self.drop_segment(pos)?;
            }
        }
        return Ok(());
    }

    /// Find the last data chunk starting strictly below `id` (or chunk 0).
    fn first_chunk_below(
        &mut self,
        seg_index: usize,
        array: usize,
        id: u64,
    ) -> io::Result<u64> {
        let top = self.segs[seg_index].levels[array].len() - 1;
        let mut chunk_idx: u64 = 0;
        for level in (1..=top).rev() {
            let key = self.load_chunk(seg_index, array, level, chunk_idx)?;
            let data = &self.cache[&key].0;
            let entry_count = data.len() / ENTRY_LEN;
            let mut lo: usize = 0;
            let mut hi: usize = entry_count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if rec_id(&data[mid * ENTRY_LEN..]) < id {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            chunk_idx = chunk_idx * records_per_chunk(ENTRY_LEN) as u64 + lo.saturating_sub(1) as u64;
        }
        return Ok(chunk_idx);
    }

    /// Read and decrypt one data chunk without inserting it into the LRU cache.
    fn read_data_chunk(
        &mut self,
        seg_index: usize,
        array: usize,
        chunk_idx: u64,
    ) -> io::Result<Vec<u8>> {
        let seg_id = self.segs[seg_index].id;
        if let Some((cached, _)) = self.cache.get(&(seg_id, array as u8, 0, chunk_idx)) {
            return Ok(cached.clone());
        }
        let rec_len = self.cfg.rec_lens[array];
        let plain_len = chunk_plain_len(self.segs[seg_index].levels[array][0], rec_len, chunk_idx);
        let step = (records_per_chunk(rec_len) * rec_len + 16) as u64;
        let off = chunk_idx * step;
        let mut buf: Vec<u8> = vec![0_u8; plain_len + 16];
        read_exact_at(&self.segs[seg_index].files[array][0], &mut buf, off)?;
        self.stats.read_calls += 1;
        self.stats.read_bytes += buf.len() as u64;
        if self.stats.last_end.get(&(seg_id, array as u8, 0)) != Some(&off) {
            self.stats.seeks += 1;
        }
        self.stats.last_end.insert((seg_id, array as u8, 0), off + buf.len() as u64);
        decrypt_chunk_in_place(
            &self.segs[seg_index].cipher,
            chunk_nonce(self.cfg.family, array, 0, chunk_idx),
            &mut buf,
            plain_len,
        )?;
        return Ok(buf);
    }

    /// Partition `(id, tag)` pairs into `fan` ID-range bucket files on disk.
    fn split_buckets(
        &mut self,
        tmp_dir: &Path,
        serial: &mut u64,
        src: &mut dyn Iterator<Item = (u64, u64)>,
        lo: u128,
        hi: u128,
        fan: usize,
    ) -> io::Result<Vec<(PathBuf, u128, u128, u64)>> {
        let width = hi - lo;
        let mut outs: Vec<(PathBuf, fs::File, Vec<u8>, u64)> = Vec::with_capacity(fan);
        for _ in 0..fan {
            *serial += 1;
            let path = tmp_dir.join(format!("b{serial}"));
            let file = fs::File::create(&path)?;
            outs.push((path, file, Vec::with_capacity(1024), 0));
        }
        for (id, tag) in src {
            let bucket_idx = (((u128::from(id) - lo) * fan as u128) / width) as usize;
            let bucket = &mut outs[bucket_idx];
            bucket.2.extend_from_slice(&id.to_le_bytes());
            bucket.2.extend_from_slice(&tag.to_le_bytes());
            bucket.3 += 1;
            if bucket.2.len() >= 1024 {
                bucket.1.write_all(&bucket.2)?;
                self.stats.temp_bytes += bucket.2.len() as u64;
                bucket.2.clear();
            }
        }
        let mut result: Vec<(PathBuf, u128, u128, u64)> = Vec::with_capacity(fan);
        for (idx, (path, mut file, buf, count)) in outs.into_iter().enumerate() {
            file.write_all(&buf)?;
            self.stats.temp_bytes += buf.len() as u64;
            let sub_lo = lo + (width * idx as u128) / fan as u128;
            let sub_hi = lo + (width * (idx as u128 + 1)) / fan as u128;
            result.push((path, sub_lo, sub_hi, count));
        }
        return Ok(result);
    }

    /// Write the alternating `manifest-a` / `manifest-b` file with XXH3-64 check line.
    fn write_manifest(
        &mut self,
        sync: bool,
    ) -> io::Result<()> {
        self.seq += 1;
        let mut body = format!("{MANIFEST_HEAD} {}\n", self.seq);
        for seg in &self.segs {
            body.push_str(&hex(&seg.id.to_be_bytes()));
            for arr_levels in &seg.levels {
                body.push(' ');
                let counts: Vec<String> = arr_levels
                    .iter()
                    .map(|val| return val.to_string())
                    .collect();
                body.push_str(&counts.join(","));
            }
            body.push('\n');
        }
        let checksum = XxHash3_64::oneshot(body.as_bytes());
        body.push_str(&format!("check {checksum:016x}\n"));
        let name = if self.seq.is_multiple_of(2) {
            "manifest-a"
        } else {
            "manifest-b"
        };
        let tmp_path = self.dir.join(format!("{name}.tmp"));
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(body.as_bytes())?;
        self.stats.written_bytes += body.len() as u64;
        if sync {
            file.sync_all()?;
            self.stats.fsyncs += 1;
        }
        fs::rename(&tmp_path, self.dir.join(name))?;
        if sync {
            sync_dir(&self.dir)?;
            self.stats.fsyncs += 1;
        }
        return Ok(());
    }

    /// Write one new segment from raw per-array record byte slices.
    fn write_segment(
        &mut self,
        arrays: &[Vec<u8>],
        sync: bool,
    ) -> io::Result<Seg> {
        let seg_id = new_seg_id()?;
        let cipher = build_seg_cipher(&self.cfg.key, seg_id);
        let mut levels: Vec<Vec<u64>> = Vec::with_capacity(arrays.len());
        let mut renames: Vec<(PathBuf, PathBuf)> = Vec::new();
        for (arr_idx, bytes) in arrays.iter().enumerate() {
            let rec_len = self.cfg.rec_lens[arr_idx];
            let count = bytes.len() / rec_len;
            let mut order: Vec<u32> = (0..count as u32).collect();
            order.sort_unstable_by_key(|idx| {
                let start = (*idx as usize) * rec_len;
                return rec_id(&bytes[start..]);
            });
            let mut writer = LevelWriter::new(&self.dir, seg_id, self.cfg.family, arr_idx, 0, rec_len)?;
            for idx in order {
                let start = (idx as usize) * rec_len;
                writer.push(&bytes[start..start + rec_len], seg_id, &cipher, &mut self.stats)?;
            }
            let (arr_counts, arr_renames) = writer.finish(&cipher, &mut self.stats, sync)?;
            levels.push(arr_counts);
            renames.extend(arr_renames);
        }
        for (tmp_path, final_path) in renames {
            fs::rename(tmp_path, final_path)?;
        }
        let mut files: Vec<Vec<fs::File>> = Vec::with_capacity(levels.len());
        for (arr_idx, arr_levels) in levels.iter().enumerate() {
            let mut arr_files: Vec<fs::File> = Vec::with_capacity(arr_levels.len());
            for lvl_idx in 0..arr_levels.len() {
                arr_files.push(fs::File::open(seg_file(&self.dir, seg_id, arr_idx, lvl_idx))?);
            }
            files.push(arr_files);
        }
        return Ok(Seg {
            id: seg_id,
            cipher,
            levels,
            files,
        });
    }

    /// Save unsaved records as a new segment and merge any tier that reaches `fan_in` segments.
    pub fn save(
        &mut self,
        arrays: &[Vec<u8>],
    ) -> io::Result<()> {
        if arrays.iter().all(|arr| return arr.is_empty()) {
            return Ok(());
        }
        let seg = self.write_segment(arrays, false)?;
        self.segs.push(seg);
        self.write_manifest(false)?;
        while self.cfg.merge {
            let fan = self.cfg.fan_in;
            let mut by_tier: HashMap<u32, Vec<usize>> = HashMap::new();
            for (seg_idx, seg_ref) in self.segs.iter().enumerate() {
                let mut total_rows: u64 = 0;
                for lvl in &seg_ref.levels {
                    total_rows += lvl[0];
                }
                let tier = (total_rows.max(1) as f64).log(fan as f64).floor() as u32;
                by_tier.entry(tier).or_default().push(seg_idx);
            }
            let target = by_tier
                .into_iter()
                .filter(|(_, indices)| return indices.len() >= fan)
                .min_by_key(|(tier, _)| return *tier);
            let Some((_, indices)) = target else {
                break;
            };
            self.merge(&indices[..fan])?;
        }
        return Ok(());
    }

    /// Replace all existing segments with a single synced segment (used by lock rebuilds).
    pub fn replace_all(
        &mut self,
        arrays: &[Vec<u8>],
    ) -> io::Result<()> {
        let seg = self.write_segment(arrays, true)?;
        let old: Vec<(u128, Vec<Vec<u64>>)> = self
            .segs
            .iter()
            .map(|existing| return (existing.id, existing.levels.clone()))
            .collect();
        self.segs = vec![seg];
        self.write_manifest(true)?;
        self.drop_cache();
        for (old_id, old_levels) in old {
            for (arr_idx, arr_levels) in old_levels.iter().enumerate() {
                for lvl_idx in 0..arr_levels.len() {
                    let _ = fs::remove_file(seg_file(&self.dir, old_id, arr_idx, lvl_idx));
                }
            }
        }
        return Ok(());
    }

    /// Streaming k-way merge over the chosen segment indices.
    fn merge(
        &mut self,
        which: &[usize],
    ) -> io::Result<()> {
        self.drop_cache();
        let new_id = new_seg_id()?;
        let new_cipher = build_seg_cipher(&self.cfg.key, new_id);
        let mut levels: Vec<Vec<u64>> = Vec::with_capacity(self.cfg.rec_lens.len());
        let mut renames: Vec<(PathBuf, PathBuf)> = Vec::new();
        for arr_idx in 0..self.cfg.rec_lens.len() {
            let rec_len = self.cfg.rec_lens[arr_idx];
            struct MergeInput {
                seg_index: usize,
                chunk_index: u64,
                chunk_count: u64,
                buf: Vec<u8>,
                pos: usize,
            }
            let mut inputs: Vec<MergeInput> = which
                .iter()
                .map(|seg_idx| {
                    let chunk_count = self.segs[*seg_idx].levels[arr_idx][0]
                        .div_ceil(records_per_chunk(rec_len) as u64);
                    return MergeInput {
                        seg_index: *seg_idx,
                        chunk_index: 0,
                        chunk_count,
                        buf: Vec::with_capacity(CHUNK + 16),
                        pos: 0,
                    };
                })
                .collect();
            let mut live: Vec<bool> = vec![false; inputs.len()];
            for idx in 0..inputs.len() {
                let mut buf = std::mem::take(&mut inputs[idx].buf);
                let mut chunk_idx = inputs[idx].chunk_index;
                live[idx] = self.load_next_for_merge(
                    arr_idx,
                    rec_len,
                    inputs[idx].seg_index,
                    &mut chunk_idx,
                    inputs[idx].chunk_count,
                    &mut buf,
                )?;
                inputs[idx].buf = buf;
                inputs[idx].chunk_index = chunk_idx;
                inputs[idx].pos = 0;
            }
            let mut writer = LevelWriter::new(&self.dir, new_id, self.cfg.family, arr_idx, 0, rec_len)?;
            loop {
                let mut best_idx: Option<usize> = None;
                for (idx, inp) in inputs.iter().enumerate() {
                    if !live[idx] {
                        continue;
                    }
                    let id_here = rec_id(&inp.buf[inp.pos..]);
                    let take = match best_idx {
                        None => true,
                        Some(prev) => id_here < rec_id(&inputs[prev].buf[inputs[prev].pos..]),
                    };
                    if take {
                        best_idx = Some(idx);
                    }
                }
                let Some(chosen) = best_idx else {
                    break;
                };
                let start = inputs[chosen].pos;
                let record = inputs[chosen].buf[start..start + rec_len].to_vec();
                writer.push(&record, new_id, &new_cipher, &mut self.stats)?;
                inputs[chosen].pos += rec_len;
                if inputs[chosen].pos == inputs[chosen].buf.len() {
                    let mut buf = std::mem::take(&mut inputs[chosen].buf);
                    let mut chunk_idx = inputs[chosen].chunk_index;
                    live[chosen] = self.load_next_for_merge(
                        arr_idx,
                        rec_len,
                        inputs[chosen].seg_index,
                        &mut chunk_idx,
                        inputs[chosen].chunk_count,
                        &mut buf,
                    )?;
                    inputs[chosen].buf = buf;
                    inputs[chosen].chunk_index = chunk_idx;
                    inputs[chosen].pos = 0;
                }
            }
            let (arr_counts, arr_renames) = writer.finish(&new_cipher, &mut self.stats, true)?;
            levels.push(arr_counts);
            renames.extend(arr_renames);
        }
        for (tmp_path, final_path) in renames {
            fs::rename(tmp_path, final_path)?;
        }
        let mut files: Vec<Vec<fs::File>> = Vec::with_capacity(levels.len());
        for (arr_idx, arr_levels) in levels.iter().enumerate() {
            let mut arr_files: Vec<fs::File> = Vec::with_capacity(arr_levels.len());
            for lvl_idx in 0..arr_levels.len() {
                arr_files.push(fs::File::open(seg_file(&self.dir, new_id, arr_idx, lvl_idx))?);
            }
            files.push(arr_files);
        }
        let old: Vec<(u128, Vec<Vec<u64>>)> = which
            .iter()
            .map(|idx| return (self.segs[*idx].id, self.segs[*idx].levels.clone()))
            .collect();
        let gone: HashSet<u128> = old.iter().map(|entry| return entry.0).collect();
        let mut keep: Vec<Seg> = std::mem::take(&mut self.segs)
            .into_iter()
            .filter(|seg| return !gone.contains(&seg.id))
            .collect();
        keep.push(Seg {
            id: new_id,
            cipher: new_cipher,
            levels,
            files,
        });
        self.segs = keep;
        self.write_manifest(true)?;
        for (old_id, old_levels) in old {
            for (arr_idx, arr_levels) in old_levels.iter().enumerate() {
                for lvl_idx in 0..arr_levels.len() {
                    let _ = fs::remove_file(seg_file(&self.dir, old_id, arr_idx, lvl_idx));
                }
            }
        }
        return Ok(());
    }

    /// Load and decrypt the next chunk of one input segment during a merge.
    fn load_next_for_merge(
        &mut self,
        array: usize,
        rec_len: usize,
        seg_index: usize,
        chunk_idx: &mut u64,
        chunk_count: u64,
        buf: &mut Vec<u8>,
    ) -> io::Result<bool> {
        if *chunk_idx >= chunk_count {
            return Ok(false);
        }
        let seg = &self.segs[seg_index];
        let plain_len = chunk_plain_len(seg.levels[array][0], rec_len, *chunk_idx);
        let step = (records_per_chunk(rec_len) * rec_len + 16) as u64;
        buf.resize(plain_len + 16, 0);
        read_exact_at(&seg.files[array][0], buf, *chunk_idx * step)?;
        self.stats.read_calls += 1;
        self.stats.read_bytes += buf.len() as u64;
        decrypt_chunk_in_place(
            &seg.cipher,
            chunk_nonce(self.cfg.family, array, 0, *chunk_idx),
            buf,
            plain_len,
        )?;
        *chunk_idx += 1;
        return Ok(true);
    }
}

//! Chunk cache insertion,
//! range prefetching and chunk loading for a segment store (behind `service`).

/// Import the positioned read helper.
/// What:
///     `read_exact_at` reads a byte range at a file offset and returns an I/O result.
/// Why:
///     Chunk loads and prefetches read ciphertext at explicit offsets without a file cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readExactAt } from './positioned_io.ts';
/// ```
use super::read_exact_at;
/// Import segment helpers for chunk lengths,
/// crypto and record IDs.
/// What:
///     `chunk_nonce` builds a chunk nonce;
///     `chunk_plain_len` gives a chunk's plaintext length;
///     `decrypt_chunk_in_place` decrypts a chunk;
///     `rec_id` reads an index entry's ID;
///     `records_per_chunk` gives records per chunk.
/// Why:
///     Loading and prefetching derive chunk spans,
/// decrypt chunks and scan record IDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chunkNonce, chunkPlainLen, decryptChunkInPlace, recId, recordsPerChunk } from './segment_format.ts';
/// ```
use super::segment_format::{
    chunk_nonce,
    chunk_plain_len,
    decrypt_chunk_in_place,
    rec_id,
    records_per_chunk,
};
/// Import the store type and cache constants this module extends.
/// What:
///     `Store` owns the cache and segments;
///     `ChunkKey` names a cached chunk;
///     `ENTRY_LEN` sizes index entries;
///     `SLOT_OVERHEAD` is the per-slot cache bookkeeping overhead.
/// Why:
///     These methods insert chunks,
/// prefetch a record range and load one chunk through the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Store, ChunkKey, ENTRY_LEN, SLOT_OVERHEAD } from './cache_store.ts';
/// ```
use super::{
    ChunkKey,
    ENTRY_LEN,
    SLOT_OVERHEAD,
    Store,
};

/// Import the standard I/O result type.
/// What:
///     `io::Result` is the result type carrying an operating-system I/O error.
/// Why:
///     Chunk loads and prefetches return I/O failures unchanged to the cache caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: exceptions carry I/O errors.
/// ```
use std::io;

/// Cache insertion,
/// prefetch and chunk loading for a store.
impl Store {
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
                    return !self
                        .cache
                        .contains_key(&(seg_id, array as u8, 0, *chunk_idx));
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
            chunk_idx =
                chunk_idx * records_per_chunk(ENTRY_LEN) as u64 + lo.saturating_sub(1) as u64;
        }
        return Ok(Some(chunk_idx));
    }

    /// Fetch one chunk through the LRU cache,
    /// reading and decrypting on a miss.
    pub(super) fn load_chunk(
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
        let plain_len = chunk_plain_len(
            self.segs[seg_index].levels[array][level],
            rec_len,
            chunk_idx,
        );
        let step = (records_per_chunk(rec_len) * rec_len + 16) as u64;
        let off = chunk_idx * step;
        let mut buf: Vec<u8> = vec![0_u8; plain_len + 16];
        read_exact_at(&self.segs[seg_index].files[array][level], &mut buf, off)?;
        self.stats.read_calls += 1;
        self.stats.read_bytes += buf.len() as u64;
        if self.stats.last_end.get(&(seg_id, array as u8, level as u8)) != Some(&off) {
            self.stats.seeks += 1;
        }
        self.stats
            .last_end
            .insert((seg_id, array as u8, level as u8), off + buf.len() as u64);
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
}

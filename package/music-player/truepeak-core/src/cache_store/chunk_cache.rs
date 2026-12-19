//! Bounded chunk cache and positioned reads for a segment store (behind `service`).

/// Import the store type and cache constants this module extends.
use super::{
    ChunkKey,
    ENTRY_LEN,
    SLOT_OVERHEAD,
    Store,
};
/// Import segment helpers for chunk lengths and crypto.
use super::segment_format::{
    chunk_nonce,
    chunk_plain_len,
    decrypt_chunk_in_place,
    rec_id,
    records_per_chunk,
};
/// Import the positioned read helper.
use super::read_exact_at;

/// Import the standard I/O result type.
use std::io;

/// Cache eviction and positioned reads for a store.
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

}

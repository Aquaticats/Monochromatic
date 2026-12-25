//! Streaming sorted lookups with bucket spilling for a segment store (behind `service`).

/// Import the positioned read helper.
use super::read_exact_at;
/// Import segment helpers for record ids and chunk crypto.
use super::segment_format::{
    chunk_nonce,
    chunk_plain_len,
    decrypt_chunk_in_place,
    rec_id,
    records_per_chunk,
};
/// Import the store type and cursor type this module extends.
use super::{
    Cursor,
    ENTRY_LEN,
    Store,
};

/// Import filesystem helpers for bucket files.
use std::fs;
/// Import standard I/O types and the write trait.
use std::io::{
    self,
    Write,
};
/// Import path types for bucket files.
use std::path::{
    Path,
    PathBuf,
};

/// Streaming sorted lookups for a store.
impl Store {
    /// Look up sorted `(id, tag)` pairs either via point lookups or a carried forward pass.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lookup_sorted(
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
                self.get_until(array, *id, &mut out, &mut |recs| {
                    return done(tag_copy, recs);
                })?;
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
                    while cursor.pos < row_count
                        && rec_id(&cursor.buf[cursor.pos * rec_len..]) < current_id
                    {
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
            chunk_idx =
                chunk_idx * records_per_chunk(ENTRY_LEN) as u64 + lo.saturating_sub(1) as u64;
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
        self.stats
            .last_end
            .insert((seg_id, array as u8, 0), off + buf.len() as u64);
        decrypt_chunk_in_place(
            &self.segs[seg_index].cipher,
            chunk_nonce(self.cfg.family, array, 0, chunk_idx),
            &mut buf,
            plain_len,
        )?;
        return Ok(buf);
    }

    /// Partition `(id, tag)` pairs into `fan` ID-range bucket files on disk.
    pub(super) fn split_buckets(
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
}

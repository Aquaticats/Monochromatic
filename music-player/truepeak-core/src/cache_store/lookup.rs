//! Point and batched lookups across a segment store's segments (behind `service`).

/// Import segment helpers for record ids and files.
use super::segment_format::{
    rec_id,
    records_per_chunk,
    seg_file,
    wrap_broken,
};
/// Import the store type and lookup cursor types this module extends.
use super::{
    Broken,
    Cursor,
    ENTRY_LEN,
    Store,
};

/// Import filesystem helpers for bucket files.
use std::fs;
/// Import standard I/O types and the read trait.
use std::io::{
    self,
    Read,
};
/// Import the path type for bucket files.
use std::path::PathBuf;

/// Point and batched lookups across a store's segments.
impl Store {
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
    pub(super) fn drop_segment(
        &mut self,
        seg_index: usize,
    ) -> io::Result<()> {
        let seg = self.segs.remove(seg_index);
        // What:     Drop only the corrupted segment's cached chunks.
        // Why:      Other segments' chunks stay held while the gone segment frees its room.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.forgetCachedSegments([seg.id]);
        // ```
        self.forget_cached_segments(&[seg.id]);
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
            return (
                Some(seg.id) != hint,
                std::cmp::Reverse(seg.levels[array][0]),
            );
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
            let chunk_count =
                self.segs[seg_index].levels[array][0].div_ceil(records_per_chunk(rec_len) as u64);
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
        let mut src = head
            .into_iter()
            .chain(std::iter::from_fn(|| return items.next()));
        let first_parts =
            self.split_buckets(&tmp_dir, &mut serial, &mut src, 0, 1_u128 << 64, fan)?;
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
                let sub_parts =
                    self.split_buckets(&tmp_dir, &mut serial, &mut iter, lo, hi, fan)?;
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
}

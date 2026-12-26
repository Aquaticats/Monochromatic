//! Streaming merge of size-tiered segments for a segment store (behind `service`).

/// Import the positioned read helper.
use super::read_exact_at;
/// Import segment naming and chunk helpers.
use super::segment_format::{
    build_seg_cipher,
    chunk_nonce,
    chunk_plain_len,
    decrypt_chunk_in_place,
    new_seg_id,
    rec_id,
    records_per_chunk,
    seg_file,
};
/// Import the streaming level writer.
use super::segment_writer::LevelWriter;
/// Import the store and segment types this module extends.
use super::{
    CHUNK,
    Seg,
    Store,
};

/// Import the set type tracking segments removed by a merge.
use std::collections::HashSet;
/// Import filesystem helpers for merged segments.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import path types for renamed segment files.
use std::path::PathBuf;

/// Streaming merge of size-tiered segments.
impl Store {
    /// Streaming k-way merge over the chosen segment indices.
    pub(super) fn merge(
        &mut self,
        which: &[usize],
    ) -> io::Result<()> {
        // What:     `new_id` names the single merged segment this call writes.
        // Why:      The merged segment replaces every input segment once the merge finishes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newId = newSegId();
        // ```
        let new_id = new_seg_id()?;
        let new_cipher = build_seg_cipher(&self.cfg.key, new_id);
        let mut levels: Vec<Vec<u64>> = Vec::with_capacity(self.cfg.rec_lens.len());
        let mut renames: Vec<(PathBuf, PathBuf)> = Vec::new();
        for arr_idx in 0..self.cfg.rec_lens.len() {
            let rec_len = self.cfg.rec_lens[arr_idx];
            /// Cursor state for one input segment of a merge.
            struct MergeInput {
                /// Index into the store's segment list.
                seg_index: usize,
                /// Data chunk currently loaded for this input.
                chunk_index: u64,
                /// Total data chunks in the segment.
                chunk_count: u64,
                /// Decrypted bytes of the current chunk.
                buf: Vec<u8>,
                /// Byte offset of the next record inside `buf`.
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
            let mut writer =
                LevelWriter::new(&self.dir, new_id, self.cfg.family, arr_idx, 0, rec_len)?;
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
                arr_files.push(fs::File::open(seg_file(
                    &self.dir, new_id, arr_idx, lvl_idx,
                ))?);
            }
            files.push(arr_files);
        }
        let old: Vec<(u128, Vec<Vec<u64>>)> = which
            .iter()
            .map(|idx| return (self.segs[*idx].id, self.segs[*idx].levels.clone()))
            .collect();
        // What:     Collect the ids of the input segments that the merge removes.
        // Why:      Their cached chunks must be dropped so they stop occupying the cache budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const goneIds = old.map((entry) => entry[0]);
        // ```
        let gone_ids: Vec<u128> = old.iter().map(|entry| return entry.0).collect();
        let gone: HashSet<u128> = gone_ids.iter().copied().collect();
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
        // What:     Drop cached chunks of the removed input segments and keep every surviving chunk.
        // Why:      The gone files no longer exist, and the freed room lets a later preload hold merged chunks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.forgetCachedSegments(goneIds);
        // ```
        self.forget_cached_segments(&gone_ids);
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
        let loaded: io::Result<()> = read_exact_at(&seg.files[array][0], buf, *chunk_idx * step)
            .and_then(|()| {
                return decrypt_chunk_in_place(
                    &seg.cipher,
                    chunk_nonce(self.cfg.family, array, 0, *chunk_idx),
                    buf,
                    plain_len,
                );
            });
        // What:     `InvalidData` is how a failed authentication is reported; remember which input it was.
        // Why:      `save` drops that segment instead of failing this merge forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind === "invalidData") this.brokenInput = segIndex; throw error;
        // ```
        if let Err(error) = loaded {
            if error.kind() == io::ErrorKind::InvalidData {
                self.broken_input = Some(seg_index);
            }
            return Err(error);
        }
        self.stats.read_calls += 1;
        self.stats.read_bytes += (plain_len + 16) as u64;
        *chunk_idx += 1;
        return Ok(true);
    }
}

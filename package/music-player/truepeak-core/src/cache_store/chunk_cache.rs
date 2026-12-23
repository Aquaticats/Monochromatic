//! Bounded chunk cache and positioned reads for a segment store (behind `service`).

/// Import the store type and cache constants this module extends.
/// What:
///     `ChunkKey` names a cached chunk;
///     `ENTRY_LEN` and `SLOT_OVERHEAD` size index entries and per-slot bookkeeping;
///     `Store` owns the cache and segments;
///     `PreloadOutcome` reports what one preload call achieved.
/// Why:
///     `Store::preload` reads chunk lengths,
/// checks the budget,
/// and returns the outcome type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChunkKey, ENTRY_LEN, SLOT_OVERHEAD, Store, PreloadOutcome } from './cache_store.ts';
/// ```
use super::{
    ChunkKey,
    ENTRY_LEN,
    PreloadOutcome,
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

    /// Add one decrypted chunk during preload without evicting anything already in memory.
    /// What:
    ///     `insert_preloaded_chunk` stores `body` under `key`,
    /// increments the resident byte count,
    ///     and records the chunk's least-recently-used order and version tick.
    /// Why:
    ///     Preload fills only the room its caller left after the budget check,
    ///     so existing chunks of an open page stay instead of being pushed out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// insertPreloadedChunk(key: ChunkKey, body: Uint8Array): void {
    ///   this.tick += 1;
    ///   this.held += body.length + SLOT_OVERHEAD;
    ///   this.cache.set(key, { body, tick: this.tick });
    ///   this.order.add({ isIndex: key.level > 0, tick: this.tick, key });
    /// }
    /// ```
    fn insert_preloaded_chunk(
        &mut self,
        key: ChunkKey,
        body: Vec<u8>,
    ) {
        // What:     Advance the monotonic use tick so this chunk's order entry is unique.
        // Why:      The order set keys entries by `(is_index, tick, key)` and later lookups move them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tick += 1;
        // ```
        self.tick += 1;
        // What:     Count the decrypted chunk body plus the per-slot bookkeeping overhead.
        // Why:      The resident total must match the budget accounting used by every cached chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.held += body.length + SLOT_OVERHEAD;
        // ```
        self.held += body.len() + SLOT_OVERHEAD;
        // What:     Store the chunk body and its use tick under its cache key.
        // Why:      Later lookups find the preloaded chunk without reading the segment file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.cache.set(key, [body, this.tick]);
        // ```
        self.cache.insert(key, (body, self.tick));
        // What:     Record this chunk in the eviction order, marking index levels with `key.2 > 0`.
        // Why:      Normal lookups and budget changes keep index chunks longer than data chunks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.order.add([key.level > 0, this.tick, key]);
        // ```
        self.order.insert((key.2 > 0, self.tick, key));
    }

    /// Remove every cached chunk belonging to a segment that has gone away.
    /// What:
    ///     `forget_cached_segments` deletes cached chunks whose segment id is in `gone`,
    ///     subtracting their cost from `held` and removing their eviction order entries.
    /// Why:
    ///     A merge or corrupt-segment drop deletes those segment files;
    ///     their stale chunks must stop occupying the cache budget even though other chunks stay.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetCachedSegments(gone: bigint[]): void {
    ///   for (const key of [...this.cache.keys()]) {
    ///     if (gone.includes(key.segmentId)) { const [body, tick] = this.cache.get(key); this.cache.delete(key); this.held -= body.length + SLOT_OVERHEAD; this.order.delete([key.level > 0, tick, key]); }
    ///   }
    /// }
    /// ```
    pub(super) fn forget_cached_segments(
        &mut self,
        gone: &[u128],
    ) {
        // What:     Leave early when there are no removed segment ids to purge.
        // Why:      Most saves keep every segment, so the common path does no cache scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (gone.length === 0) return;
        // ```
        if gone.is_empty() {
            return;
        }
        // What:     Collect the cache keys whose segment id appears in `gone`.
        // Why:      Removing while iterating the map is illegal, so the keys are copied first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const staleKeys = [...this.cache.keys()].filter((key) => gone.includes(key[0]));
        // ```
        let stale_keys: Vec<ChunkKey> = self
            .cache
            .keys()
            .copied()
            .filter(|key| return gone.contains(&key.0))
            .collect();
        // What:     Remove each stale chunk and subtract its cost from the resident total.
        // Why:      The freed room lets a later preload hold what a save or merge wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of staleKeys) { const [body, tick] = this.cache.get(key); this.cache.delete(key); this.held -= body.length + SLOT_OVERHEAD; this.order.delete([key[2] > 0, tick, key]); }
        // ```
        for key in stale_keys {
            // What:     `self.cache.remove(&key)` takes the body and tick out of the map.
            // Why:      Only a present entry contributes bytes and an order entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = this.cache.get(key);
            // ```
            if let Some((body, tick)) = self.cache.remove(&key) {
                // What:     Subtract the removed chunk's plaintext length plus slot overhead.
                // Why:      `held` must match the chunks still present in the map.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.held -= body.length + SLOT_OVERHEAD;
                // ```
                self.held -= body.len() + SLOT_OVERHEAD;
                // What:     Remove the chunk's eviction order entry built from its old tick.
                // Why:      `load_chunk` and eviction assume every cached chunk has one order entry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.order.delete([key[2] > 0, tick, key]);
                // ```
                self.order.remove(&(key.2 > 0, tick, key));
            }
        }
        return;
    }

    /// What:
    ///     `pub fn preload(&mut self, arrays: &[usize], read_size: usize) -> io::Result<PreloadOutcome>`
    ///     fills the chunk cache with as many chunks of `arrays` as its budget allows,
    ///     skipping chunks already in memory and never evicting them.
    /// Why:
    ///     A library whose size+time records fit is then read from memory,
    ///     and a larger library still holds as much as fits instead of reading nothing.
    ///     Callers can call it again after a save or merge to read only what is missing.
    ///
    /// What one call costs:
    ///     One call reads at most `read_size` ciphertext bytes from segment files,
    ///     decrypted and copied into cache chunks up to the remaining cache budget;
    ///     when `read_size` is smaller than one chunk,
    ///     one chunk is still read so a slice makes progress.
    ///     It never evicts a cached chunk and stops with `BudgetFull` before reading a chunk that would not fit.
    ///     Chunks are visited index level first,
    ///     from the highest index down to the records under it,
    ///     so a tight budget keeps the index levels needed to reach the records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preload(arrays: number[], readSize: number): PreloadOutcome {
    ///   let readThisCall = 0;
    ///   for (const seg of this.segs) for (const array of arrays) for (const level of levelsTopDown) {
    ///     for (const chunk of missingChunks(level)) {
    ///       if (!fitsBudget(chunk)) return "budgetFull";
    ///       if (readThisCall > 0 && !fitsReadSize(chunk)) return "moreLeft";
    ///       const span = [chunk, ...followingMissingChunksThatFitBudgetAndReadSize];
    ///       readDecryptAndCache(span); readThisCall += span.length;
    ///     }
    ///   }
    ///   return "allHeld";
    /// }
    /// ```
    pub fn preload(
        &mut self,
        arrays: &[usize],
        read_size: usize,
    ) -> io::Result<PreloadOutcome> {
        // What:     Count the ciphertext bytes this one call has read so far.
        // Why:      The configured read size bounds how much one call does before returning `MoreLeft`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let readThisCall = 0;
        // ```
        let mut read_this_call: usize = 0;
        // What:     Walk every active segment in manifest order.
        // Why:      New saves append a segment, so cached earlier segments are skipped while new chunks are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let segIndex = 0; segIndex < this.segs.length; segIndex++) {
        // ```
        for seg_index in 0..self.segs.len() {
            // What:     Copy the segment id and level counts so the cache can be changed in the loop.
            // Why:      Reading and inserting chunks mutably borrows the store while the layout stays needed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const segId = this.segs[segIndex].id; const levels = structuredClone(this.segs[segIndex].levels);
            // ```
            let seg_id: u128 = self.segs[seg_index].id;
            let levels: Vec<Vec<u64>> = self.segs[seg_index].levels.clone();
            // What:     Visit each requested array's level counts in this segment.
            // Why:      Preload only reads the arrays the caller named, such as size+time records.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [arrIdx, arrLevels] of levels.entries()) {
            // ```
            for (arr_idx, arr_levels) in levels.iter().enumerate() {
                // What:     Skip an array the caller did not request.
                // Why:      The same store holds measurement records and size+time records in separate arrays.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!arrays.includes(arrIdx)) continue;
                // ```
                if !arrays.contains(&arr_idx) {
                    continue;
                }
                // What:     Visit levels from the highest index level down to the data level zero.
                // Why:      Index levels must come before the records under them so a tight budget keeps the index first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let lvlIdx = arrLevels.length - 1; lvlIdx >= 0; lvlIdx--) {
                // ```
                for lvl_idx in (0..arr_levels.len()).rev() {
                    // What:     Read the record count stored for this array level.
                    // Why:      Zero means the level has no chunks to read or cache.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const count = arrLevels[lvlIdx];
                    // ```
                    let count: u64 = arr_levels[lvl_idx];
                    // What:     Skip an empty level in this segment.
                    // Why:      A segment may hold one array or no data for an array.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (count === 0) continue;
                    // ```
                    if count == 0 {
                        continue;
                    }
                    // What:     Use the array's record width on data level zero and the 9-byte index width above it.
                    // Why:      Chunk sizes and file offsets depend on that fixed record width.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const recLen = lvlIdx === 0 ? this.cfg.rec_lens[arrIdx] : ENTRY_LEN;
                    // ```
                    let rec_len: usize = if lvl_idx == 0 {
                        self.cfg.rec_lens[arr_idx]
                    } else {
                        ENTRY_LEN
                    };
                    // What:     Compute records per chunk, chunk count, and ciphertext step per chunk.
                    // Why:      These derive each chunk's file span, plaintext length, and resident cost.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const perChunk = recordsPerChunk(recLen); const chunkCount = Math.ceil(count / perChunk); const step = perChunk * recLen + 16;
                    // ```
                    let per_chunk: usize = records_per_chunk(rec_len);
                    let chunk_count: u64 = count.div_ceil(per_chunk as u64);
                    let step: usize = per_chunk * rec_len + 16;
                    // What:     Walk every chunk index in this level, starting at the first.
                    // Why:      Already-cached chunks are skipped so a second call reads only what is missing.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let chunkIdx = 0;
                    // ```
                    let mut chunk_idx: u64 = 0;
                    // What:     Continue until every chunk index in this level is cached or read.
                    // Why:      Each iteration either skips a cached chunk or reads a run of missing chunks.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // while (chunkIdx < chunkCount) {
                    // ```
                    while chunk_idx < chunk_count {
                        // What:     Build the cache key for this array level and chunk index.
                        // Why:      Cache hits and misses are both decided by this key.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const key = [segId, arrIdx, lvlIdx, chunkIdx];
                        // ```
                        let key: ChunkKey = (seg_id, arr_idx as u8, lvl_idx as u8, chunk_idx);
                        // What:     Skip a chunk that is already cached.
                        // Why:      Preloading never reads or evicts chunks already held, including an open page.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (this.cache.has(key)) { chunkIdx++; continue; }
                        // ```
                        if self.cache.contains_key(&key) {
                            chunk_idx += 1;
                            continue;
                        }
                        // What:     Compute this missing chunk's plaintext length and resident byte cost.
                        // Why:      The budget check compares the cost against the store's configured cache bytes.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const plainLen = chunkPlainLen(count, recLen, chunkIdx); const cost = plainLen + SLOT_OVERHEAD;
                        // ```
                        let plain_len: usize = chunk_plain_len(count, rec_len, chunk_idx);
                        let cost: usize = plain_len + SLOT_OVERHEAD;
                        // What:     Stop when this missing chunk does not fit the remaining cache budget.
                        // Why:      Nothing already in memory may be pushed out, so the budget is full here.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (this.held + cost > this.cfg.cache_bytes) return "budgetFull";
                        // ```
                        if self.held + cost > self.cfg.cache_bytes {
                            return Ok(PreloadOutcome::BudgetFull);
                        }
                        // What:     Stop when this call already read its slice and this chunk does not fit the rest.
                        // Why:      The caller can answer other requests and call preload again for the missing chunks.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (readThisCall > 0 && readThisCall + plainLen + 16 > readSize) return "moreLeft";
                        // ```
                        if read_this_call > 0
                            && read_this_call.saturating_add(plain_len + 16) > read_size
                        {
                            return Ok(PreloadOutcome::MoreLeft);
                        }
                        // What:     Initialize the run of contiguous missing chunks to read in one positioned read.
                        // Why:      Reading a run in one syscall keeps a sequential file read cheap while staying bounded.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // let last = chunkIdx; let spanCost = cost;
                        // ```
                        let mut last: u64 = chunk_idx;
                        let mut span_cost: usize = cost;
                        // What:     Try the next chunk index in this level.
                        // Why:      Extending only over contiguous missing chunks reads one sequential span.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // let next = chunkIdx + 1;
                        // ```
                        let mut next: u64 = chunk_idx + 1;
                        // What:     Extend the span while the next chunk is missing, fits the budget, and fits this slice.
                        // Why:      The span stops at a cached chunk, a budget-full chunk, or the read-size bound.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // while (next < chunkCount) { ... }
                        // ```
                        while next < chunk_count {
                            // What:     Build the cache key for the next chunk in this level.
                            // Why:      A cached next chunk ends this contiguous missing run.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const nextKey = [segId, arrIdx, lvlIdx, next];
                            // ```
                            let next_key: ChunkKey = (seg_id, arr_idx as u8, lvl_idx as u8, next);
                            // What:     Break the span when the next chunk is already cached.
                            // Why:      Reading it again would waste the read budget and the next run starts after it.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (this.cache.has(nextKey)) break;
                            // ```
                            if self.cache.contains_key(&next_key) {
                                break;
                            }
                            // What:     Compute the next chunk's plaintext length and resident cost.
                            // Why:      Both the budget and the bounded span depend on that cost.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const nextPlain = chunkPlainLen(count, recLen, next); const nextCost = nextPlain + SLOT_OVERHEAD;
                            // ```
                            let next_plain_len: usize = chunk_plain_len(count, rec_len, next);
                            let next_cost: usize = next_plain_len + SLOT_OVERHEAD;
                            // What:     Stop extending when the next chunk would push the cache past its budget.
                            // Why:      The current span can still be read; the next iteration reports `BudgetFull`.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (this.held + spanCost + nextCost > this.cfg.cache_bytes) break;
                            // ```
                            if self.held + span_cost + next_cost > self.cfg.cache_bytes {
                                break;
                            }
                            // What:     Compute the ciphertext byte length from the first chunk through `next`.
                            // Why:      The whole span must fit the remaining read-size slice of this call.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const candidateSpan = (next - chunkIdx) * step + nextPlain + 16;
                            // ```
                            let candidate_span: usize = (next - chunk_idx) as usize * step
                                + next_plain_len
                                + 16;
                            // What:     Stop extending when the larger span would exceed the read-size bound.
                            // Why:      A later iteration will read more on the next call with the same bound.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (readThisCall + candidateSpan > readSize) break;
                            // ```
                            if read_this_call + candidate_span > read_size {
                                break;
                            }
                            // What:     Accept `next` into the span.
                            // Why:      It is missing, fits the budget, and keeps the span inside the read-size slice.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // last = next; spanCost += nextCost; next += 1;
                            // ```
                            last = next;
                            span_cost += next_cost;
                            next += 1;
                        }
                        // What:     Compute the ciphertext span length from `chunk_idx` through `last`.
                        // Why:      One positioned read of exactly this length reads the whole chosen span.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const lastPlain = chunkPlainLen(count, recLen, last); const spanLen = (last - chunkIdx) * step + lastPlain + 16;
                        // ```
                        let last_plain_len: usize = chunk_plain_len(count, rec_len, last);
                        let span_len: usize = (last - chunk_idx) as usize * step
                            + last_plain_len
                            + 16;
                        // What:     Compute the file offset of the first chunk in the span.
                        // Why:      `read_exact_at` reads at this positioned offset without changing a cursor.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const offset = chunkIdx * step;
                        // ```
                        let offset: u64 = chunk_idx * step as u64;
                        // What:     Allocate a buffer for the encrypted span.
                        // Why:      The positioned read fills this buffer before each chunk is decrypted.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const spanBuf = new Uint8Array(spanLen);
                        // ```
                        let mut span_buf: Vec<u8> = vec![0_u8; span_len];
                        // What:     Borrow this segment's file handle for the chosen array and level.
                        // Why:      `read_exact_at` needs the open handle and the span's file offset.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const file = this.segs[segIndex].files[arrIdx][lvlIdx];
                        // ```
                        let file = &self.segs[seg_index].files[arr_idx][lvl_idx];
                        // What:     Read the ciphertext span from its file offset.
                        // Why:      `?` returns any I/O error unchanged; a successful read fills the span buffer.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // await readExactAt(file, spanBuf, offset);
                        // ```
                        read_exact_at(file, &mut span_buf, offset)?;
                        // What:     Count the physical read and the ciphertext bytes read.
                        // Why:      Tests price one preload slice and verify a later lookup reads nothing.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // this.stats.readCalls += 1; this.stats.readBytes += spanLen;
                        // ```
                        self.stats.read_calls += 1;
                        self.stats.read_bytes += span_len as u64;
                        // What:     Count a seek when this read does not continue the previous read of this file.
                        // Why:      The seek counter measures non-sequential jumps for diagnostics.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (this.stats.lastEnd.get([segId, arrIdx, lvlIdx]) !== offset) this.stats.seeks += 1;
                        // ```
                        if self
                            .stats
                            .last_end
                            .get(&(seg_id, arr_idx as u8, lvl_idx as u8))
                            != Some(&offset)
                        {
                            self.stats.seeks += 1;
                        }
                        // What:     Record where this read ended for the next seek check.
                        // Why:      A following contiguous preload read in the same file then adds no seek.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const end = offset + spanLen; this.stats.lastEnd.set([segId, arrIdx, lvlIdx], end);
                        // ```
                        let end: u64 = offset + span_len as u64;
                        self.stats.last_end.insert((seg_id, arr_idx as u8, lvl_idx as u8), end);
                        // What:     Add this span's bytes to the call's read total.
                        // Why:      The remaining read-size slice shrinks as the call reads more spans.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // readThisCall += spanLen;
                        // ```
                        read_this_call += span_len;
                        // What:     Decrypt and cache every chunk of the span.
                        // Why:      Each chunk becomes resident under its key without evicting existing chunks.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // for (let decodeIdx = chunkIdx; decodeIdx <= last; decodeIdx++) { ... }
                        // ```
                        for decode_idx in chunk_idx..=last {
                            // What:     Build the cache key for this decoded chunk.
                            // Why:      `insert_preloaded_chunk` stores the decrypted bytes under this key.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const decodeKey = [segId, arrIdx, lvlIdx, decodeIdx];
                            // ```
                            let decode_key: ChunkKey = (seg_id, arr_idx as u8, lvl_idx as u8, decode_idx);
                            // What:     Compute this chunk's plaintext length.
                            // Why:      The ciphertext slice includes the 16-byte tag after the plaintext.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const decodePlainLen = chunkPlainLen(count, recLen, decodeIdx);
                            // ```
                            let decode_plain_len: usize = chunk_plain_len(count, rec_len, decode_idx);
                            // What:     Compute where this chunk starts inside the span buffer.
                            // Why:      Each chunk begins a fixed ciphertext step apart from the span's first chunk.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const start = (decodeIdx - chunkIdx) * step;
                            // ```
                            let start: usize = (decode_idx - chunk_idx) as usize * step;
                            // What:     Copy this chunk's ciphertext and tag into its own mutable buffer.
                            // Why:      In-place decryption needs a mutable vector and truncates it to plaintext length.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const chunkBuf = spanBuf.slice(start, start + decodePlainLen + 16);
                            // ```
                            let mut chunk_buf: Vec<u8> = span_buf[start..start + decode_plain_len + 16]
                                .to_vec();
                            // What:     Decrypt the chunk with its segment cipher and nonce.
                            // Why:      `?` returns an authentication failure instead of caching corrupt bytes.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // decryptChunkInPlace(seg.cipher, chunkNonce(family, arrIdx, lvlIdx, decodeIdx), chunkBuf, decodePlainLen);
                            // ```
                            decrypt_chunk_in_place(
                                &self.segs[seg_index].cipher,
                                chunk_nonce(self.cfg.family, arr_idx, lvl_idx, decode_idx),
                                &mut chunk_buf,
                                decode_plain_len,
                            )?;
                            // What:     Insert the decrypted chunk without evicting any cached chunk.
                            // Why:      The budget check above guarantees it fits the room left by existing chunks.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // this.insertPreloadedChunk(decodeKey, chunkBuf);
                            // ```
                            self.insert_preloaded_chunk(decode_key, chunk_buf);
                        }
                        // What:     Continue at the chunk after the span just processed.
                        // Why:      Cached and newly read chunks must not be processed twice.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // chunkIdx = last + 1;
                        // ```
                        chunk_idx = last + 1;
                    }
                }
            }
        }
        // What:     Return `AllHeld`, the success outcome when every requested chunk was already cached or read.
        // Why:      The caller then knows later lookups of those records read no file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "allHeld";
        // ```
        return Ok(PreloadOutcome::AllHeld);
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

//! Page operations delegated to the active cache generation (behind `service`).

/// Import the library root this module extends.
use super::Library;
/// Import the per-generation cap split helper.
/// What:
///     `generation_caps` gives the current generation seven eighths of the cap
///     and the older generation one eighth when two exist.
/// Why:
///     A cap change must split each generation with the same shares it opened with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generationCaps } from './cache_library.ts';
/// ```
use super::generation_caps;
/// Import single-generation cache helpers and the lookup result type.
use crate::cache_flow::{
    self,
    Listed,
    Track,
};
/// Import the preload outcome type returned by `Library::preload`.
/// What:
///     `PreloadOutcome` tells whether all working-generation records are held,
///     the budget is full,
///     a read-size slice left more to read,
///     or the working generation is locked.
/// Why:
///     Callers of the library-level preload use the same outcome type as the single-generation cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from './cache_store.ts';
/// ```
use crate::cache_store::PreloadOutcome;
/// Import canonical decision types.
use crate::decision::{
    Decision,
    DecisionKind,
};
/// Import the standard I/O result type.
use std::io;

/// Page operations delegated to the active working generation.
impl Library {
    /// Compute clusters for `page` under the active working generation.
    pub fn clusters(
        &self,
        page: &[Listed],
    ) -> Vec<u64> {
        return self.cache().clusters(page);
    }

    /// What:
    ///     `pub fn set_read_size(&mut self, bytes: usize)` sets the single-read page prefetch cap on every
    ///     retained generation.
    /// Why:
    ///     The desktop configures the documented 512 KiB page read once after opening the library;
    ///     applying it to both generations keeps fall-through lookups under the same bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setReadSize(bytes: number): void { for (const cache of this.gens.map(([, c]) => c)) cache.setReadSize(bytes); }
    /// ```
    pub fn set_read_size(
        &mut self,
        bytes: usize,
    ) {
        // What:     `for (_number, cache) in &mut self.gens` visits each generation tuple and ignores its number.
        // Why:      Both the current and the previous generation may serve a lookup, and each owns its own cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, cache] of this.gens) cache.setReadSize(bytes);
        // ```
        self.read_size = bytes;
        for (_number, cache) in &mut self.gens {
            cache.set_read_size(bytes);
        }
    }

    /// What:
    ///     `pub fn set_cap(&mut self, cap: usize, transient: usize) -> io::Result<()>` changes the memory cap
    ///     and transient sorting budget of the open library while it stays open.
    ///     It re-splits `cap` for both retained generations with the existing generation shares,
    ///     gives every open store its new cache size at once,
    ///     reworks the movement preload made between the stores,
    ///     and saves unsaved records that exceed their new share.
    /// Why:
    ///     The settings screen applies a new memory limit while the app runs;
    ///     a lower cap evicts oldest-used chunks at once and a higher one is filled by later preload calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setCap(cap: number, transient: number): void {
    ///   this.cap = cap; this.transient = transient;
    ///   const [currentCap, previousCap] = generationCaps(cap, this.gens.length > 1);
    ///   for (const [index, [, cache]] of this.gens.entries()) cache.setCap(index === 0 ? currentCap : previousCap, transient);
    /// }
    /// ```
    pub fn set_cap(
        &mut self,
        cap: usize,
        transient: usize,
    ) -> io::Result<()> {
        // What:     Store the new library cap and transient budget for future generation opens.
        // Why:      A later unlock that starts or reopens a generation must open it under the new cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.cap = cap; this.transient = transient;
        // ```
        self.cap = cap;
        self.transient = transient;
        // What:     Split the cap with the same current and previous generation shares used at open.
        // Why:      Two retained generations together must stay inside the new cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasPrevious = this.gens.length > 1;
        // const [currentCap, previousCap] = generationCaps(cap, hasPrevious);
        // ```
        let has_previous: bool = self.gens.len() > 1;
        let (current_cap, previous_cap): (usize, usize) = generation_caps(cap, has_previous);
        // What:     Walk every retained generation with its index to choose its share.
        // Why:      Index zero is the current generation and index one is the older generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = 0; index < this.gens.length; index++) { ... }
        // ```
        // What:     Keep the first failed save here instead of leaving the loop with it.
        // Why:      Every generation must take its new share; one that kept its old share would hold more than
        //           the new cap allows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result: Error | null = null;
        // ```
        let mut result: io::Result<()> = Ok(());
        for (index, (_number, cache)) in self.gens.iter_mut().enumerate() {
            // What:     Choose the current or previous share for this generation.
            // Why:      The older generation always holds one eighth while both exist.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const generationCap = index === 0 ? currentCap : previousCap;
            // ```
            let generation_cap: usize = if index == 0 {
                current_cap
            } else {
                previous_cap
            };
            // What:     Apply the new cap and transient budget to this generation's stores.
            // Why:      The stores take the new sizes before the save, so a failed save leaves only unsaved records
            //           over their share; `.and(...)` keeps an earlier error and otherwise takes this answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { cache.setCap(generationCap, transient); } catch (error) { result ??= error; }
            // ```
            let applied: io::Result<()> = cache.set_cap(generation_cap, transient);
            result = result.and(applied);
        }
        // What:     Report the first failed save, or success.
        // Why:      Callers log it; the records it could not save stay queued for the next save.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result) throw result;
        // ```
        return result;
    }

    /// What:
    ///     `pub fn store_reads(&self) -> (u64, u64, u64)` sums the cumulative record-store reads of every
    ///     retained generation as `(read calls, bytes read, seeks)`.
    /// Why:
    ///     A lookup may fall through to the previous generation,
    ///     so tests price the whole library rather than one store;
    ///     a degraded library with no open store reports zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeReads(): [number, number, number] {
    ///   let total = [0, 0, 0];
    ///   for (const [, cache] of this.gens) {
    ///     const part = cache.storeReads();
    ///     total = [total[0] + part[0], total[1] + part[1], total[2] + part[2]];
    ///   }
    ///   return total;
    /// }
    /// ```
    pub fn store_reads(&self) -> (u64, u64, u64) {
        // What:     Accumulate the three counters over all generations, starting from zero.
        // Why:      The caller only reads a delta, so addition keeps the handle's readings comparable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let calls = 0, bytes = 0, seeks = 0;
        // ```
        let mut calls: u64 = 0;
        let mut bytes: u64 = 0;
        let mut seeks: u64 = 0;
        // What:     `for (_, cache) in &self.gens` borrows each generation's cache and reads its store counters.
        // Why:      Each generation holds its own `ids/` and `measure/` stores; their sum is the library's cost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, cache] of this.gens) { const part = cache.storeReads(); calls += part[0]; bytes += part[1]; seeks += part[2]; }
        // ```
        for (_number, cache) in &self.gens {
            let (part_calls, part_bytes, part_seeks) = cache.store_reads();
            calls += part_calls;
            bytes += part_bytes;
            seeks += part_seeks;
        }
        // What:     Return the summed tuple as the function's answer.
        // Why:      Tests subtract two calls to get one page lookup's cost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [calls, bytes, seeks];
        // ```
        return (calls, bytes, seeks);
    }

    /// What:
    ///     `pub fn preload(&mut self) -> io::Result<PreloadOutcome>` preloads the active working generation's
    ///     `Stat` records in a slice bounded by the library's configured read size,
    ///     filling as much of its cache budget as fits and never evicting chunks already in memory.
    /// Why:
    ///     The app calls it at idle after the first screen;
    ///     a second call after a save or merge reads only the missing chunks,
    ///     and the outcome tells whether all records are held,
    ///     the budget is full,
    ///     or more slices remain.
    ///     Only the working generation is filled;
    ///     the older retained generation's records stay on disk
    ///     and fall-through lookups read them through its own bounded chunk cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preload(): PreloadOutcome { return this.cacheMut().preload(); }
    /// ```
    pub fn preload(&mut self) -> io::Result<PreloadOutcome> {
        return self.cache_mut().preload();
    }

    /// Prefetch the working generation's page and report whether it fit one read.
    pub fn prefetch_page(
        &mut self,
        clusters: &[u64],
    ) -> io::Result<bool> {
        return self.cache_mut().prefetch_page(clusters);
    }

    /// Reads done by the working generation's lock stores (for measuring).
    pub fn lock_reads(&self) -> (u64, u64, u64) {
        return self.cache().lock_reads();
    }

    /// Reads done by the working generation's size+name store (for measuring).
    pub fn ids_reads(&self) -> (u64, u64, u64) {
        return self.cache().ids_reads();
    }

    /// Look up one page using precomputed clusters,
    /// falling through to the other open generation.
    pub fn lookup(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
    ) -> io::Result<Vec<Option<Track>>> {
        // What:     Delegate to `lookup_with_fit` and keep only the rows.
        // Why:      Existing callers do not need the page-fit flag; the desktop sweep does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.lookupWithFit(view, clusters)[0];
        // ```
        let (found, _whole_page): (Vec<Option<Track>>, bool) =
            self.lookup_with_fit(view, clusters)?;
        return Ok(found);
    }

    /// What:
    ///     `pub fn lookup_with_fit(&mut self, view: &[Listed], clusters: &[u64])` looks up a page in the working
    ///     generation,
    ///     falls through to the previous open generation,
    ///     and reports whether the page came in whole.
    /// Why:
    ///     The desktop sweep uses the flag to stop after the on-screen rows of a page wider than one read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupWithFit(view, clusters): [Track[], boolean] { ... }
    /// ```
    pub fn lookup_with_fit(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
    ) -> io::Result<(Vec<Option<Track>>, bool)> {
        let w = self.working_index();
        let (mut found, whole_page): (Vec<Option<Track>>, bool) =
            self.gens[w].1.lookup_with_fit(view, clusters)?;
        if self.gens.len() < 2 {
            return Ok((found, whole_page));
        }
        let other_idx = 1 - w;
        if !self.gens[other_idx].1.is_open() {
            return Ok((found, whole_page));
        }
        // Want rows that are missing, unmeasured, or only probe estimates (an older gen may hold exact).
        let want: Vec<usize> = (0..view.len())
            .filter(|idx| {
                return match found[*idx] {
                    None => true,
                    Some(track) => match track.measured {
                        None => true,
                        Some(decision) => decision.kind == DecisionKind::ProbeEstimate,
                    },
                };
            })
            .collect();
        if want.is_empty() {
            return Ok((found, whole_page));
        }
        let other_clusters = self.gens[other_idx].1.clusters(view);
        let other_found = self.gens[other_idx].1.lookup(view, &other_clusters)?;
        for idx in want {
            let Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            }) = other_found[idx]
            else {
                continue;
            };
            let existing = found[idx];
            let is_upgrade = match existing.and_then(|track| return track.measured) {
                None => true,
                Some(local) => {
                    local.kind == DecisionKind::ProbeEstimate
                        && other_decision.kind != DecisionKind::ProbeEstimate
                }
            };
            if !is_upgrade {
                continue;
            }
            let working_cache = &mut self.gens[w].1;
            if existing.is_none() {
                working_cache.ensure_name(&view[idx], other_cid);
            }
            if let Some(next_ver) = working_cache.next_measure_version(other_cid)? {
                working_cache.put_measurement(
                    view,
                    clusters,
                    idx,
                    other_cid,
                    other_decision,
                    next_ver,
                );
            }
            found[idx] = Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            });
            self.copied += 1;
        }
        return Ok((found, whole_page));
    }

    /// Convenience wrapper computing clusters for `view` and running [`Library::lookup`].
    pub fn lookup_page(
        &mut self,
        view: &[Listed],
    ) -> io::Result<(Vec<Option<Track>>, Vec<u64>)> {
        let clusters = self.clusters(view);
        let found = self.lookup(view, &clusters)?;
        return Ok((found, clusters));
    }

    /// Resolve a track after reading its content ID.
    pub fn resolve(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
    ) -> io::Result<Track> {
        return self.cache_mut().resolve(view, clusters, index, content);
    }

    /// Store a measurement in the working generation.
    pub fn put_measurement(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
        decision: Decision,
        version: u16,
    ) {
        self.cache_mut()
            .put_measurement(view, clusters, index, content, decision, version);
    }

    /// Flush unsaved records in the working generation.
    pub fn save(&mut self) -> io::Result<()> {
        return self.cache_mut().save();
    }

    /// Update locks for an entire unit in the working generation.
    pub fn relock(
        &mut self,
        view: &[Listed],
        fresh: &[bool],
        contents: &[Option<u128>],
    ) -> io::Result<u64> {
        return self.cache_mut().relock(view, fresh, contents);
    }

    /// Seal the selected track path under the working generation's secret.
    pub fn seal_session_selected(
        &self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        let secret = self.cache().secret()?;
        return cache_flow::seal_session_selected(&secret, plaintext).ok();
    }

    /// Open a sealed selected track path using whichever retained generation is open.
    pub fn open_session_selected(
        &self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        for (_, cache) in &self.gens {
            if let Some(secret) = cache.secret()
                && let Some(plain) = cache_flow::open_session_selected(&secret, sealed)
            {
                return Some(plain);
            }
        }
        return None;
    }

    /// Compute an opaque reference for plain state files under the working generation's secret.
    pub fn opaque_ref(
        &self,
        content: u128,
    ) -> Option<[u8; 16]> {
        let secret = self.cache().secret()?;
        return Some(cache_flow::opaque_ref(&secret, content));
    }

    /// What:
    ///     `test_generations` exposes the retained generation caches to unit tests.
    /// Why:
    ///     The cap-change tests check both the current and older generation took their new split caps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generations: [number, Cache][]; // test-only read
    /// ```
    #[cfg(test)]
    pub(crate) fn test_generations(&self) -> &[(u64, crate::cache_flow::Cache)] {
        // What:     Borrow the retained generation list read-only.
        // Why:      The test inspects each generation's stores without changing the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gens;
        // ```
        return &self.gens;
    }

    /// What:
    ///     `pub fn resident_cap(&self) -> usize` reports the byte cap the open library currently uses.
    /// Why:
    ///     The desktop cap-change tests check that the library took a chosen opening cap and each later
    ///     `set_cap` without reading private generation state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// residentCap(): number { return this.cap; }
    /// ```
    pub fn resident_cap(&self) -> usize {
        // What:     Copy the stored resident cap out for the caller. Tail expression.
        // Why:      Later generation openings use the same value a cap change stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cap;
        // ```
        return self.cap;
    }

    /// What:
    ///     `test_cap` returns the library's current resident cap for tests.
    /// Why:
    ///     The cap-change tests check the stored cap changed with the open library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cap: number; // test-only read
    /// ```
    #[cfg(test)]
    pub(crate) fn test_cap(&self) -> usize {
        // What:     Copy the stored resident cap out for the test to inspect.
        // Why:      A later unlock uses this value when opening a generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cap;
        // ```
        return self.cap;
    }
}

//! Page clustering and the page lookup for one cache generation (behind `service`).

/// Import the cache types and array indexes this module extends.
use super::{
    ARRAY_NAME,
    ARRAY_STAT,
    Cache,
    Listed,
    Track,
};
/// Import key derivation helpers.
use crate::cache_derive;
/// Import record encoding and decoding helpers.
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};
/// Import the preload outcome type returned to callers.
/// What:
///     `PreloadOutcome` tells whether all records are held,
///     the cache budget is full,
///     a read-size slice left more to read,
///     or the cache is locked.
/// Why:
///     `Cache::preload` forwards the outcome from its measurement store
///     and reports `Locked` when that store is not open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from './cache_store.ts';
/// ```
use crate::cache_store::PreloadOutcome;

/// Import the set type used for hinted indices.
use std::collections::HashSet;
/// Import the standard I/O result type.
use std::io;

/// Page clustering and page lookup against the measurement and id stores.
impl Cache {
    /// Compute 40-bit cluster keys for one page's rows in walk order.
    pub fn clusters(
        &self,
        page: &[Listed],
    ) -> Vec<u64> {
        let lib = self.lib.expect("cache must be unlocked before clusters");
        let ids: Vec<u64> = page
            .iter()
            .map(|file| {
                let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
                return cache_record::derive(Kind::Stat, &lib, &input).id;
            })
            .collect();
        let folders: Vec<&Vec<String>> = page.iter().map(|file| return &file.folder).collect();
        return cache_record::cluster_keys(&lib, &ids, &folders);
    }

    /// Prefetch a page (or each folder when a page spans more than `read_size`).
    /// Returns `true` when every page's records were prefetched whole in one range read.
    fn prefetch(
        &mut self,
        cluster: &[u64],
    ) -> io::Result<bool> {
        if self.read_size == 0 || cluster.is_empty() {
            return Ok(false);
        }
        let Some(measure) = self.measure.as_mut() else {
            return Ok(false);
        };
        let cap = self.read_size.min(measure.cache_bytes() / 2);
        if cap == 0 {
            return Ok(false);
        }
        let mut pages: Vec<u64> = cluster.iter().map(|c| return c >> 16).collect();
        pages.sort_unstable();
        pages.dedup();
        if pages.len() > 4 {
            return Ok(false);
        }
        // What:     Start by assuming every page fitted one read.
        // Why:      A page whose range exceeds the cap flips this and prefetches its folders on screen instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let wholePage = true;
        // ```
        let mut whole_page: bool = true;
        for page_key in pages {
            let too_wide = measure.prefetch_range(ARRAY_STAT, page_key << 40, (page_key + 1) << 40, cap)?;
            if !too_wide {
                continue;
            }
            // What:     Record that this page was wider than one read.
            // Why:      The caller must not look up the rest of a wide page, only the rows on screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wholePage = false;
            // ```
            whole_page = false;
            let mut folders: Vec<u64> = cluster
                .iter()
                .copied()
                .filter(|c| return (c >> 16) == page_key)
                .collect();
            folders.sort_unstable();
            folders.dedup();
            for folder_cluster in folders {
                measure.prefetch_range(
                    ARRAY_STAT,
                    folder_cluster << 24,
                    (folder_cluster + 1) << 24,
                    cap,
                )?;
            }
        }
        // What:     Return whether every page was brought in whole. Tail expression.
        // Why:      The desktop sweep stops after the screen on a page that did not fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return wholePage;
        // ```
        return Ok(whole_page);
    }

    /// Prefetch one page and report whether its records fit within the configured read size.
    /// When the page is too wide,
    /// nothing is read and the caller narrows to the screen's rows or folders.
    pub fn prefetch_page(
        &mut self,
        cluster: &[u64],
    ) -> io::Result<bool> {
        if self.read_size == 0 || cluster.is_empty() {
            return Ok(true);
        }
        let Some(measure) = self.measure.as_mut() else {
            return Ok(true);
        };
        let cap = self.read_size.min(measure.cache_bytes() / 2);
        if cap == 0 {
            return Ok(true);
        }
        let mut pages: Vec<u64> = cluster.iter().map(|c| return c >> 16).collect();
        pages.sort_unstable();
        pages.dedup();
        if pages.len() > 4 {
            return Ok(false);
        }
        for page_key in pages {
            let too_wide = measure.prefetch_range(
                ARRAY_STAT,
                page_key << 40,
                (page_key + 1) << 40,
                cap,
            )?;
            if too_wide {
                return Ok(false);
            }
        }
        return Ok(true);
    }

    /// Look up all rows in `view`,
    /// using `cluster` from [`Cache::clusters`].
    pub fn lookup(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
    ) -> io::Result<Vec<Option<Track>>> {
        // What:     Delegate to `lookup_with_fit` and discard the page-fit flag.
        // Why:      Existing callers only need the per-row tracks; the flag serves the desktop sweep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.lookupWithFit(view, cluster)[0];
        // ```
        let (found, _whole_page): (Vec<Option<Track>>, bool) = self.lookup_with_fit(view, cluster)?;
        return Ok(found);
    }

    /// What:
    ///     `pub fn lookup_with_fit(&mut self, view: &[Listed], cluster: &[u64])` looks up all rows in
    ///     `view` and reports whether each page's records were brought in whole by one read.
    /// Why:
    ///     The desktop sweep must know whether it can look up the rest of a page for free or stop after the
    ///     screen rows on a page wider than one read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupWithFit(view, cluster): [Track[], boolean] { ... }
    /// ```
    pub fn lookup_with_fit(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
    ) -> io::Result<(Vec<Option<Track>>, bool)> {
        let lib = self.lib.expect("cache must be unlocked before lookup");
        let count = view.len();
        let whole_page: bool = self.prefetch(cluster)?;
        let mut content: Vec<Option<u128>> = vec![None; count];
        let mut carried: Vec<Option<(u16, Option<StoredDecision>)>> = vec![None; count];
        let stat_inputs: Vec<Vec<u8>> = view
            .iter()
            .map(|file| return cache_derive::stat_input(file.size, file.mtime_ns, &file.name))
            .collect();
        let stat_ids: Vec<u64> = (0..count)
            .map(|idx| {
                let derived = cache_record::derive(Kind::Stat, &lib, &stat_inputs[idx]);
                return cache_record::stat_id(cluster[idx], &derived);
            })
            .collect();
        if let Some(measure) = self.measure.as_mut() {
            let mut iter = (0..count).map(|idx| return (stat_ids[idx], idx as u64));
            measure.batch_until(
                ARRAY_STAT,
                &mut iter,
                &mut |tag, recs| {
                    let idx = tag as usize;
                    match cache_record::pick_at(Kind::Stat, &lib, &stat_inputs[idx], recs, stat_ids[idx]) {
                        Some((_, val)) => {
                            let (_, stored) = cache_record::read_stat(&val);
                            return stored.is_some_and(StoredDecision::is_final);
                        }
                        None => return false,
                    }
                },
                &mut |tag, recs| {
                    let idx = tag as usize;
                    if let Some((ver, val)) =
                        cache_record::pick_at(Kind::Stat, &lib, &stat_inputs[idx], recs, stat_ids[idx])
                    {
                        let (cid, stored) = cache_record::read_stat(&val);
                        content[idx] = Some(cid);
                        carried[idx] = Some((ver, stored));
                    }
                },
            )?;
        }
        let name_inputs: Vec<Vec<u8>> = view
            .iter()
            .map(|file| {
                let parent = file.folder.last().map_or("", String::as_str);
                return cache_derive::name_input(file.size, parent, &file.name);
            })
            .collect();
        let misses: Vec<usize> = (0..count).filter(|idx| return content[*idx].is_none()).collect();
        let mut hinted: HashSet<usize> = HashSet::new();
        if let Some(ids_store) = self.ids.as_mut()
            && !misses.is_empty()
        {
            let mut iter = misses.iter().map(|idx| {
                let id = cache_record::derive(Kind::Name, &lib, &name_inputs[*idx]).id;
                return (id, *idx as u64);
            });
            ids_store.batch_until(
                ARRAY_NAME,
                &mut iter,
                &mut |tag, recs| {
                    let idx = tag as usize;
                    return cache_record::pick(Kind::Name, &lib, &name_inputs[idx], recs).is_some();
                },
                &mut |tag, recs| {
                    let idx = tag as usize;
                    if let Some((_, val)) = cache_record::pick(Kind::Name, &lib, &name_inputs[idx], recs) {
                        content[idx] = Some(cache_record::read_content(&val));
                        hinted.insert(idx);
                    }
                },
            )?;
        }
        let ask_measure: Vec<Option<u128>> = (0..count)
            .map(|idx| {
                let is_settled = carried[idx].is_some_and(|(_, stored)| {
                    return stored.is_some_and(StoredDecision::is_final);
                });
                if is_settled {
                    return None;
                }
                return content[idx];
            })
            .collect();
        let found_measure = self.lookup_measurements(&ask_measure)?;
        let mut out: Vec<Option<Track>> = vec![None; count];
        for idx in 0..count {
            let Some(cid) = content[idx] else {
                continue;
            };
            let held = carried[idx].and_then(|(_, stored)| return stored);
            let best: Option<StoredDecision> = match (held, found_measure[idx]) {
                (Some(local), _) if local.is_final() => Some(local),
                (_, Some((_, remote))) => Some(remote),
                (local, None) => local,
            };
            out[idx] = Some(Track {
                content: cid,
                measured: best.and_then(StoredDecision::decision),
            });
            if hinted.contains(&idx) {
                self.put_stat(&view[idx], cluster[idx], cid, found_measure[idx]);
                continue;
            }
            if let (Some((stat_ver, _)), Some((meas_ver, _))) = (carried[idx], found_measure[idx])
                && meas_ver < u16::MAX
                && meas_ver + 1 > stat_ver
            {
                self.put_stat(&view[idx], cluster[idx], cid, found_measure[idx]);
            }
        }
        // What:     Return both the lookup result and whether the page came in whole. Tail expression.
        // Why:      The desktop peek and sweep use the flag to stop after the screen on wide pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [out, wholePage];
        // ```
        return Ok((out, whole_page));
    }

    /// What:
    ///     `pub fn preload(&mut self) -> io::Result<PreloadOutcome>` fills the measurement store's chunk cache
    ///     with as many size+time (`Stat`) chunks as the generation's share allows,
    ///     passes the generation's configured read size as the per-call bound,
    ///     and reports whether every record is held,
    ///     the budget is full,
    ///     a slice left more,
    ///     or the cache is locked.
    /// Why:
    ///     When the records fit they are read once and later lookups read no file;
    ///     a larger cache still holds as much as fits instead of reading nothing,
    ///     and callers can call again at idle after a save or merge for only the missing chunks.
    ///     The budget stays inside `cache_budget::split` by moving the unused part of the `ids` share
    ///     and the sort floor to the measurement chunk cache without touching the gain table or raising the cap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preload(): PreloadOutcome {
    ///   const total = this.split.idsCache + this.split.measureCache + this.split.sortFloor;
    ///   const minIds = Math.min(this.split.idsCache, 64 * 1024);
    ///   const maxMeasure = total - minIds;
    ///   if (!this.measure) return "locked";
    ///   const need = this.measure.loadedBytes([ARRAY_STAT]);
    ///   const measureBudget = need <= maxMeasure ? Math.max(need, this.split.measureCache, this.measure.heldBytes()) : total - Math.max(minIds, idsHeld);
    ///   const idsBudget = total - measureBudget;
    ///   this.ids?.setCacheBytes(idsBudget);
    ///   this.measure.setCacheBytes(measureBudget);
    ///   return this.measure.preload([ARRAY_STAT], this.readSize);
    /// }
    /// ```
    pub fn preload(&mut self) -> io::Result<PreloadOutcome> {
        // What:     Sum the chunk-cache shares and the sort floor available to the two record stores.
        // Why:      A cache held whole never sorts, so this stays inside `cache_budget::split` without raising the cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const totalBudget = this.split.idsCache + this.split.measureCache + this.split.sortFloor;
        // ```
        let total_budget: usize = self.split.ids_cache + self.split.measure_cache + self.split.sort_floor;
        // What:     Keep at least a small `ids` cache share, capped by its own split share.
        // Why:      Name lookups need some room while the size+time records use the rest of their combined budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const minIdsCache = Math.min(this.split.idsCache, 64 * 1024);
        // ```
        let min_ids_cache: usize = self.split.ids_cache.min(64 << 10);
        // What:     Compute the largest measurement-store budget that leaves the minimum ids share.
        // Why:      The all-fits check compares the records' total cost against this bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxMeasureBudget = totalBudget - minIdsCache;
        // ```
        let max_measure_budget: usize = total_budget.saturating_sub(min_ids_cache);
        // What:     Read how many bytes the `ids` store currently holds in memory.
        // Why:      When the records do not all fit, the measurement store may not shrink `ids` below what it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idsHeld = this.ids?.heldBytes() ?? 0;
        // ```
        let ids_held: usize = self.ids.as_ref().map_or(0, |store| return store.held_bytes());
        // What:     Borrow the opened measurement store or report that the cache is locked.
        // Why:      A locked generation has no store to preload and callers must not loop on it as `MoreLeft`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.measure) return "locked";
        // ```
        let Some(measure) = self.measure.as_mut() else {
            return Ok(PreloadOutcome::Locked);
        };
        // What:     Measure how many bytes every size+time chunk would take in the cache.
        // Why:      This decides whether the whole set can be held or only part of it fits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const need = this.measure.loadedBytes([ARRAY_STAT]);
        // ```
        let need: usize = measure.loaded_bytes(&[ARRAY_STAT]);
        // What:     Read how many bytes the measurement store currently holds.
        // Why:      Resizing must not evict chunks already held, such as those of an open page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measureHeld = this.measure.heldBytes();
        // ```
        let measure_held: usize = measure.held_bytes();
        // What:     Choose the measurement budget for the all-fits and partial-fit cases.
        // Why:      All records fit when their cost stays under the max;
        //           otherwise the measurement store takes the rest while `ids` keeps its held bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measureBudget = need <= maxMeasureBudget ? Math.max(need, this.split.measureCache, measureHeld) : totalBudget - Math.max(minIdsCache, idsHeld);
        // ```
        let measure_budget: usize = if need <= max_measure_budget {
            need.max(self.split.measure_cache).max(measure_held)
        } else {
            let ids_floor: usize = min_ids_cache.max(ids_held);
            total_budget.saturating_sub(ids_floor)
        };
        // What:     Give the `ids` store whatever remains of the combined chunk budget.
        // Why:      Both stores' budgets plus the sort floor stay equal to the split total and never exceed it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idsBudget = totalBudget - measureBudget;
        // ```
        let ids_budget: usize = total_budget.saturating_sub(measure_budget);
        // What:     Apply the computed budget to `ids` when it exists.
        // Why:      The ids cache either shrinks toward its minimum or keeps at least the bytes it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.ids?.setCacheBytes(idsBudget);
        // ```
        if let Some(ids_store) = self.ids.as_mut() {
            ids_store.set_cache_bytes(ids_budget);
        }
        // What:     Apply the measurement store's share before preloading chunks.
        // Why:      The store's budget check uses this limit and never evicts existing chunks during preload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.measure.setCacheBytes(measureBudget);
        // ```
        measure.set_cache_bytes(measure_budget);
        // What:     Preload the size+time chunks in a slice bounded by the generation's configured read size.
        // Why:      Returning the store outcome lets the caller distinguish done, budget full, and more left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.measure.preload([ARRAY_STAT], this.readSize);
        // ```
        return measure.preload(&[ARRAY_STAT], self.read_size);
    }

}

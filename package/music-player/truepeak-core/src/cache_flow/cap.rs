//! Memory cap changes for one open cache generation (behind `service`).
//!
//! What:
//! `Cache::set_cap` replaces a generation's resident cap and transient sorting budget while it stays open,
//! re-splits the cap with `cache_budget::split`,
//! gives every open store its new cache allowance at once,
//! reworks the ids and measurement store movement that preload performs,
//! and saves unsaved records when they exceed their new share.
//! Why:
//! The settings screen can lower or raise the memory limit while the app runs;
//! a lower cap must evict immediately and a higher cap must be filled by the next preload calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Implementation detail of cache_flow.ts.
//! ```

/// Import the budget splitting helper and the split type.
/// What:
///     `cache_budget::split` turns a resident cap into the named byte shares,
///     including the `ids`,
///     `measure`,
///     `locks`,
///     `sort`,
///     and `unsaved` shares.
/// Why:
///     A cap change must recompute the same split the cache opened with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "../cache_budget.ts";
/// ```
use crate::cache_budget;

/// Import the standard I/O result type for saving unsaved records.
use std::io;

/// Import the `Stat` array index this module measures for the preload budget movement.
use super::ARRAY_STAT;
/// Import the cache type this module extends.
use super::Cache;

/// Resident cap changes and store budget application for one cache generation.
impl Cache {
    /// What:
    ///     `apply_store_budgets` recomputes the `ids` and measurement chunk-cache budgets from the
    ///     current split and the size+time records' need,
    ///     then gives each open store its new cache size at once.
    ///     It preserves chunks already held up to what the new split allows,
    ///     and evicts oldest-used chunks when a lowered cap leaves an old room too large.
    /// Why:
    ///     Preload and a cap change both move the unused part of the `ids` share and the sort floor
    ///     to the measurement chunk cache without touching the gain table or raising the cap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyStoreBudgets(): void {
    ///   const total = this.split.idsCache + this.split.measureCache + this.split.sortFloor;
    ///   const minIds = Math.min(this.split.idsCache, 64 * 1024);
    ///   const maxMeasure = total - minIds;
    ///   if (!this.measure) return;
    ///   const need = this.measure.loadedBytes([ARRAY_STAT]);
    ///   const measureHeld = this.measure.heldBytes();
    ///   let measureBudget;
    ///   if (need <= maxMeasure) measureBudget = Math.min(maxMeasure, Math.max(need, this.split.measureCache, measureHeld));
    ///   else {
    ///     const fairIds = this.split.idsCache + this.split.sortFloor;
    ///     const idsFloor = Math.min(total, Math.min(fairIds, Math.max(minIds, this.ids?.heldBytes() ?? 0)));
    ///     measureBudget = total - idsFloor;
    ///   }
    ///   const idsBudget = total - measureBudget;
    ///   this.ids?.setCacheBytes(idsBudget);
    ///   this.measure.setCacheBytes(measureBudget);
    /// }
    /// ```
    pub(super) fn apply_store_budgets(&mut self) {
        // What:     Sum the chunk-cache shares and the sort floor available to the two record stores.
        // Why:      A cache held whole never sorts, so this stays inside `cache_budget::split` without raising the cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const totalBudget = this.split.idsCache + this.split.measureCache + this.split.sortFloor;
        // ```
        let total_budget: usize =
            self.split.ids_cache + self.split.measure_cache + self.split.sort_floor;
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
        // Why:      The movement keeps held `ids` chunks when the new split can still pay for them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idsHeld = this.ids?.heldBytes() ?? 0;
        // ```
        let ids_held: usize = self
            .ids
            .as_ref()
            .map_or(0, |store| return store.held_bytes());
        // What:     Read whether the measurement store exists and the two figures its budget needs.
        // Why:      A locked generation has no store to resize, and the other cases use one consistent view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measure = this.measure;
        // ```
        let Some(measure_snapshot) = self.measure.as_ref().map(|measure| {
            return (measure.loaded_bytes(&[ARRAY_STAT]), measure.held_bytes());
        }) else {
            // What:     Return without changing anything when the generation is locked.
            // Why:      There are no open record stores to give the new sizes to.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        };
        // What:     Unpack the measured record need and currently held measurement bytes.
        // Why:      The budget choice depends on both figures before the stores are mutably borrowed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [need, measureHeld] = measureSnapshot;
        // ```
        let (need, measure_held): (usize, usize) = measure_snapshot;
        // What:     Compute the measurement and ids budgets for the fit and over-budget cases.
        // Why:      The sum always equals `total_budget`, so the two stores stay inside the new cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [idsBudget, measureBudget] = ...;
        // ```
        let (ids_budget, measure_budget): (usize, usize) = if need <= max_measure_budget {
            // What:     Let the measurement store hold all records or its existing chunks, bounded by the max.
            // Why:      When everything fits, the unused ids share and sort floor go to the measurement cache.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const measureBudget = Math.min(maxMeasureBudget, Math.max(need, this.split.measureCache, measureHeld));
            // ```
            let measure_budget: usize = need
                .max(self.split.measure_cache)
                .max(measure_held)
                .min(max_measure_budget);
            let ids_budget: usize = total_budget.saturating_sub(measure_budget);
            (ids_budget, measure_budget)
        } else {
            // What:     Let the `ids` store keep its held chunks up to the fair ids share, then give the rest to measurements.
            // Why:      A lower cap must still evict old `ids` room rather than leaving the measurement store with none.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fairIds = this.split.idsCache + this.split.sortFloor;
            // const idsFloor = Math.min(totalBudget, Math.min(fairIds, Math.max(minIdsCache, idsHeld)));
            // const measureBudget = totalBudget - idsFloor;
            // return [totalBudget - measureBudget, measureBudget];
            // ```
            let fair_ids: usize = self.split.ids_cache.saturating_add(self.split.sort_floor);
            let ids_floor: usize = min_ids_cache.max(ids_held).min(fair_ids).min(total_budget);
            let measure_budget: usize = total_budget.saturating_sub(ids_floor);
            let ids_budget: usize = total_budget.saturating_sub(measure_budget);
            (ids_budget, measure_budget)
        };
        // What:     Give the `ids` store its recomputed cache size when it is open.
        // Why:      A lowered budget evicts its oldest-used chunks at once; a higher one keeps every chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.ids?.setCacheBytes(idsBudget);
        // ```
        if let Some(ids_store) = self.ids.as_mut() {
            ids_store.set_cache_bytes(ids_budget);
        }
        // What:     Give the measurement store its recomputed cache size.
        // Why:      The store keeps chunks inside the new share and evicts oldest-used chunks when lowered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.measure.setCacheBytes(measureBudget);
        // ```
        if let Some(measure_store) = self.measure.as_mut() {
            measure_store.set_cache_bytes(measure_budget);
        }
    }

    /// What:
    ///     `pub fn set_cap(&mut self, cap: usize, transient: usize) -> io::Result<()>` changes this
    ///     open generation's resident cap and transient sorting budget.
    ///     It re-splits the cap,
    ///     applies each store's new cache size at once,
    ///     reworks the preload budget movement,
    ///     and saves unsaved records that exceed their new share.
    /// Why:
    ///     The settings screen applies a new memory limit while the app runs;
    ///     a lower cap evicts oldest-used chunks immediately and a higher cap waits for the next preload calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setCap(cap: number, transient: number): void {
    ///   this.split = split(cap); this.transient = transient;
    ///   this.ids?.setTransientBytes(transient); this.measure?.setTransientBytes(transient);
    ///   for (const store of this.lockStores.values()) { store.setTransientBytes(this.split.sortFloor); store.setCacheBytes(this.split.locksCache); }
    ///   this.applyStoreBudgets();
    ///   if (this.unsavedBytes() > this.split.unsaved) this.save();
    /// }
    /// ```
    pub fn set_cap(
        &mut self,
        cap: usize,
        transient: usize,
    ) -> io::Result<()> {
        // What:     Re-split the new resident cap into the store byte budgets.
        // Why:      Every share below must come from the new cap, never the old one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.split = split(cap);
        // ```
        self.split = cache_budget::split(cap);
        // What:     Store the transient sorting budget that goes with the new cap.
        // Why:      Later openings and saves use this figure instead of the old allowance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.transient = transient;
        // ```
        self.transient = transient;
        // What:     Give the `ids` store the new transient budget when it is open.
        // Why:      Batched lookups spill under the new allowance after the cap change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.ids?.setTransientBytes(transient);
        // ```
        if let Some(ids_store) = self.ids.as_mut() {
            ids_store.set_transient_bytes(transient);
        }
        // What:     Give the measurement store the new transient budget when it is open.
        // Why:      Batched measurement lookups spill under the new allowance after the cap change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.measure?.setTransientBytes(transient);
        // ```
        if let Some(measure_store) = self.measure.as_mut() {
            measure_store.set_transient_bytes(transient);
        }
        // What:     Give every open lock store the new locks share and sort-floor transient budget.
        // Why:      A lowered cap evicts lock chunks at once and the lock store stays inside its new split share.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const store of this.lockStores.values()) { store.setTransientBytes(this.split.sortFloor); store.setCacheBytes(this.split.locksCache); }
        // ```
        for store in self.lock_stores.values_mut() {
            store.set_transient_bytes(self.split.sort_floor);
            store.set_cache_bytes(self.split.locks_cache);
        }
        // What:     Recompute and apply the `ids` and measurement chunk-cache budgets.
        // Why:      This reworks the movement preload already made for the new cap so neither store keeps old room.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.applyStoreBudgets();
        // ```
        self.apply_store_budgets();
        // What:     Save queued records when they are over their new unsaved share.
        // Why:      A lower cap shrinks that share, and saving keeps the records instead of losing them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unsavedBytes() > this.split.unsaved) this.save();
        // ```
        if self.unsaved_bytes() > self.split.unsaved {
            self.save()?;
        }
        // What:     Report success after every store took its new size.
        // Why:      Callers treat an error from saving unsaved records as a failed cap change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `test_split` exposes the current cap split to unit tests.
    /// Why:
    ///     The cap-change tests compare each generation's split with `cache_budget::split` of its share.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// split: Split; // test-only read
    /// ```
    #[cfg(test)]
    pub(crate) fn test_split(&self) -> cache_budget::Split {
        // What:     Copy the copyable split value out for the test to inspect.
        // Why:      The test checks the whole split, not just its shares in isolation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.split;
        // ```
        return self.split;
    }

    /// What:
    ///     `test_held_bytes` sums the resident bytes of the open record and lock stores for tests.
    /// Why:
    ///     The cap-change tests check the total never exceeds the cap after each change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heldBytes(): number { return (ids?.heldBytes() ?? 0) + (measure?.heldBytes() ?? 0) + sum(lockStores.values().heldBytes()); }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_held_bytes(&self) -> usize {
        // What:     Sum the held bytes of the two record stores and every open lock store.
        // Why:      All of these chunk caches count toward the resident cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let total = (ids?.heldBytes() ?? 0) + (measure?.heldBytes() ?? 0);
        // for (const store of lockStores.values()) total += store.heldBytes();
        // return total;
        // ```
        let mut total: usize = 0;
        if let Some(ids_store) = self.ids.as_ref() {
            total += ids_store.held_bytes();
        }
        if let Some(measure_store) = self.measure.as_ref() {
            total += measure_store.held_bytes();
        }
        for store in self.lock_stores.values() {
            total += store.held_bytes();
        }
        return total;
    }

    /// What:
    ///     `test_measure_held_bytes` returns the open measurement store's held bytes for tests.
    /// Why:
    ///     The cap-change tests check the measurement store's page chunks force the new budget clamp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// measureHeldBytes(): number { return this.measure?.heldBytes() ?? 0; }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_measure_held_bytes(&self) -> usize {
        // What:     Read the measurement store's resident chunk bytes, or zero when locked.
        // Why:      The test compares this with the new cap's largest measurement budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.measure?.heldBytes() ?? 0;
        // ```
        return self
            .measure
            .as_ref()
            .map_or(0, |store| return store.held_bytes());
    }

    /// What:
    ///     `test_store_cache_bytes` returns the `ids` and measurement store cache sizes for tests.
    /// Why:
    ///     The cap-change tests verify both stores took their recomputed sizes at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeCacheBytes(): [number, number] { return [this.ids?.cacheBytes() ?? 0, this.measure?.cacheBytes() ?? 0]; }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_store_cache_bytes(&self) -> (usize, usize) {
        // What:     Read the configured cache bytes of the two record stores, or zero when locked.
        // Why:      The test compares them against the new split and preload movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [this.ids?.cacheBytes() ?? 0, this.measure?.cacheBytes() ?? 0];
        // ```
        let ids_bytes: usize = self
            .ids
            .as_ref()
            .map_or(0, |store| return store.cache_bytes());
        let measure_bytes: usize = self
            .measure
            .as_ref()
            .map_or(0, |store| return store.cache_bytes());
        return (ids_bytes, measure_bytes);
    }

    /// What:
    ///     `test_store_transient_bytes` returns the `ids` and measurement store transient budgets for tests.
    /// Why:
    ///     The cap-change tests verify the transient budget that goes with the cap reached both stores.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeTransientBytes(): [number, number] { return [this.ids?.transientBytes() ?? 0, this.measure?.transientBytes() ?? 0]; }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_store_transient_bytes(&self) -> (usize, usize) {
        // What:     Read the configured transient bytes of the two record stores, or zero when locked.
        // Why:      The test compares them against the transient budget passed with the new cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [this.ids?.transientBytes() ?? 0, this.measure?.transientBytes() ?? 0];
        // ```
        let ids_bytes: usize = self
            .ids
            .as_ref()
            .map_or(0, |store| return store.transient_bytes());
        let measure_bytes: usize = self
            .measure
            .as_ref()
            .map_or(0, |store| return store.transient_bytes());
        return (ids_bytes, measure_bytes);
    }

    /// What:
    ///     `test_measure_segments` returns the open measurement store's segment count for tests.
    /// Why:
    ///     The one-megabyte test checks that repeated saves triggered the automatic tier merge.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// measureSegments(): number { return this.measure?.segments() ?? 0; }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_measure_segments(&self) -> usize {
        // What:     Read the segment count from the open measurement store, or zero when locked.
        // Why:      The test compares it with the number of saves to prove merges ran.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.measure?.segments() ?? 0;
        // ```
        return self
            .measure
            .as_ref()
            .map_or(0, |store| return store.segments());
    }

    /// What:
    ///     `test_lock_cache_bytes` returns each open lock store's cache size for tests.
    /// Why:
    ///     The cap-change tests verify lock stores also took the new locks share.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockCacheBytes(): number[] { return [...this.lockStores.values()].map((store) => store.cacheBytes()); }
    /// ```
    #[cfg(test)]
    pub(crate) fn test_lock_cache_bytes(&self) -> Vec<usize> {
        // What:     Collect the configured cache bytes of every open lock store.
        // Why:      Every open lock store must take the recomputed locks share.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Array.from(this.lockStores.values(), (store) => store.cacheBytes());
        // ```
        let mut sizes: Vec<usize> = Vec::with_capacity(self.lock_stores.len());
        for store in self.lock_stores.values() {
            sizes.push(store.cache_bytes());
        }
        return sizes;
    }
}

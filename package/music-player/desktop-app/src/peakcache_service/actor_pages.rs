//! Page lookup operations of the peak-cache actor.
//!
//! What:
//! `impl ActorState` methods that look up requested paths page by page using the catalog's full-listing clusters,
//! plan wide-page read-ahead around the screen rows,
//! and report which paths already carry an exact cached decision.
//! Why:
//! the rows on screen come from one page read,
//! and a wide page prefetches only the folders of the rows asked for while leaving other actor work answered.
//! Page listing,
//! refresh,
//! and cluster construction live in `actor_page_listing.rs`.

/// Import the set type returned by exact-path queries.
use std::collections::HashSet;
/// Import the owned path type used by page lookups.
use std::path::PathBuf;
/// Import shared ownership for the unlock path slice.
use std::sync::Arc;
/// Import the cached decision and listed-file record shared with the cache crate.
use truepeak_core::{
    Decision,
    PrivacyCacheListed,
};
/// Import the actor state these operations extend.
use super::actor::ActorState;
/// Import the read-ahead step type and screen span helper the screen lookup plans with.
use super::read_ahead::{
    ReadAheadStep,
    screen_bounds,
};
/// Import the page lookup result and flag.
use super::PageLookup;

/// What:
///     `fn first_slot_of_pair(pair: (usize, usize)) -> usize` returns the page slot from a catalog page-and-row pair.
/// Why:
///     Grouping rows by page needs only the first field;
///     a named function keeps the map call free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstSlotOfPair = (pair: [number, number]): number => pair[0];
/// ```
pub(super) fn first_slot_of_pair(pair: (usize, usize)) -> usize {
    // What:     Return the first field, the page slot.
    // Why:      The row index is not needed when grouping by page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pair[0];
    // ```
    return pair.0;
}

/// Exact-path filtering over page lookups.
impl ActorState {
    /// What:
    ///     `pub(super) fn lookup_page(&mut self, paths: &[PathBuf], screen: bool) -> PageLookup` looks up requested
    ///     paths using each page's full-listing clusters,
    ///     grouped and prefetched one page at a time in request order.
    /// Why:
    ///     The rows on screen come from one page read and the rest of a fitting page stays cached;
    ///     a wide page prefetches only the folders of the rows asked for and plans two screens ahead and one behind
    ///     when `screen` is true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupPage(paths: string[]): PageLookup { ... }
    /// ```
    pub(super) fn lookup_page(
        &mut self,
        paths: &[PathBuf],
        screen: bool,
    ) -> PageLookup {
        if screen {
            self.read_ahead.clear_pending();
            // What:     Remember the first screen and request the idle preload only that once.
            // Why:      The design places preload after the first screen and a save, not after every scroll message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.gainFill.firstScreenSeen) { this.gainFill.firstScreenSeen = true; this.gainFill.preloadPending = true; }
            // ```
            if !self.gain_fill.first_screen_seen {
                self.gain_fill.first_screen_seen = true;
                self.gain_fill.preload_pending = true;
            }
        }
        #[cfg(test)]
        if screen {
            self.page_lookups += 1;
        }
        // What:     Remember whether the store can answer this lookup before any early return.
        // Why:      A locked or closed cache reports no decisions, and the controller leaves rows unchanged for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cacheAvailable = this.library !== null && this.unlocked;
        // ```
        let cache_available: bool = self.library.is_some() && self.unlocked;
        let mut planned_steps: Vec<ReadAheadStep> = Vec::new();
        // What:     Allocate one result slot per requested path, initially missing.
        // Why:      Every early return and every page group writes into the caller's exact path order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decisions: (Decision | null)[] = paths.map(() => null);
        // ```
        let mut decisions: Vec<Option<Decision>> = vec![None; paths.len()];
        // What:     Collect the rows that still need the store, with their listing and catalog position.
        // Why:      Dirty overlay hits answer immediately, and catalog rows carry the listing for page clusters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending: PendingRow[] = [];
        // ```
        /// What:
        ///     `struct PendingRow` holds one lookup row that still needs the store:
        ///     its request position,
        ///     path,
        ///     listing and optional catalog page and row index.
        /// Why:
        ///     Dirty hits are answered immediately,
        ///     while these rows are unlocked,
        ///     clustered and looked up by page.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// type PendingRow = { requestIndex: number; path: string; listed: PrivacyCacheListed; pageRow: [number, number] | null };
        /// ```
        struct PendingRow {
            /// Index in the caller's requested path list.
            request_index: usize,
            /// Absolute path for the unlock resolver and fallback listing.
            path: PathBuf,
            /// Listing metadata and relative folder components.
            listed: PrivacyCacheListed,
            /// Catalog page slot and row index when this path was scanned.
            page_row: Option<(usize, usize)>,
        }
        let mut pending: Vec<PendingRow> = Vec::with_capacity(paths.len());
        for (request_index, path) in paths.iter().enumerate() {
            let page_row: Option<(usize, usize)> = self.pages.row_of_path(path);
            let listed_option: Option<PrivacyCacheListed> = match page_row {
                Some((page_slot, row_index)) => {
                    Some(self.pages.page(page_slot).rows[row_index].listed.clone())
                }
                None => match self.refreshed_listings.get(path).cloned() {
                    Some(listed) => Some(listed),
                    None => crate::peakcache::listed_from_path(path),
                },
            };
            let Some(listed) = listed_option else {
                continue;
            };
            // What:     Serve a matching unsaved dirty decision before the store lookup.
            // Why:      Unsaved writes must be visible to the next lookup exactly as before.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const dirty = this.dirty.get(path);
            // if (dirty && dirty.size === listed.size && dirty.mtime === listed.mtime) { decisions[i] = dirty.decision; continue; }
            // ```
            if let Some((size, mtime_ns, decision)) = self.dirty.get(path)
                && *size == listed.size
                && *mtime_ns == listed.mtime_ns
            {
                decisions[request_index] = Some(*decision);
                continue;
            }
            pending.push(PendingRow {
                request_index,
                path: path.clone(),
                listed,
                page_row,
            });
        }
        if pending.is_empty() {
            // What:     Record the decisions answered from the dirty overlay or drop entries for vanished files.
            // Why:      Every page lookup fills the table so later starts read their gains from memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.recordLookupDecisions(paths, decisions, cacheAvailable);
            // ```
            self.record_lookup_decisions(paths, &decisions, cache_available);
            return PageLookup {
                decisions,
                whole_page: false,
                available: cache_available,
            };
        }
        // What:     Unlock the library using the pending rows' listings.
        // Why:      Clusters and store reads need the secret; passing the rows lets folder time locks open it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unlockPaths = pending.map((p) => p.path);
        // const unlockListed = pending.map((p) => p.listed);
        // if (!this.ensureUnlocked(unlockPaths, unlockListed)) return { decisions, wholePage: false };
        // ```
        let mut unlock_path_vec: Vec<PathBuf> = Vec::with_capacity(pending.len());
        let mut unlock_listed: Vec<PrivacyCacheListed> = Vec::with_capacity(pending.len());
        for row in &pending {
            unlock_path_vec.push(row.path.clone());
            unlock_listed.push(row.listed.clone());
        }
        let unlock_paths: Arc<[PathBuf]> = Arc::from(unlock_path_vec);
        if !self.ensure_unlocked(&unlock_paths, &unlock_listed) {
            // What:     Clear the table because the cache is locked and answered no decision.
            // Why:      A locked cache leaves the table empty and never records an unmeasured answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.recordLookupDecisions(paths, decisions, false);
            // ```
            self.record_lookup_decisions(paths, &decisions, false);
            return PageLookup {
                decisions,
                whole_page: false,
                available: false,
            };
        }
        // What:     Compute clusters for every catalog page touched by the pending rows.
        // Why:      A page's rows were listed in walk order, so its full-listing clusters are fixed before any row uses them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pageSlot of touchedPages) if (!this.ensurePageClusters(pageSlot)) return { decisions, wholePage: false };
        // ```
        let mut touched_pages: Vec<usize> = Vec::new();
        for row in &pending {
            if let Some((page_slot, _row_index)) = row.page_row
                && !touched_pages.contains(&page_slot)
            {
                touched_pages.push(page_slot);
            }
        }
        for page_slot in touched_pages {
            if !self.ensure_page_clusters(page_slot) {
                return PageLookup {
                    decisions,
                    whole_page: false,
                    available: cache_available,
                };
            }
        }
        // What:     Resolve each pending row's cluster key before borrowing the library for lookups.
        // Why:      Catalog rows read their page's cached cluster, while unscanned fallback rows use a one-row cluster.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clusters: (number | null)[] = pending.map((p) => this.clusterForPath(p.path, p.listed));
        // ```
        let mut pending_clusters: Vec<Option<u64>> = Vec::with_capacity(pending.len());
        for row in &pending {
            let cluster: Option<u64> = match row.page_row {
                Some((page_slot, row_index)) => {
                    self.pages.page(page_slot).clusters.get(row_index).copied()
                }
                None => {
                    if let Some(open_lib) = self.library.as_ref() {
                        let clusters: Vec<u64> =
                            open_lib.clusters(std::slice::from_ref(&row.listed));
                        clusters.first().copied()
                    } else {
                        None
                    }
                }
            };
            pending_clusters.push(cluster);
        }
        // What:     Group pending row positions by catalog page, keeping first-appearance order; fallback rows share one group.
        // Why:      Each group becomes one `lookup_with_fit` call so the prefetch is one page range read per page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups = new Map<number | null, number[]>();
        // pending.forEach((row, pos) => { const key = row.page_row ? row.page_row[0] : null; ... });
        // ```
        let mut group_keys: Vec<Option<usize>> = Vec::new();
        let mut group_members: Vec<Vec<usize>> = Vec::new();
        for (position, row) in pending.iter().enumerate() {
            let key: Option<usize> = row.page_row.map(first_slot_of_pair);
            let mut slot: Option<usize> = None;
            for (existing, candidate) in group_keys.iter().enumerate() {
                if *candidate == key {
                    slot = Some(existing);
                    break;
                }
            }
            let group_slot: usize = match slot {
                Some(existing) => existing,
                None => {
                    let created: usize = group_keys.len();
                    group_keys.push(key);
                    group_members.push(Vec::new());
                    created
                }
            };
            group_members[group_slot].push(position);
        }
        // What:     Start the whole-page flag true and turn it false when a page group exceeds one read.
        // Why:      The sweep only looks up the rest of a page when the screen lookup brought the page in whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let wholePage = true;
        // ```
        let mut whole_page: bool = true;
        for (group_index, members) in group_members.iter().enumerate() {
            let mut view: Vec<PrivacyCacheListed> = Vec::with_capacity(members.len());
            let mut clusters: Vec<u64> = Vec::with_capacity(members.len());
            let mut complete: bool = true;
            for &position in members {
                view.push(pending[position].listed.clone());
                match pending_clusters[position] {
                    Some(cluster) => clusters.push(cluster),
                    None => {
                        complete = false;
                        break;
                    }
                }
            }
            if !complete {
                whole_page = false;
                continue;
            }
            // What:     Look up this page group and keep its fit flag.
            // Why:      One call prefetches the page's records once and returns the rows from that cached read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [found, fit] = this.library.lookupWithFit(view, clusters);
            // wholePage &&= fit;
            // ```
            let outcome = match self.library.as_mut() {
                Some(lib) => lib.lookup_with_fit(&view, &clusters),
                None => continue,
            };
            match outcome {
                Ok((found, fit)) => {
                    whole_page = whole_page && fit;
                    for (local_index, &position) in members.iter().enumerate() {
                        if let Some(Some(track)) = found.get(local_index) {
                            decisions[pending[position].request_index] = track.measured;
                        }
                    }
                    if screen && let Some(page_slot) = group_keys[group_index] {
                        let mut page_rows: Vec<Option<(usize, usize)>> = Vec::with_capacity(members.len());
                        for &position in members {
                            page_rows.push(pending[position].page_row);
                        }
                        if let Some((screen_start, screen_end)) = screen_bounds(&page_rows, page_slot) {
                            let page_len: usize = self.pages.page(page_slot).rows.len();
                            planned_steps.extend(self.read_ahead.plan_visible(
                                page_slot,
                                screen_start,
                                screen_end,
                                page_len,
                                fit,
                            ));
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "peak cache page lookup failed");
                    whole_page = false;
                }
            }
        }
        if screen {
            self.read_ahead.set_pending(planned_steps);
        }
        // What:     Mirror this lookup's decisions into the gain table, dropping entries for paths with no decision.
        // Why:      The sweep already reads every page, so recording here fills the table without a second read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recordLookupDecisions(paths, decisions, cacheAvailable);
        // ```
        self.record_lookup_decisions(paths, &decisions, cache_available);
        return PageLookup {
            decisions,
            whole_page,
            available: cache_available,
        };
    }
    /// What:
    ///     `pub(super) fn known_paths(&mut self, paths: &[PathBuf]) -> HashSet<PathBuf>` returns the paths that
    ///     already carry a final non-estimate decision.
    /// Why:
    ///     Restore asks for the exact rows of the scanned queue;
    ///     the page lookup keeps the clusters consistent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// knownPaths(paths: string[]): Set<string> {
    ///   const exact = new Set<string>();
    ///   const result = this.lookupPage(paths);
    ///   result.decisions.forEach((decision, i) => { if (decision && decision.kind !== "probeEstimate") exact.add(paths[i]); });
    ///   return exact;
    /// }
    /// ```
    /// What:
    ///     `pub(super) fn decisions_for(&mut self, paths: &[PathBuf]) -> Vec<Option<Decision>>`
    ///     reads one decision per path in a single page-grouped lookup.
    /// Why:
    ///     carrying private-cache levels into the music folder reads thousands of paths
    ///     without one actor message or page lookup each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decisionsFor(paths: string[]): (Decision | null)[] { return this.lookupPage(paths).decisions; }
    /// ```
    pub(super) fn decisions_for(
        &mut self,
        paths: &[PathBuf],
    ) -> Vec<Option<Decision>> {
        // What:     Ask the page lookup once for every path.
        // Why:      the lookup groups by page and reads each chunk once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.lookupPage(paths).decisions;
        // ```
        return self.lookup_page(paths, false).decisions;
    }

    /// What:
    ///     `pub(super) fn is_unlocked(&self) -> bool` reports whether a secret opened the cache.
    /// Why:
    ///     the facts carry-over runs only when the private cache is open.
    pub(super) fn is_unlocked(&self) -> bool {
        return self.unlocked;
    }

    /// What:
    ///     `pub(super) fn known_paths(&mut self, paths)` returns paths with an exact decision.
    /// Why:
    ///     the sweep needs the exact paths.
    pub(super) fn known_paths(
        &mut self,
        paths: &[PathBuf],
    ) -> HashSet<PathBuf> {
        // What:     Build the result set that the caller checks by path.
        // Why:      The caller tests membership rather than position order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const exact = new Set<string>();
        // ```
        let mut exact: HashSet<PathBuf> = HashSet::new();
        // What:     Look up the requested paths as page-grouped rows, keeping their listing keys consistent.
        // Why:      A per-path lookup would miss clustered stat records and read more chunks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = this.lookupPage(paths);
        // ```
        let found = self.lookup_page(paths, false);
        // What:     Keep each path whose decision is final and non-estimate.
        // Why:      Only an exact measurement lets the sweep skip decoding that row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.decisions.forEach((decision, i) => { if (decision && decision.kind !== "probeEstimate") exact.add(paths[i]); });
        // ```
        for (index, candidate) in found.decisions.into_iter().enumerate() {
            if let Some(decision) = candidate
                && decision.kind != truepeak_core::DecisionKind::ProbeEstimate
                && let Some(path) = paths.get(index)
            {
                exact.insert(path.clone());
            }
        }
        return exact;
    }
}

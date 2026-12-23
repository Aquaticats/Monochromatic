//! Page listing and page lookup operations of the peak cache actor.
//!
//! What:
//! The page catalog stores rows reported as each folder completes,
//! derives each page's clusters from that listing,
//! and looks pages up one at a time.
//! Why:
//! Keeping these operations beside the actor state that owns the catalog avoids a second owner or lock.

/// Import the set type returned by exact-path queries.
use std::collections::HashSet;
/// Import the path types used by page listing rows and lookups.
use std::path::{
    Path,
    PathBuf,
};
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
fn first_slot_of_pair(pair: (usize, usize)) -> usize {
    // What:     Return the first field, the page slot.
    // Why:      The row index is not needed when grouping by page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pair[0];
    // ```
    return pair.0;
}

/// Page listing,
/// cluster,
/// and lookup operations over the actor state.
impl ActorState {
    /// What:
    ///     `pub(super) fn add_page_listing(&mut self, chunks)` appends one completed folder's per-page rows.
    /// Why:
    ///     The scan reports a folder's own files before its subfolders,
    ///     so rows arrive in walk order with each folder's minimum stat ID known as soon as its files are listed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addPageListing(chunks: PageListingChunk[]): void { this.pages.addChunks(chunks); }
    /// ```
    pub(super) fn add_page_listing(
        &mut self,
        chunks: Vec<crate::peakcache::pages::PageListingChunk>,
    ) {
        self.add_listing_chunks(chunks, false);
    }

    /// What:
    ///     `pub(super) fn add_rescan_listing(&mut self, chunks)` appends a rescan walk's folder rows and marks new
    ///     rows as changed.
    /// Why:
    ///     A newly found track needs its folder's locks rebuilt,
    ///     and a rescan must do that without a stat per track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addRescanListing(chunks: PageListingChunk[]): void { this.addListingChunks(chunks, true); }
    /// ```
    pub(super) fn add_rescan_listing(
        &mut self,
        chunks: Vec<crate::peakcache::pages::PageListingChunk>,
    ) {
        self.add_listing_chunks(chunks, true);
    }

    /// Append listing chunks and optionally mark new rows as changed.
    fn add_listing_chunks(
        &mut self,
        chunks: Vec<crate::peakcache::pages::PageListingChunk>,
        mark_new: bool,
    ) {
        // What:     Drop the table entry of every listed path whose fresh listing differs from the catalog's row,
        //           and of a new row when this listing came from a rescan walk.
        // Why:      A replaced file must miss the table instead of answering with the old file's gain;
        //           a rescan also gives a newly found file its fresh lock mark without a second stat.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const chunk of chunks) for (const row of chunk.rows) {
        //   const old = this.pages.listedOfPath(row.path);
        //   const changed = old ? (old.size !== row.listed.size || old.mtimeNs !== row.listed.mtimeNs || old.btimeNs !== row.listed.btimeNs) : markNew;
        //   if (changed) { this.relockChanged.add(row.path); this.forgetGain(row.path); }
        // }
        // ```
        for chunk in &chunks {
            for row in &chunk.rows {
                let old_fields: Option<(u64, i128, Option<i128>)> = self
                    .pages
                    .listed_of_path(&row.path)
                    .map(|old| return (old.size, old.mtime_ns, old.btime_ns));
                let changed: bool = match old_fields {
                    Some((size, mtime_ns, btime_ns)) => {
                        size != row.listed.size
                            || mtime_ns != row.listed.mtime_ns
                            || btime_ns != row.listed.btime_ns
                    }
                    None => mark_new,
                };
                if changed {
                    self.relock_changed.insert(row.path.clone());
                    self.forget_gain(&row.path);
                }
            }
        }
        self.pages.add_chunks(chunks);
    }

    /// What:
    ///     `pub(super) fn remove_listings(&mut self, paths)` drops catalog rows and gain entries for paths a rescan
    ///     no longer found.
    /// Why:
    ///     A removed track must not keep a page row,
    ///     cached cluster or gain entry after the walk no longer lists it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeListings(paths: string[]): void {
    ///   for (const path of this.pages.removePaths(paths)) {
    ///     this.refreshedListings.delete(path); this.dirty.delete(path);
    ///     this.relockChanged.add(path); this.relockedRows.delete(path); this.forgetGain(path);
    ///   }
    /// }
    /// ```
    pub(super) fn remove_listings(
        &mut self,
        paths: &[PathBuf],
    ) {
        let removed: Vec<PathBuf> = self.pages.remove_paths(paths);
        for path in removed {
            self.refreshed_listings.remove(&path);
            self.dirty.remove(&path);
            self.relock_changed.insert(path.clone());
            self.relocked_rows.remove(&path);
            self.forget_gain(&path);
        }
    }

    /// What:
    ///     `pub(super) fn fresh_listing_and_update_changed(&mut self, path)` returns the fresh listing and whether it
    ///     differs from the catalog row or the file disappeared.
    /// Why:
    ///     A watcher refresh must drop the gain-table entry of a replaced or removed file,
    ///     which needs the change flag beside the listing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// freshListingAndUpdateChanged(path: string): { listed: PrivacyCacheListed; changed: boolean } | null
    /// ```
    pub(super) fn fresh_listing_and_update_changed(
        &mut self,
        path: &Path,
    ) -> Option<(PrivacyCacheListed, bool)> {
        // What:     Read the current file's size, modified time and optional birth time from disk.
        // Why:      The scan listing may predate a replacement, and the fresh stat is what the row must use now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fresh = listedFromPath(path);
        // ```
        let fresh: PrivacyCacheListed = crate::peakcache::listed_from_path(path)?;
        // What:     Look up the catalog row for this path, if the current scan listed it.
        // Why:      An unscanned path needs no catalog update and falls back at lookup and write time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = this.pages.rowOfPath(path);
        // ```
        let Some((page_slot, row_index)) = self.pages.row_of_path(path) else {
            // What:     Report a change for a path the catalog never listed.
            // Why:      No stored listing can vouch that its gain belongs to the current file version.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { listed: fresh, changed: true };
            // ```
            return Some((fresh, true));
        };
        // What:     Compare the old row's size and modified time with the fresh stat.
        // Why:      Unchanged rows keep their cached page clusters; a changed row replaces its listing and invalidates them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = this.pages.page(pageSlot).rows[rowIndex];
        // if (row.listed.size !== fresh.size || row.listed.mtimeNs !== fresh.mtimeNs) { row.listed = fresh; page.clustersComputed = false; }
        // ```
        let old_size: u64 = self.pages.page(page_slot).rows[row_index].listed.size;
        let old_mtime: i128 = self.pages.page(page_slot).rows[row_index].listed.mtime_ns;
        let changed: bool = old_size != fresh.size || old_mtime != fresh.mtime_ns;
        if changed {
            let page = self.pages.page_mut(page_slot);
            page.rows[row_index].listed = fresh.clone();
            page.clusters_computed = false;
        }
        // What:     Return the fresh listing and the change flag. Tail expression.
        // Why:      The caller writes the stat and name records under this exact listing and knows whether to drop a gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { listed: fresh, changed };
        // ```
        return Some((fresh, changed));
    }

    /// What:
    ///     `pub(super) fn refresh_listings(&mut self, paths: &[PathBuf])` restats each named path and refreshes its
    ///     catalog listing when changed.
    /// Why:
    ///     A watcher refresh must not let an old scan listing or unsaved dirty decision answer for a replaced file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshListings(paths: string[]): void { for (const path of paths) this.freshListingAndUpdate(path); }
    /// ```
    pub(super) fn refresh_listings(
        &mut self,
        paths: &[PathBuf],
    ) {
        // What:     Refresh each named path's listing in place.
        // Why:      Only the paths the watcher reported may have changed; the rest of the scan listing stays trusted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of paths) this.freshListingAndUpdate(path);
        // ```
        for path in paths {
            match self.fresh_listing_and_update_changed(path) {
                Some((listed, true)) => {
                    self.refreshed_listings.insert(path.clone(), listed);
                    self.relock_changed.insert(path.clone());
                    self.forget_gain(path);
                }
                Some((listed, false)) => {
                    self.refreshed_listings.insert(path.clone(), listed);
                }
                None => {
                    self.refreshed_listings.remove(path);
                    self.relocked_rows.remove(path);
                    self.relock_changed.insert(path.clone());
                    self.forget_gain(path);
                }
            }
        }
    }

    /// What:
    ///     `pub(super) fn ensure_page_clusters(&mut self, page_slot: usize) -> bool` computes and caches one page's
    ///     cluster keys from its full listing when the library is unlocked.
    /// Why:
    ///     Cluster keys depend on the library secret and on the page's first folder minimum,
    ///     so they are derived once from the complete listing and shared by every lookup and write on that page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ensurePageClusters(pageSlot: number): boolean {
    ///   const page = this.pages.page(pageSlot);
    ///   if (page.clustersComputed) return true;
    ///   if (!this.library) return false;
    ///   page.clusters = this.library.clusters(page.rows.map((r) => r.listed));
    ///   page.clustersComputed = true;
    ///   return true;
    /// }
    /// ```
    pub(super) fn ensure_page_clusters(
        &mut self,
        page_slot: usize,
    ) -> bool {
        if self.pages.page(page_slot).clusters_computed {
            return true;
        }
        let mut listed: Vec<PrivacyCacheListed> = Vec::new();
        for row in &self.pages.page(page_slot).rows {
            listed.push(row.listed.clone());
        }
        let Some(lib) = self.library.as_ref() else {
            return false;
        };
        let clusters: Vec<u64> = lib.clusters(&listed);
        let page = self.pages.page_mut(page_slot);
        page.clusters = clusters;
        page.clusters_computed = true;
        return true;
    }

    /// What:
    ///     `pub(super) fn cluster_for_path(&mut self, path, listed) -> Option<u64>` returns the cluster key a path's
    ///     stat record uses,
    ///     from its page listing when known and from a one-row fallback view otherwise.
    /// Why:
    ///     Lookups and writes must derive the same stat record ID for a file even when the file was not in the scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clusterForPath(path: string, listed: PrivacyCacheListed): number | null {
    ///   const slot = this.pages.rowOfPath(path);
    ///   if (slot) { if (!this.ensurePageClusters(slot[0])) return null; return this.pages.page(slot[0]).clusters[slot[1]]; }
    ///   return this.library ? this.library.clusters([listed])[0] : null;
    /// }
    /// ```
    pub(super) fn cluster_for_path(
        &mut self,
        path: &Path,
        listed: &PrivacyCacheListed,
    ) -> Option<u64> {
        if let Some((page_slot, row_index)) = self.pages.row_of_path(path) {
            if !self.ensure_page_clusters(page_slot) {
                return None;
            }
            return self.pages.page(page_slot).clusters.get(row_index).copied();
        }
        let lib = self.library.as_ref()?;
        let clusters: Vec<u64> = lib.clusters(std::slice::from_ref(listed));
        return clusters.first().copied();
    }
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

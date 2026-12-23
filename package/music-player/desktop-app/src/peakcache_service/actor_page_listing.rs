//! In-memory page listing,
//! refresh,
//! and cluster operations of the peak-cache actor.
//!
//! What:
//! The actor's methods that append each completed folder's rows to the page catalog,
//! refresh and remove listed rows,
//! forget entries for files that changed or disappeared,
//! and compute each page's cluster keys once the library is unlocked.
//! Why:
//! a page's size+time records are clustered together from its full listing,
//! so lookups and writes must use the same page clusters;
//! keeping the catalog behind the single actor thread needs no lock.

/// Import the owned path type used by catalog rows and path lists.
use std::path::{
    Path,
    PathBuf,
};
/// Import the listed-file record shared with the cache crate.
use truepeak_core::PrivacyCacheListed;
/// Import the actor state these listing operations extend.
use super::actor::ActorState;

/// What:
///     `fn listing_fields(listed: &PrivacyCacheListed) -> (u64, i128, Option<i128>)` extracts the three metadata
///     fields that decide whether a fresh folder listing changed.
/// Why:
///     a named function replaces the closure that copied these fields per listed row,
///     preserving the size,
///     modified time,
///     and optional birth time comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listingFields = (listed: PrivacyCacheListed): [number, bigint, bigint | null] =>
///   [listed.size, listed.mtimeNs, listed.btimeNs];
/// ```
fn listing_fields(listed: &PrivacyCacheListed) -> (u64, i128, Option<i128>) {
    // What:     Copy the size, modified time, and optional birth time out of one listing.
    // Why:      The caller compares them with the row already held in the catalog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [listed.size, listed.mtimeNs, listed.btimeNs];
    // ```
    return (listed.size, listed.mtime_ns, listed.btime_ns);
}

/// Page listing,
/// refresh,
/// and cluster operations over the actor state.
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
                    .map(listing_fields);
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
        read: Option<PrivacyCacheListed>,
    ) -> Option<(PrivacyCacheListed, bool)> {
        // What:     `read?` takes the listing the sender read; `?` returns `None` at once when there was none.
        // Why:      The scan listing may predate a replacement, and a fresh stat is what the row must use now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read === undefined) return undefined; const fresh = read;
        // ```
        let fresh: PrivacyCacheListed = read?;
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
    ///     `pub(super) fn refresh_listings(&mut self, listed_now)` refreshes each named path's catalog listing from the
    ///     metadata its sender read.
    /// Why:
    ///     A watcher refresh must not let an old scan listing or unsaved dirty decision answer for a replaced file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshListings(paths: string[]): void { for (const path of paths) this.freshListingAndUpdate(path); }
    /// ```
    pub(super) fn refresh_listings(
        &mut self,
        listed_now: Vec<(PathBuf, Option<PrivacyCacheListed>)>,
    ) {
        // What:     Refresh each named path's listing in place.
        // Why:      Only the paths the watcher reported may have changed; the rest of the scan listing stays trusted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of paths) this.freshListingAndUpdate(path);
        // ```
        for (named, read) in listed_now {
            let path: &Path = named.as_path();
            match self.fresh_listing_and_update_changed(path, read) {
                Some((listed, true)) => {
                    self.refreshed_listings.insert(path.to_path_buf(), listed);
                    self.relock_changed.insert(path.to_path_buf());
                    self.forget_gain(path);
                }
                Some((listed, false)) => {
                    self.refreshed_listings.insert(path.to_path_buf(), listed);
                }
                None => {
                    self.refreshed_listings.remove(path);
                    self.relocked_rows.remove(path);
                    self.relock_changed.insert(path.to_path_buf());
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

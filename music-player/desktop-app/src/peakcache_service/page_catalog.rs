//! In-memory page listing catalog owned by the peak-cache actor.
//!
//! What:
//! `PageCatalog` appends each completed folder's listing rows to their page,
//! keeps one path-to-page lookup,
//! and caches each page's cluster keys once the library is unlocked.
//! Why:
//! a page's size+time records are clustered together from its full listing,
//! so lookups and writes must use the same page clusters;
//! keeping the catalog behind the single actor thread needs no lock.

/// Import the map and set types that find a page by identity and a row by path,
/// and name removed paths in one pass.
use std::collections::{
    HashMap,
    HashSet,
};
/// Import the path types of cache rows and lookups.
use std::path::{
    Path,
    PathBuf,
};

/// Import the page listing chunk types built from the scan.
use crate::peakcache::pages::PageListingChunk;
/// Import the listed-file record shared with the cache crate.
use truepeak_core::PrivacyCacheListed;

/// What:
///     `pub(super) struct PageRow` holds the `PrivacyCacheListed` the cache derives keys from.
/// Why:
///     Lookups and measurement writes need the exact listing for cluster and record IDs;
///     the path stays the map key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageRow = { listed: PrivacyCacheListed };
/// ```
pub(super) struct PageRow {
    /// Absolute path of the track this row lists.
    pub(super) path: PathBuf,
    /// Listing metadata and relative folder components the cache uses.
    pub(super) listed: PrivacyCacheListed,
}

/// What:
///     `pub(super) struct PageData` holds one page's rows in walk order and its cached clusters.
/// Why:
///     A page's clusters depend on the full page listing,
///     so they are computed once after the library opens
///     and reused by every row lookup and measurement write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageData = { rows: PageRow[]; clusters: number[]; clustersComputed: boolean };
/// ```
pub(super) struct PageData {
    /// Rows of this page in the walk order the scan reported them.
    pub(super) rows: Vec<PageRow>,
    /// Cluster key matching each row once `clusters_computed` is true.
    pub(super) clusters: Vec<u64>,
    /// Whether `clusters` was derived for the current rows.
    pub(super) clusters_computed: bool,
}

/// What:
///     `pub(super) struct PageCatalog` owns every page's listing rows and the path-to-row index the actor looks up.
/// Why:
///     The actor is the sole owner of this state,
///     so appending scan folder events and reading rows need no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PageCatalog {
///   pages: PageData[] = [];
///   pageSlots = new Map<string, number>();
///   rowOfPath = new Map<string, [number, number]>();
/// }
/// ```
pub(super) struct PageCatalog {
    /// Pages in first-appearance order,
    /// one per page identity.
    pages: Vec<PageData>,
    /// Page slot by page identity.
    page_slots: HashMap<String, usize>,
    /// `(page slot, row index)` of each known track path.
    row_of_path: HashMap<PathBuf, (usize, usize)>,
    /// What:
    ///     `generation` counts the changes to the catalog's rows.
    /// Why:
    ///     The gain fill skips rebuilding its startable preference when the same catalog is still listed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generation: number;
    /// ```
    generation: u64,
}

/// Listing and lookup operations over the pages of the current scan.
impl PageCatalog {
    /// What:
    ///     `pub(super) fn new() -> PageCatalog` starts an empty catalog.
    /// Why:
    ///     Each actor starts with no page listing until a folder scan reports its folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pageCatalog = () => ({ pages: [], pageSlots: new Map(), rowOfPath: new Map() });
    /// ```
    pub(super) fn new() -> PageCatalog {
        // What:     Construct the catalog with empty vectors and maps.
        // Why:      A fresh actor has no pages yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { pages: [], pageSlots: new Map(), rowOfPath: new Map() };
        // ```
        return PageCatalog {
            pages: Vec::new(),
            page_slots: HashMap::new(),
            row_of_path: HashMap::new(),
            // What:     Start the change count at zero for an empty catalog.
            // Why:      The first listed row then gives the catalog its first distinct generation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // generation: 0,
            // ```
            generation: 0,
        };
    }

    /// What:
    ///     `pub(super) fn clear(&mut self)` forgets every page row of the previous scan.
    /// Why:
    ///     A new folder open starts a new listing;
    ///     keeping old rows would mix two roots' pages and clusters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clear(): void { this.pages = []; this.pageSlots.clear(); this.rowOfPath.clear(); }
    /// ```
    pub(super) fn clear(&mut self) {
        self.pages.clear();
        self.page_slots.clear();
        self.row_of_path.clear();
        // What:     Count the cleared catalog as one more generation.
        // Why:      Cached startable preferences name the old pages and must not match the new listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.generation += 1;
        // ```
        self.generation = self.generation.wrapping_add(1);
    }

    /// How many tracks the catalog lists.
    /// `usize` is the unsigned integer of a collection's length (not `u64`,
    /// which `len` does not answer).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rowCount(): number { return this.rowOfPath.size; }
    /// ```
    pub(super) fn row_count(&self) -> usize {
        return self.row_of_path.len();
    }

    /// What:
    ///     `pub(super) fn generation(&self) -> u64` reports the count of catalog row changes.
    /// Why:
    ///     The gain fill compares it with the generation its startable preference was built from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generation(): number { return this.generation; }
    /// ```
    pub(super) fn generation(&self) -> u64 {
        // What:     Copy the change count out for the caller. Tail expression.
        // Why:      A value lets the gain fill remember which catalog its preference built from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.generation;
        // ```
        return self.generation;
    }

    /// What:
    ///     `pub(super) fn add_chunks(&mut self, chunks: Vec<PageListingChunk>)` appends completed-folder rows to
    ///     their pages in arrival order.
    /// Why:
    ///     `scan_stream` calls the listener after each folder's own files are sorted,
    ///     before its subfolders,
    ///     so each page's rows arrive in walk order and its first folder is complete first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addChunks(chunks: PageListingChunk[]): void {
    ///   for (const chunk of chunks) {
    ///     let pageSlot = this.pageSlots.get(chunk.identity);
    ///     if (pageSlot === undefined) { pageSlot = this.pages.length; this.pageSlots.set(chunk.identity, pageSlot); this.pages.push({ identity: chunk.identity, rows: [], clusters: [], clustersComputed: false }); }
    ///     for (const row of chunk.rows) {
    ///       const existing = this.rowOfPath.get(row.path);
    ///       if (existing) { this.pages[existing[0]].rows[existing[1]].listed = row.listed; continue; }
    ///       const rowIndex = this.pages[pageSlot].rows.length;
    ///       this.pages[pageSlot].rows.push({ path: row.path, listed: row.listed });
    ///       this.pages[pageSlot].clustersComputed = false;
    ///       this.rowOfPath.set(row.path, [pageSlot, rowIndex]);
    ///     }
    ///   }
    /// }
    /// ```
    pub(super) fn add_chunks(
        &mut self,
        chunks: Vec<PageListingChunk>,
    ) {
        // What:     Visit each page chunk produced from one completed folder.
        // Why:      A root folder may produce several page chunks (letter pages), while a subfolder produces one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const chunk of chunks) { ... }
        // ```
        for mut chunk in chunks {
            // What:     Find the existing page slot or create one for this page identity.
            // Why:      Subfolders of one top-level folder append to the same page; the first row's folder sets its key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let pageSlot = this.pageSlots.get(chunk.identity);
            // if (pageSlot === undefined) { pageSlot = this.pages.length; this.pageSlots.set(chunk.identity, pageSlot); this.pages.push({ identity: chunk.identity, rows: [], clusters: [], clustersComputed: false }); }
            // ```
            let page_slot: usize = match self.page_slots.get(&chunk.identity).copied() {
                Some(slot) => slot,
                None => {
                    let slot: usize = self.pages.len();
                    self.page_slots.insert(chunk.identity.clone(), slot);
                    self.pages.push(PageData {
                        rows: Vec::new(),
                        clusters: Vec::new(),
                        clusters_computed: false,
                    });
                    slot
                }
            };
            // What:     Append or refresh every row of this chunk on its page.
            // Why:          A repeated path without a fresh reset replaces its listing in place and keeps its row index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const row of chunk.rows) { ... }
            // ```
            // `std::mem::take` moves the rows out and leaves an empty list, so the chunk itself stays whole.
            for row in std::mem::take(&mut chunk.rows) {
                // What:     Check whether this path already has a row, which a refresh without a reset can produce.
                // Why:      Updating the existing row keeps the page's row order stable and avoids duplicate entries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const existing = this.rowOfPath.get(row.path);
                // if (existing) { this.pages[existing[0]].rows[existing[1]].listed = row.listed; continue; }
                // ```
                if let Some((existing_page, existing_row)) =
                    self.row_of_path.get(&row.path).copied()
                {
                    let old = &self.pages[existing_page].rows[existing_row].listed;
                    let changed: bool = old.size != row.listed.size
                        || old.mtime_ns != row.listed.mtime_ns
                        || old.btime_ns != row.listed.btime_ns;
                    if changed {
                        self.pages[existing_page].rows[existing_row].listed = row.listed;
                        self.pages[existing_page].clusters_computed = false;
                    }
                    continue;
                }
                // What:     Append the new row at the end of its page and record its index by path.
                // Why:      Lookups find the row, its listing, and its page in constant time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rowIndex = this.pages[pageSlot].rows.length;
                // this.pages[pageSlot].rows.push({ path: row.path, listed: row.listed });
                // this.pages[pageSlot].clustersComputed = false;
                // this.rowOfPath.set(row.path, [pageSlot, rowIndex]);
                // ```
                let row_index: usize = self.pages[page_slot].rows.len();
                self.pages[page_slot].rows.push(PageRow {
                    path: row.path.clone(),
                    listed: row.listed,
                });
                self.pages[page_slot].clusters_computed = false;
                self.row_of_path.insert(row.path, (page_slot, row_index));
                // What:     Count one more row in the catalog generation.
                // Why:      A new open-page row changes the keys the startable preference must cover.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.generation += 1;
                // ```
                self.generation = self.generation.wrapping_add(1);
            }
        }
    }

    /// What:
    ///     `pub(super) fn remove_paths(&mut self, paths) -> Vec<PathBuf>` removes every listed path from its page and
    ///     answers the paths it actually removed.
    /// Why:
    ///     A rescan that found a track gone must drop its catalog row so clusters and locks follow the current library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removePaths(paths: string[]): string[] {
    ///   const removedSet = new Set(paths); const touched = new Set<number>();
    ///   for (const p of paths) { const slot = this.rowOfPath.get(p); if (slot) touched.add(slot[0]); }
    ///   const removed: string[] = [];
    ///   for (const slot of touched) {
    ///     const page = this.pages[slot]; const before = page.rows.length;
    ///     page.rows = page.rows.filter((row) => { if (removedSet.has(row.path)) { removed.push(row.path); return false; } return true; });
    ///     if (page.rows.length !== before) { page.clustersComputed = false; page.rows.forEach((row, i) => this.rowOfPath.set(row.path, [slot, i])); }
    ///   }
    ///   for (const p of removed) this.rowOfPath.delete(p);
    ///   if (removed.length > 0) this.generation++;
    ///   return removed;
    /// }
    /// ```
    pub(super) fn remove_paths(
        &mut self,
        paths: &[PathBuf],
    ) -> Vec<PathBuf> {
        let removed_set: HashSet<&Path> = paths.iter().map(PathBuf::as_path).collect();
        let mut touched_pages: HashSet<usize> = HashSet::new();
        for path in paths {
            if let Some((page_slot, _row_index)) = self.row_of_path.get(path) {
                touched_pages.insert(*page_slot);
            }
        }
        let mut removed: Vec<PathBuf> = Vec::new();
        let mut page_updates: Vec<(usize, Vec<(PathBuf, usize)>)> = Vec::new();
        for page_slot in touched_pages {
            let page = &mut self.pages[page_slot];
            let before: usize = page.rows.len();
            // What:     Keep every row whose path is not removed, moving the others out in catalog order.
            // Why:      The page's row order must stay the walk order after removals.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept: PageRow[] = [];
            // for (const row of page.rows) { if (removedSet.has(row.path)) removed.push(row.path); else kept.push(row); }
            // page.rows = kept;
            // ```
            let mut kept: Vec<PageRow> = Vec::with_capacity(page.rows.len());
            for row in page.rows.drain(..) {
                if removed_set.contains(row.path.as_path()) {
                    removed.push(row.path.clone());
                } else {
                    kept.push(row);
                }
            }
            page.rows = kept;
            if page.rows.len() != before {
                page.clusters_computed = false;
                let mut rows: Vec<(PathBuf, usize)> = Vec::with_capacity(page.rows.len());
                for (row_index, row) in page.rows.iter().enumerate() {
                    rows.push((row.path.clone(), row_index));
                }
                page_updates.push((page_slot, rows));
            }
        }
        for (page_slot, rows) in page_updates {
            for (path, row_index) in rows {
                self.row_of_path.insert(path, (page_slot, row_index));
            }
        }
        for path in &removed {
            self.row_of_path.remove(path);
        }
        if !removed.is_empty() {
            self.generation = self.generation.wrapping_add(1);
        }
        return removed;
    }

    /// What:
    ///     `pub(super) fn row_of_path(&self, path: &Path) -> Option<(usize, usize)>` returns the page slot and row
    ///     index of a listed path.
    /// Why:
    ///     A lookup or write for a scanned track uses the catalog's listing and page clusters;
    ///     an unknown path
    ///     returns `None` so the actor can fall back to its own stat for tests and refresh-added files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rowOfPath(path: string): [number, number] | null { return this.rowOfPath.get(path) ?? null; }
    /// ```
    pub(super) fn row_of_path(
        &self,
        path: &Path,
    ) -> Option<(usize, usize)> {
        return self.row_of_path.get(path).copied();
    }

    /// What:
    ///     `pub(super) fn page(&self, slot: usize) -> &PageData` borrows one page by slot.
    /// Why:
    ///     The actor reads a page's rows and clusters after finding its slot by path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// page(slot: number): PageData { return this.pages[slot]!; }
    /// ```
    pub(super) fn page(
        &self,
        slot: usize,
    ) -> &PageData {
        return &self.pages[slot];
    }

    /// What:
    ///     `pub(super) fn has_page(&self, slot: usize) -> bool` reports whether one page slot still exists.
    /// Why:
    ///     A queued read-ahead row names its page by slot,
    ///     and a cleared catalog must not make the actor index a missing page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasPage(slot: number): boolean { return slot < this.pages.length; }
    /// ```
    pub(super) fn has_page(
        &self,
        slot: usize,
    ) -> bool {
        // What:     Return true when the slot is inside the pages vector.
        // Why:      The catalog stores pages densely in creation order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return slot < this.pages.length;
        // ```
        return slot < self.pages.len();
    }

    /// What:
    ///     `pub(super) fn page_mut(&mut self, slot: usize) -> &mut PageData` mutably borrows one page by slot.
    /// Why:
    ///     Cluster computation writes the page's cluster vector and marks it computed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pageMut(slot: number): PageData { return this.pages[slot]!; }
    /// ```
    pub(super) fn page_mut(
        &mut self,
        slot: usize,
    ) -> &mut PageData {
        return &mut self.pages[slot];
    }

    /// What:
    ///     `pub(super) fn all_rows(&self) -> Vec<(PathBuf, PrivacyCacheListed)>` copies every listed row's path and
    ///     listing in catalog order.
    /// Why:
    ///     The end-of-listing unlock fallback needs one full view for Opus locks and generation handling,
    ///     and a copied view keeps the catalog borrow out of the mutable library call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allRows(): [string, PrivacyCacheListed][] {
    ///   return this.pages.flatMap((page) => page.rows.map((row) => [row.path, row.listed]));
    /// }
    /// ```
    pub(super) fn all_rows(&self) -> Vec<(PathBuf, PrivacyCacheListed)> {
        // What:     Collect one path-and-listing pair per row across every page.
        // Why:      The fallback resolver indexes paths and listings by the same position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: [string, PrivacyCacheListed][] = [];
        // ```
        let mut out: Vec<(PathBuf, PrivacyCacheListed)> = Vec::new();
        // What:     Visit each page and each row of it in catalog order.
        // Why:      Every listed row belongs in the full view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const page of this.pages) for (const row of page.rows) out.push([row.path, row.listed]);
        // ```
        for page in &self.pages {
            for row in &page.rows {
                out.push((row.path.clone(), row.listed.clone()));
            }
        }
        return out;
    }

    /// What:
    ///     `pub(super) fn subtree_rows(&self, folder: &[String]) -> Vec<PrivacyCacheListed>` copies the listings of
    ///     every row whose folder lies at or below `folder`.
    /// Why:
    ///     A finished folder's time locks bind every file in its subtree,
    ///     and the catalog already holds each row's relative folder components.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// subtreeRows(folder: string[]): PrivacyCacheListed[] {
    ///   return this.allRows().filter(([, listed]) => startsWith(listed.folder, folder)).map(([, listed]) => listed);
    /// }
    /// ```
    pub(super) fn subtree_rows(
        &self,
        folder: &[String],
    ) -> Vec<PrivacyCacheListed> {
        // What:     Collect listings whose folder starts with the finished folder's components.
        // Why:      The cache computes this folder's lock members from exactly that subtree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: PrivacyCacheListed[] = [];
        // ```
        let mut out: Vec<PrivacyCacheListed> = Vec::new();
        // What:     Visit every page and row and keep rows inside the subtree.
        // Why:      A folder's subtree spans every page beneath it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const page of this.pages) for (const row of page.rows) {
        //   const f = row.listed.folder;
        //   if (f.length >= folder.length && folder.every((name, i) => f[i] === name)) out.push(row.listed);
        // }
        // ```
        for page in &self.pages {
            for row in &page.rows {
                let listed_folder: &[String] = &row.listed.folder;
                if listed_folder.len() < folder.len() || listed_folder[..folder.len()] != *folder {
                    continue;
                }
                out.push(row.listed.clone());
            }
        }
        return out;
    }

    /// What:
    ///     `pub(super) fn page_count(&self) -> usize` reports how many pages the current scan listed.
    /// Why:
    ///     The gain-table fill walks the catalog page by page and stops after the last page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pageCount(): number { return this.pages.length; }
    /// ```
    pub(super) fn page_count(&self) -> usize {
        // What:     Return the number of stored pages.
        // Why:      The walk's cursor compares against this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pages.length;
        // ```
        return self.pages.len();
    }

    /// What:
    ///     `pub(super) fn path_at(&self, page_slot: usize, row_index: usize) -> Option<&PathBuf>` borrows one row's path.
    /// Why:
    ///     The gain-table fill reads paths in catalog order without copying the whole listing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathAt(pageSlot: number, rowIndex: number): string | undefined { return this.pages[pageSlot]?.rows[rowIndex]?.path; }
    /// ```
    pub(super) fn path_at(
        &self,
        page_slot: usize,
        row_index: usize,
    ) -> Option<&PathBuf> {
        // What:     Look up the page and then the row, answering absence when either is missing.
        // Why:      The fill cursor may run past the end of the current listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pages[pageSlot]?.rows[rowIndex]?.path;
        // ```
        let page: &PageData = self.pages.get(page_slot)?;
        let row: &PageRow = page.rows.get(row_index)?;
        return Some(&row.path);
    }

    /// What:
    ///     `pub(super) fn listed_of_path(&self, path: &Path) -> Option<&PrivacyCacheListed>` borrows the listing of a
    ///     listed path.
    /// Why:
    ///     A fresh folder listing can be compared with the old row so a changed file drops its gain-table entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listedOfPath(path: string): PrivacyCacheListed | undefined {
    ///   const slot = this.rowOfPath.get(path); return slot ? this.pages[slot[0]].rows[slot[1]].listed : undefined;
    /// }
    /// ```
    pub(super) fn listed_of_path(
        &self,
        path: &Path,
    ) -> Option<&PrivacyCacheListed> {
        // What:     Find the row slot and borrow its stored listing.
        // Why:      The caller compares sizes and modified times before dropping a gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = this.rowOfPath.get(path); return slot ? this.pages[slot[0]].rows[slot[1]].listed : undefined;
        // ```
        let (page_slot, row_index) = self.row_of_path(path)?;
        let page: &PageData = self.pages.get(page_slot)?;
        let row: &PageRow = page.rows.get(row_index)?;
        return Some(&row.listed);
    }
}

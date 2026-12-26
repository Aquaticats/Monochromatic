//! Measurement updates,
//! view-change maintenance,
//! startable key derivation and row lookups for the Android actor's gain table.
//!
//! What:
//! These methods extend `ActorState` with table updates after a measurement or forget,
//! dropping stale entries and restarting the fill when a view's listing changed,
//! deriving the startable keys for pages and visible rows,
//! and looking up registered rows by address or index.
//! Why:
//! A measured or forgotten track must change the table at once,
//! and the startable preference must follow a view or page change without re-hashing unchanged rows.

/// Import the listed row type,
/// track key type and table key helper shared with both music player apps.
use truepeak_core::{
    PrivacyCacheListed,
    TrackGainKey,
    track_gain_key,
};

/// Import the registered view type used for direct old-versus-new listing comparison.
use crate::service_views::UnitView;

/// Import the cached page key type,
/// page cursor type and page slot from the gain table module.
use super::gain_table::{
    CachedPageKeys,
    PageCursor,
    PageSlot,
};

/// Import the actor state these operations extend.
use super::ActorState;

/// Report whether two listed rows describe the same file metadata.
fn same_listed_metadata(
    left: &PrivacyCacheListed,
    right: &PrivacyCacheListed,
) -> bool {
    return left.folder == right.folder
        && left.name == right.name
        && left.size == right.size
        && left.mtime_ns == right.mtime_ns
        && left.btime_ns == right.btime_ns;
}

/// Return the page identity carried by one fill cursor.
fn cursor_page(cursor: &PageCursor) -> String {
    return cursor.page.clone();
}

/// Gain-table update and key operations performed on the actor thread.
impl ActorState {
    /// Mark the cache-records preload due again after a save.
    pub(super) fn note_saved_for_gain_table(&mut self) {
        // What:     Set the preload flag so the next idle step calls preload again.
        // Why:      A save changes the records; preload runs after a save, not after every startable message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.preloadDue = true;
        // ```
        self.gain_table_fill.preload_due = true;
    }

    /// Replace one track's table entry after its measurement was written.
    pub(super) fn note_new_measurement(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        gain: f32,
        kind: truepeak_core::DecisionKind,
    ) {
        // What:     Resolve the track's address from the registered view, returning when no view names it.
        // Why:      The table key is made from the track's whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri = this.addressOf(unit, listed); if (uri === null) return;
        // ```
        let Some(uri) = self.address_of(unit, listed) else {
            return;
        };
        // What:     Record the new gain through the shared ranking under the key derived from the whole address.
        // Why:      A start reads this entry without waiting for the actor's next fill step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainRanking.record(this.gainTable, trackGainKey(uri), gain, kind, false);
        // ```
        self.gain_ranking.record(
            &mut self.gain_table,
            track_gain_key(&uri),
            gain,
            kind,
            false,
        );
    }

    /// Remove one track's table entry after its measurement was forgotten.
    pub(super) fn drop_gain_for_track(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) {
        // What:     Resolve the track's address from the registered view, returning when none.
        // Why:      The table key is made from the track's whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri = this.addressOf(unit, listed); if (uri === null) return;
        // ```
        let Some(uri) = self.address_of(unit, listed) else {
            return;
        };
        // What:     Remove the address's key from the table and the shared ranking.
        // Why:      Its old gain must answer not known from now on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainRanking.forget(this.gainTable, trackGainKey(uri));
        // ```
        self.gain_ranking
            .forget(&mut self.gain_table, track_gain_key(&uri));
    }

    /// Drop stale entries and restart the fill when a view's listing changed.
    pub(super) fn note_gain_table_view_changed(
        &mut self,
        unit: &str,
        old_view: Option<&UnitView>,
    ) {
        // What:     Collect the keys of old rows whose file is gone, changed, or moved page.
        // Why:      A replaced, removed, or re-paged file must lose its stale gain.
        //           Comparing the old view directly with the new one copies no rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stale = oldViewRows.filter((row) => {
        //   const now = view.lookupUri(row.uri); return !now || !sameListed(row.listed, now.listed) || now.page !== row.page;
        // }).map((row) => trackGainKey(row.uri));
        // ```
        let mut stale: Vec<TrackGainKey> = Vec::new();
        if let Some(old) = old_view {
            for index in 0..old.listed.len() {
                // What:     Read the old row's address, metadata, and page at this index.
                // Why:      A malformed old row cannot be compared and makes no stale key by itself.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [uri, listed, page] = [old.uris[index], old.listed[index], old.pageOfIndex(index)];
                // if (uri === undefined || listed === undefined || page === undefined) continue;
                // ```
                let (Some(old_uri), Some(old_listed), Some(old_page)) = (
                    old.uris.get(index),
                    old.listed.get(index),
                    old.page_of_index(index),
                ) else {
                    continue;
                };
                // What:     Find the old row in the new view and check whether file metadata and page stayed equal.
                // Why:      Only a gone, changed, or re-paged file needs its old gain removed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const now = view.indexOfUri(oldUri);
                // const unchanged = now !== undefined && sameListed(oldListed, view.listed[now]) && view.pageOfIndex(now) === oldPage;
                // ```
                let mut same_file: bool = false;
                let unchanged: bool = match self.views.get(unit) {
                    Some(view) => match view.index_of_uri(old_uri) {
                        Some(now_index) => {
                            match (view.listed.get(now_index), view.page_of_index(now_index)) {
                                (Some(listed), Some(page)) => {
                                    same_file = same_listed_metadata(old_listed, listed);
                                    same_file && old_page == page
                                }
                                _ => false,
                            }
                        }
                        None => false,
                    },
                    None => false,
                };
                // What:     Add the old row's key to the stale list when it is not unchanged.
                // Why:      The table removes only these keys and keeps every unchanged track's gain.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!unchanged) stale.push(trackGainKey(oldUri));
                // ```
                if !unchanged {
                    // A file that only moved to another page keeps the level the music folder gave:
                    // the table is the only place that level is held, and nothing gives it again.
                    let key: TrackGainKey = track_gain_key(old_uri);
                    if !same_file
                        || !self
                            .gain_ranking
                            .keeps_missing_decision(&self.gain_table, key)
                    {
                        stale.push(key);
                    }
                }
            }
        }
        // What:     Remove each stale key still in the table.
        // Why:      A replaced or removed track stops answering its old gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of stale) if (this.gainTableReader.gain(key) !== undefined) this.gainTable.remove(key);
        // ```
        for key in stale {
            if self.gain_table_reader.gain(key).is_some() {
                self.gain_table.remove(key);
            }
        }
        // What:     Decide whether the view's listing changed at all, including row order and pages.
        // Why:      An identical re-registration must not restart the library walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = !oldView || view.listed.length !== oldView.listed.length || view.rows.some((row, i) => row !== oldView.rowAt(i));
        // ```
        let changed: bool = match (old_view, self.views.get(unit)) {
            (Some(old), Some(view)) => {
                if view.listed.len() != old.listed.len() {
                    true
                } else {
                    let mut any_changed: bool = false;
                    for index in 0..view.listed.len() {
                        let (Some(uri), Some(listed), Some(page)) = (
                            view.uris.get(index),
                            view.listed.get(index),
                            view.page_of_index(index),
                        ) else {
                            any_changed = true;
                            break;
                        };
                        let (Some(old_uri), Some(old_listed), Some(old_page)) = (
                            old.uris.get(index),
                            old.listed.get(index),
                            old.page_of_index(index),
                        ) else {
                            any_changed = true;
                            break;
                        };
                        if uri != old_uri
                            || page != old_page
                            || !same_listed_metadata(old_listed, listed)
                        {
                            any_changed = true;
                            break;
                        }
                    }
                    any_changed
                }
            }
            (None, Some(view)) => !view.listed.is_empty(),
            (_, None) => false,
        };
        if !changed {
            return;
        }
        // What:     Invalidate the two named pages' cached startable keys after the listing changed.
        // Why:      Their row addresses or pages may have changed, so refresh derives them again once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.playingPageKeys = null; this.fill.openPageKeys = null;
        // ```
        self.gain_table_fill.playing_page_keys = None;
        self.gain_table_fill.open_page_keys = None;
        // What:     Restart the affected view's walk and the priority fill for the new listing.
        // Why:      The walk runs again only when a listing changed or the cache was locked in between.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.viewCursors.set(unit, 0); this.fill.libraryWalkDone = false;
        // this.fill.visitedPriority.clear();
        // page cursors restart; visible cursors = 0; this.refreshStartableKeys();
        // ```
        self.gain_table_fill.view_cursors.insert(unit.to_owned(), 0);
        self.gain_table_fill.library_walk_done = false;
        self.gain_table_fill.visited_priority.clear();
        if let Some(cursor) = self.gain_table_fill.playing.as_mut() {
            cursor.restart();
        }
        if let Some(cursor) = self.gain_table_fill.open.as_mut() {
            cursor.restart();
        }
        self.gain_table_fill.visible_page_cursor = 0;
        self.gain_table_fill.visible_search_cursor = 0;
        self.refresh_startable_keys();
    }

    /// Keep or rebuild one named page's cached startable keys for its current page identity.
    fn update_page_startable_keys(
        &mut self,
        slot: PageSlot,
    ) {
        // What:     Read the page identity carried by this slot's cursor.
        // Why:      A cursor for the same page keeps its cached keys while a new page needs new ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = (slot === 'playing' ? this.fill.playing : this.fill.open)?.page ?? null;
        // ```
        let page_name: Option<String> = match slot {
            PageSlot::Playing => self.gain_table_fill.playing.as_ref().map(cursor_page),
            PageSlot::Open => self.gain_table_fill.open.as_ref().map(cursor_page),
        };
        // What:     Drop the cached keys when this slot names no page.
        // Why:      An absent page contributes no keys to the startable preference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page === null) { this.fill[slot + 'PageKeys'] = null; return; }
        // ```
        let Some(page) = page_name else {
            match slot {
                PageSlot::Playing => self.gain_table_fill.playing_page_keys = None,
                PageSlot::Open => self.gain_table_fill.open_page_keys = None,
            }
            return;
        };
        // What:     Check whether the cached keys already belong to this page identity.
        // Why:      A same-page scroll reuses the whole cached key list without hashing any row again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cached = slot === 'playing' ? this.fill.playingPageKeys : this.fill.openPageKeys;
        // const matches = cached !== null && cached.page === page;
        // ```
        let cached_matches: bool = match slot {
            PageSlot::Playing => match self.gain_table_fill.playing_page_keys.as_ref() {
                Some(cached) => cached.page == page,
                None => false,
            },
            PageSlot::Open => match self.gain_table_fill.open_page_keys.as_ref() {
                Some(cached) => cached.page == page,
                None => false,
            },
        };
        if cached_matches {
            return;
        }
        // What:     Derive and cache every key of this page from the registered views' row positions.
        // Why:      Hashing runs once per page identity or listing change, never once per scroll.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keys = this.buildPageStartableKeys(page);
        // this.fill[slot + 'PageKeys'] = { page, keys };
        // ```
        let keys: Vec<TrackGainKey> = self.build_page_startable_keys(&page);
        let cached: CachedPageKeys = CachedPageKeys {
            page,
            keys,
        };
        match slot {
            PageSlot::Playing => self.gain_table_fill.playing_page_keys = Some(cached),
            PageSlot::Open => self.gain_table_fill.open_page_keys = Some(cached),
        }
    }

    /// Derive table keys for every registered row of one named page.
    fn build_page_startable_keys(
        &mut self,
        page: &str,
    ) -> Vec<TrackGainKey> {
        // What:     Reserve the output list and count the keys this build derives for the host test.
        // Why:      The count exposes how many page keys a message or scroll hashes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keys: Uint8Array[] = []; let built = 0;
        // ```
        let mut keys: Vec<TrackGainKey> = Vec::new();
        #[cfg(test)]
        let mut built: usize = 0;
        // What:     Visit every registered view's row positions for this page.
        // Why:      A view without this page contributes nothing and the rest keep their rows' keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const view of this.views.values()) { const rows = view.pageRows(page); if (!rows) continue; ... }
        // ```
        for view in self.views.values() {
            let Some(rows) = view.page_rows(page) else {
                continue;
            };
            for position in rows {
                // What:     Read the row's address at this page position when present.
                // Why:      A malformed view contributes no key for a missing address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const uri = view.uris[position];
                // ```
                let Some(uri) = view.uris.get(*position) else {
                    continue;
                };
                // What:     Derive the eight-byte table key and add it to this page's list.
                // Why:      The table's startable preference keeps every page row's track before the library.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // keys.push(trackGainKey(uri)); built++;
                // ```
                keys.push(track_gain_key(uri));
                #[cfg(test)]
                {
                    built += 1;
                }
            }
        }
        #[cfg(test)]
        {
            self.startable_keys_built += built;
        }
        // What:     Return the derived keys for the page cache.
        // Why:      The caller stores them under the page identity for later messages to reuse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return keys;
        // ```
        return keys;
    }

    /// Give the table the sorted keys of the tracks that can start next.
    pub(super) fn refresh_startable_keys(&mut self) {
        // What:     Update each named page's cached keys and combine them with the cached saved and Search keys.
        // Why:      At the bound the table keeps these tracks before the rest of the library,
        //           and a scroll on the same page derives no new page keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.updatePageStartableKeys('playing'); this.updatePageStartableKeys('open');
        // const keys = [...savedKey, ...playingPageKeys, ...openPageKeys, ...searchKeys];
        // this.gainTable.setStartableKeys(keys);
        // ```
        self.update_page_startable_keys(PageSlot::Playing);
        self.update_page_startable_keys(PageSlot::Open);
        // What:     Start the combined preference with the saved track's key when one exists.
        // Why:      Then append the two page caches and visible Search keys in priority order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keys: Uint8Array[] = [];
        // ```
        let mut keys: Vec<TrackGainKey> = Vec::new();
        if let Some(saved_key) = self.gain_table_fill.saved_key {
            keys.push(saved_key);
        }
        // What:     Append the playing page's cached keys when its cursor names a page.
        // Why:      The playing folder's tracks stay preferred at the bound without re-hashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (playingPageKeys) keys.push(...playingPageKeys.keys);
        // ```
        if let Some(cached) = self.gain_table_fill.playing_page_keys.as_ref() {
            keys.extend_from_slice(&cached.keys);
        }
        // What:     Append the open page's cached keys when its cursor names a page.
        // Why:      The open page's rows, including the visible screen rows, stay preferred without re-hashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (openPageKeys) keys.push(...openPageKeys.keys);
        // ```
        if let Some(cached) = self.gain_table_fill.open_page_keys.as_ref() {
            keys.extend_from_slice(&cached.keys);
        }
        // What:     Append the cached visible Search row keys.
        // Why:      Search results on screen stay preferred and their keys change only when the visible list does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // keys.push(...searchKeys);
        // ```
        keys.extend_from_slice(&self.gain_table_fill.search_keys);
        // What:     Publish the combined startable preference to the gain table.
        // Why:      The table consults this sorted list when its bound evicts entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.setStartableKeys(keys);
        // ```
        self.gain_table.set_startable_keys(&keys);
    }

    /// Return the registered track address for one metadata row.
    fn address_of(
        &self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) -> Option<String> {
        // What:     Look up the view and the row's index, then clone its registered address.
        // Why:      The returned string outlives the immutable borrow of the view map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = this.views.get(unit); if (!view) return null;
        // const index = view.indexOf(listed); return index === undefined ? null : view.uris[index] ?? null;
        // ```
        let view = self.views.get(unit)?;
        let index = view.index_of(listed)?;
        return view.uris.get(index).cloned();
    }

    /// Find the unit and row index naming one track address in the registered views.
    pub(super) fn locate_address(
        &self,
        address: &str,
    ) -> Option<(String, usize)> {
        // What:     Search each registered view by its URI index map.
        // Why:      A view already indexes every address it registered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, view] of this.views) { const index = view.indexOfUri(address);
        //   if (index !== undefined) return [unit, index]; } return null;
        // ```
        for (unit, view) in &self.views {
            if let Some(index) = view.index_of_uri(address) {
                return Some((unit.clone(), index));
            }
        }
        return None;
    }

    /// Clone one registered row's address and metadata.
    pub(super) fn row_at(
        &self,
        unit: &str,
        index: usize,
    ) -> Option<(String, PrivacyCacheListed)> {
        // What:     Read the view's address and metadata at the index, returning absent when either is missing.
        // Why:      A malformed view with unequal lists contributes no row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = this.views.get(unit); const uri = view?.uris[index]; const listed = view?.listed[index];
        // return uri === undefined || listed === undefined ? null : [uri, listed];
        // ```
        let view = self.views.get(unit)?;
        let uri = view.uris.get(index)?;
        let listed = view.listed.get(index)?;
        return Some((uri.clone(), listed.clone()));
    }

    /// Swap the table for a directly bounded one in a test.
    #[cfg(test)]
    pub(crate) fn replace_gain_table_for_test(
        &mut self,
        max_entries: usize,
    ) {
        // What:     Replace writer and reader with a new table of the requested entry capacity.
        // Why:      The test's writes go through the same production write path at its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable = GainsOfTracksHeldInMemory.withEntryCapacity(maxEntries);
        // this.gainTableReader = this.gainTable.reader();
        // ```
        self.gain_table =
            truepeak_core::GainsOfTracksHeldInMemory::with_entry_capacity(max_entries);
        self.gain_table_reader = self.gain_table.reader();
        // What:     Re-apply the startable keys to the new table.
        // Why:      The test's startable request expects the replacement table to prefer those tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refreshStartableKeys();
        // ```
        self.refresh_startable_keys();
    }
}

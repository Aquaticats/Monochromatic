//! Filling and maintaining the Android cache actor's in-memory table of track gains.
//!
//! What:
//! `GainTableFill` records how far the actor has filled the table,
//! and the methods here drive one idle step at a time:
//! the saved track,
//! the playing folder and open page by name,
//! only the visible rows the player sent,
//! then the cache-records preload,
//! then the rest of the library in bounded slices.
//! Why:
//! A track start reads the table without waiting for the actor,
//! while other requests must still be answered between fill slices;
//! a startable message names pages instead of copying them and never restarts a filled page.

/// Import the hash map that holds each view's walk cursor and each named page's row cache state.
use std::collections::HashMap;
/// Import the set used to remember priority keys already visited in this fill round.
use std::collections::HashSet;

/// Import the table types and key derivation shared with both music player apps.
use truepeak_core::{
    PreloadOutcome,
    PrivacyCacheListed,
    TrackGainKey,
    cache_flow::Track,
    track_gain_key,
};

/// Import the startable message and the actor state these operations extend.
use crate::service::StartableRequest;
/// Import the registered view type used for direct old-versus-new listing comparison.
use crate::service_views::UnitView;
use super::{
    ActorState,
    dirty_key,
    track_measured,
};

/// Number of tracks filled in one idle slice of the table.
/// What:
///     `pub(super) const FILL_SLICE_TRACKS: usize = 1024;` bounds one slice's rows visited,
/// lookups,
/// and batched write.
/// Why:
///     The shared table's million-key measurement fills in slices of this same size,
///     and one slice is small enough that a queued request is answered before the next slice runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL_SLICE_TRACKS = 1024;
/// ```
pub(super) const FILL_SLICE_TRACKS: usize = 1024;

/// What:
///     `struct PageCursor` holds the next row of one named page to visit while filling its page.
/// Why:
///     A page can be larger than one slice;
///     the cursor resolves its rows through the views' page indexes
///     without the player sending the page's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageCursor = { page: string; unitCursor: number; rowCursor: number; done: boolean };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct PageCursor {
    /// Page identity the cursor walks.
    pub(crate) page: String,
    /// Index in the sorted unit names of the next unit to visit.
    pub(crate) unit_cursor: usize,
    /// Position inside the current unit's page row list.
    pub(crate) row_cursor: usize,
    /// True once every unit's rows of the page were visited.
    pub(crate) done: bool,
}

/// Construction of a page cursor at the start of its page.
impl PageCursor {
    /// Create a cursor at the first unit's first row.
    fn new(page: String) -> PageCursor {
        return PageCursor {
            page,
            unit_cursor: 0,
            row_cursor: 0,
            done: false,
        };
    }

    /// Move the same page's cursor back to its start after a listing or lock change.
    pub(super) fn restart(&mut self) {
        self.unit_cursor = 0;
        self.row_cursor = 0;
        self.done = false;
    }
}

/// One named page's cached startable keys.
/// What:
///     `struct CachedPageKeys` pairs the page identity with the table keys derived from its rows.
/// Why:
///     A scroll on the same page reuses these keys instead of hashing every row on the page again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedPageKeys = { page: string; keys: Uint8Array[] };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct CachedPageKeys {
    /// Page identity the keys were derived for.
    pub(crate) page: String,
    /// Track keys of every row belonging to that page.
    pub(crate) keys: Vec<TrackGainKey>,
}

/// What:
///     `pub(crate) struct GainTableFill` holds the progress of filling the table after the first screen.
///     It holds the saved track and its cached key,
///     the playing and open page cursors and their cached keys,
///     the visible-row lists with their cursors and Search keys,
///     priority keys already visited this round,
///     the cache-records preload state,
///     each view's library walk cursor,
///     and whether the one per-launch fill line was logged.
/// Why:
///     The actor fills one slice per idle step and keeps every request between them answered;
///     one state value says what work remains without touching the table itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GainTableFill = {
///   saved: string | null; savedKey: Uint8Array | null;
///   playing: PageCursor | null; open: PageCursor | null;
///   playingPageKeys: CachedPageKeys | null; openPageKeys: CachedPageKeys | null;
///   visiblePage: string[]; visiblePageCursor: number;
///   visibleSearch: string[]; visibleSearchCursor: number; searchKeys: Uint8Array[];
///   visitedPriority: Set<string>;
///   firstScreenSeen: boolean; preloadDue: boolean; preloadRan: boolean;
///   viewCursors: Map<string, number>; libraryWalkDone: boolean; logged: boolean;
/// };
/// ```
pub(crate) struct GainTableFill {
    /// Saved or selected track address that can start next.
    pub(crate) saved: Option<String>,
    /// Cached key of the saved track,
    /// refreshed only when that address changes.
    pub(crate) saved_key: Option<TrackGainKey>,
    /// Cursor over the playing folder page's rows.
    pub(crate) playing: Option<PageCursor>,
    /// Cached keys of the playing page's rows.
    pub(crate) playing_page_keys: Option<CachedPageKeys>,
    /// Cursor over the open page's rows.
    pub(crate) open: Option<PageCursor>,
    /// Cached keys of the open page's rows.
    pub(crate) open_page_keys: Option<CachedPageKeys>,
    /// Visible open-page track addresses sent by the player,
    /// at most one screenful.
    pub(crate) visible_page: Vec<String>,
    /// Next visible open-page address to visit.
    pub(crate) visible_page_cursor: usize,
    /// Visible Search result addresses sent by the player,
    /// at most one screenful.
    pub(crate) visible_search: Vec<String>,
    /// Next visible Search address to visit.
    pub(crate) visible_search_cursor: usize,
    /// Cached keys of the visible Search rows,
    /// refreshed only when that list changes.
    pub(crate) search_keys: Vec<TrackGainKey>,
    /// Keys of priority tracks already visited in this fill round,
    /// hit or miss.
    pub(crate) visited_priority: HashSet<TrackGainKey>,
    /// Whether the first screen's startable message or page read arrived.
    pub(crate) first_screen_seen: bool,
    /// Whether an idle preload slice is due now.
    pub(crate) preload_due: bool,
    /// Whether the cache-records preload finished its first pass.
    pub(crate) preload_ran: bool,
    /// Next unfilled position in each registered unit view's file list.
    pub(crate) view_cursors: HashMap<String, usize>,
    /// Whether the current listing's rest-of-library walk finished.
    pub(crate) library_walk_done: bool,
    /// Whether the one per-launch fill log line has been written.
    pub(crate) logged: bool,
}

/// Construction of the fill progress state.
impl GainTableFill {
    /// Create a fill state with no work until the first screen arrives.
    pub(crate) fn new() -> GainTableFill {
        return GainTableFill {
            saved: None,
            saved_key: None,
            playing: None,
            playing_page_keys: None,
            open: None,
            open_page_keys: None,
            visible_page: Vec::new(),
            visible_page_cursor: 0,
            visible_search: Vec::new(),
            visible_search_cursor: 0,
            search_keys: Vec::new(),
            visited_priority: HashSet::new(),
            first_screen_seen: false,
            preload_due: false,
            preload_ran: false,
            view_cursors: HashMap::new(),
            library_walk_done: false,
            logged: false,
        };
    }
}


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

/// Gain-table operations performed on the actor thread.
impl ActorState {
    /// What:
    ///     `pub(crate) fn set_startable_request(&mut self, request: StartableRequest)` records the player's
    ///     saved track,
    ///     named pages,
    ///     and visible rows,
    ///     and queues only unfilled priority work.
    /// Why:
    ///     Every scroll and start sends one constant-size message naming pages plus visible rows;
    ///     a page already in the table is not looked up again,
    ///     and a repeated message never restarts filling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableRequest(request: StartableRequest): void {
    ///   this.fill.saved = request.saved;
    ///   this.updatePageCursor('playing', request.playingPage);
    ///   this.updatePageCursor('open', request.openPage);
    ///   this.updateVisibleRows('page', request.visiblePage);
    ///   this.updateVisibleRows('search', request.visibleSearch);
    ///   this.refreshStartableKeys();
    ///   this.noteFirstScreen();
    /// }
    /// ```
    pub(crate) fn set_startable_request(
        &mut self,
        request: StartableRequest,
    ) {
        // What:     Remember the saved track address and note whether it differs from the previous one.
        // Why:      Only a changed saved track needs a new key; a repeated or scrolled message reuses the cached key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addressChanged = this.fill.saved !== request.saved;
        // this.fill.saved = request.saved;
        // ```
        let address_changed: bool = self.gain_table_fill.saved != request.saved;
        self.gain_table_fill.saved = request.saved;
        // What:     Re-derive the saved track's key only when its address changed.
        // Why:      The table's startable preference keeps its old saved key across scrolls without re-hashing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (addressChanged) this.fill.savedKey = this.fill.saved === null ? null : trackGainKey(this.fill.saved);
        // ```
        if address_changed {
            // What:     Derive one key from the new saved address when one exists.
            // Why:      The saved key follows the new address while no saved track clears it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nextKey = this.fill.saved === null ? null : trackGainKey(this.fill.saved);
            // ```
            #[cfg(test)]
            {
                if self.gain_table_fill.saved.is_some() {
                    self.startable_keys_built += 1;
                }
            }
            self.gain_table_fill.saved_key = self
                .gain_table_fill
                .saved
                .as_deref()
                .map(track_gain_key);
        }
        // What:     Keep the playing page cursor when its page identity is unchanged, otherwise restart it.
        // Why:      Scrolling the same page must not walk its already visited rows again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // updatePage('playing', request.playingPage);
        // updatePage('open', request.openPage);
        // ```
        self.update_page_cursor(PageSlot::Playing, request.playing_page);
        self.update_page_cursor(PageSlot::Open, request.open_page);
        // What:     Replace each visible-row list only when the player sent a different list.
        // Why:      Repeating the same screen costs no lookup because the cursor stays where it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!sameList(this.fill.visiblePage, request.visiblePage)) { this.fill.visiblePage = request.visiblePage; this.fill.visiblePageCursor = 0; }
        // if (!sameList(this.fill.visibleSearch, request.visibleSearch)) { this.fill.visibleSearch = request.visibleSearch; this.fill.visibleSearchCursor = 0; }
        // ```
        self.update_visible_list(VisibleList::Page, request.visible_page);
        self.update_visible_list(VisibleList::Search, request.visible_search);
        // What:     Give the table the current sorted startable keys and mark the first screen seen.
        // Why:      At the bound these tracks stay first, and the first screen schedules the one preload pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refreshStartableKeys(); this.noteFirstScreen();
        // ```
        self.refresh_startable_keys();
        self.note_first_screen();
    }

    /// Keep or start one named page cursor for the playing or open page.
    fn update_page_cursor(
        &mut self,
        slot: PageSlot,
        page: Option<String>,
    ) {
        // What:     Choose the existing cursor for this slot.
        // Why:      Either slot keeps its row progress while its page name stays the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = slot === 'playing' ? this.fill.playing : this.fill.open;
        // ```
        let current: &Option<PageCursor> = match slot {
            PageSlot::Playing => &self.gain_table_fill.playing,
            PageSlot::Open => &self.gain_table_fill.open,
        };
        // What:     Reuse a cursor whose page matches, and start a fresh cursor for a new page name.
        // Why:      A same-page message does not restart the slice walk; a new page begins at its first row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let next: PageCursor | null = null;
        // if (page !== null) next = current?.page === page ? current : PageCursor.new(page);
        // ```
        let next: Option<PageCursor> = match page {
            Some(page_name) => match current {
                Some(cursor) if cursor.page == page_name => Some(cursor.clone()),
                _ => Some(PageCursor::new(page_name)),
            },
            None => None,
        };
        // What:     Store the chosen cursor in its slot.
        // Why:      The next idle step reads the slot's progress from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot === 'playing') this.fill.playing = next; else this.fill.open = next;
        // ```
        match slot {
            PageSlot::Playing => self.gain_table_fill.playing = next,
            PageSlot::Open => self.gain_table_fill.open = next,
        }
    }

    /// Replace one visible-row list and reset its cursor and Search keys only when the list changed.
    fn update_visible_list(
        &mut self,
        list: VisibleList,
        addresses: Vec<String>,
    ) {
        // What:     Compare each list kind with its stored list and return when it is unchanged.
        // Why:      A same-page scroll hashes no Search keys, and a repeated screen costs no new key work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sameStrings(existing, addresses)) return;
        // ```
        match list {
            VisibleList::Page => {
                if self.gain_table_fill.visible_page == addresses {
                    return;
                }
                // What:     Store the new visible open-page list and reset its cursor.
                // Why:      Only the new visible rows are visited; prior rows remain in the page's cached preference.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.fill.visiblePage = addresses; this.fill.visiblePageCursor = 0;
                // ```
                self.gain_table_fill.visible_page = addresses;
                self.gain_table_fill.visible_page_cursor = 0;
            }
            VisibleList::Search => {
                if self.gain_table_fill.visible_search == addresses {
                    return;
                }
                // What:     Build the Search rows' table keys once for the new visible list.
                // Why:      Search results are not part of a named page, so their preference changes with this list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const keys = addresses.map(trackGainKey);
                // ```
                let mut keys: Vec<TrackGainKey> = Vec::with_capacity(addresses.len());
                for address in &addresses {
                    keys.push(track_gain_key(address));
                }
                #[cfg(test)]
                {
                    self.startable_keys_built += addresses.len();
                }
                // What:     Store the new visible Search list, its keys, and reset its cursor.
                // Why:      The preference and lookup cursor both follow the new Search screen.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.fill.visibleSearch = addresses; this.fill.visibleSearchCursor = 0; this.fill.searchKeys = keys;
                // ```
                self.gain_table_fill.visible_search = addresses;
                self.gain_table_fill.visible_search_cursor = 0;
                self.gain_table_fill.search_keys = keys;
            }
        }
    }

    /// Tell the fill that the first screen is available,
    /// scheduling the first preload once.
    pub(crate) fn note_first_screen(&mut self) {
        // What:     Return when the first screen was already marked seen.
        // Why:      Later messages must not schedule preload again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.firstScreenSeen) return;
        // ```
        if self.gain_table_fill.first_screen_seen {
            return;
        }
        // What:     Mark the screen seen and make the first preload due when none ran yet.
        // Why:      The design runs preload after the first screen and the startable gains, not after every message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.firstScreenSeen = true; if (!this.fill.preloadRan) this.fill.preloadDue = true;
        // ```
        self.gain_table_fill.first_screen_seen = true;
        if !self.gain_table_fill.preload_ran {
            self.gain_table_fill.preload_due = true;
        }
    }

    /// Report whether an idle step still has gain-table work to do.
    pub(crate) fn has_pending_gain_fill(&self) -> bool {
        // What:     Return false while the cache is locked, so no lookup runs against a locked cache.
        // Why:      A locked cache leaves the table empty and schedules no fill work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return false;
        // ```
        if !self.unlocked {
            return false;
        }
        // What:     Return true while any priority work remains.
        // Why:      The saved track, playing folder, open page, and visible rows come before preload and library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.savedPending() || pagePending(playing) || pagePending(open)
        //     || visiblePageCursor < visiblePage.length || visibleSearchCursor < visibleSearch.length) return true;
        // ```
        if self.saved_pending()
            || self.page_pending(&self.gain_table_fill.playing)
            || self.page_pending(&self.gain_table_fill.open)
            || self.gain_table_fill.visible_page_cursor < self.gain_table_fill.visible_page.len()
            || self.gain_table_fill.visible_search_cursor < self.gain_table_fill.visible_search.len()
        {
            return true;
        }
        // What:     Return true while preload slices remain due.
        // Why:      The preload runs one bounded slice per idle step until done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadDue) return true;
        // ```
        if self.gain_table_fill.preload_due {
            return true;
        }
        // What:     Wait for the first preload before walking the rest of the library.
        // Why:      The rest of the table is filled from the records preload brought in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.fill.preloadRan) return false;
        // ```
        if !self.gain_table_fill.preload_ran {
            return false;
        }
        // What:     Stop the walk once it finished or the table is full.
        // Why:      The walk runs again only after a listing or lock change, and a full table reads no more library rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.libraryWalkDone) return false;
        // if (this.gainTable.entryCount() >= this.gainTable.entryCapacity()) return false;
        // ```
        if self.gain_table_fill.library_walk_done {
            return false;
        }
        if self.gain_table.entry_count() >= self.gain_table.entry_capacity() {
            return false;
        }
        // What:     Return whether any view has an unfilled library row.
        // Why:      The walk stops once every view reached its end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.views].some(([unit, view]) => (this.fill.viewCursors.get(unit) ?? 0) < view.listed.length);
        // ```
        return self.views.iter().any(|(unit, view)| {
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(unit)
                .copied()
                .unwrap_or(0);
            return cursor < view.listed.len();
        });
    }

    /// Report whether the saved track still needs one priority lookup.
    fn saved_pending(&self) -> bool {
        // What:     Return false when no saved track exists.
        // Why:      An empty saved track schedules no work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.saved === null) return false;
        // ```
        let Some(saved) = self.gain_table_fill.saved.as_ref() else {
            return false;
        };
        // What:     Check whether the saved key is already held or visited.
        // Why:      A table hit or completed miss is not looked up again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = trackGainKey(saved);
        // return this.gainTableReader.gain(key) === undefined && !this.fill.visitedPriority.has(key);
        // ```
        let key = track_gain_key(saved);
        return self.gain_table_reader.gain(key).is_none()
            && !self.gain_table_fill.visited_priority.contains(&key);
    }

    /// Report whether a named page cursor has rows left to visit.
    fn page_pending(
        &self,
        cursor: &Option<PageCursor>,
    ) -> bool {
        // What:     A cursor is pending while it exists and has not reached its page's end.
        // Why:      An absent page schedules no work, and a done cursor stops the idle loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return cursor !== null && !cursor.done;
        // ```
        return matches!(cursor, Some(page) if !page.done);
    }

    /// Run one idle slice of table work:
    /// priority rows,
    /// then one preload slice,
    /// then one library slice.
    pub(crate) fn run_gain_table_step(&mut self) {
        // What:     Return when the cache is locked.
        // Why:      No lookup or table write runs without an unlocked cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return;
        // ```
        if !self.unlocked {
            return;
        }
        // What:     Fill one saved-track or page or visible-row slice while priority work remains.
        // Why:      These are the tracks that can start next, so they fill before preload and the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.savedPending()) { this.fillSaved(); this.maybeLogFilled(); return; }
        // if (this.fillPlayingPageSlice() || this.fillOpenPageSlice()) { this.maybeLogFilled(); return; }
        // if (this.fillVisibleSlice('page') || this.fillVisibleSlice('search')) { this.maybeLogFilled(); return; }
        // ```
        if self.saved_pending() {
            self.fill_saved_step();
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_page_step(PageSlot::Playing) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_visible_step(VisibleList::Page) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_page_step(PageSlot::Open) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_visible_step(VisibleList::Search) {
            self.maybe_log_table_filled();
            return;
        }
        // What:     Call one cache-records preload slice while one is due.
        // Why:      Other requests are answered between bounded preload slices, and the rest of the table
        //           fills from the records the preload brought in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadDue) { this.preloadCacheRecords(); this.maybeLogFilled(); return; }
        // ```
        if self.gain_table_fill.preload_due {
            let _more_left: bool = self.preload_cache_records();
            self.maybe_log_table_filled();
            return;
        }
        // What:     Fill one bounded slice of the rest of the library after preload and while the table has room.
        // Why:      Once the table is full, the library is not read, and a finished walk waits for a listing change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadRan && !this.fill.libraryWalkDone
        //     && this.gainTable.entryCount() < this.gainTable.entryCapacity()) this.fillLibrarySlice();
        // ```
        if self.gain_table_fill.preload_ran
            && !self.gain_table_fill.library_walk_done
            && self.gain_table.entry_count() < self.gain_table.entry_capacity()
        {
            self.fill_library_slice();
        }
        // What:     Write the once-per-launch fill line when the pass has ended.
        // Why:      The emulator check reads the track count and elapsed time from one log line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.maybeLogFilled();
        // ```
        self.maybe_log_table_filled();
    }

    /// Fill the one saved track's row when it is not already held or visited.
    fn fill_saved_step(&mut self) {
        // What:     Clone the saved address, returning when none exists.
        // Why:      The address is borrowed while the table and visited set change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const saved = this.fill.saved; if (saved === null) return;
        // ```
        let Some(saved) = self.gain_table_fill.saved.clone() else {
            return;
        };
        let addresses: [String; 1] = [saved];
        self.fill_priority_addresses(&addresses);
    }

    /// Fill one bounded slice of the playing or open page's rows.
    fn fill_page_step(
        &mut self,
        slot: PageSlot,
    ) -> bool {
        // What:     Take the selected slot's cursor, returning false when the slot is absent or done.
        // Why:      One idle step walks one page's next slice only while that page has rows left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cursor = slot === 'playing' ? this.fill.playing : this.fill.open;
        // if (cursor === null || cursor.done) return false;
        // ```
        let current: Option<PageCursor> = match slot {
            PageSlot::Playing => self.gain_table_fill.playing.clone(),
            PageSlot::Open => self.gain_table_fill.open.clone(),
        };
        let Some(mut cursor) = current else {
            return false;
        };
        if cursor.done {
            return false;
        }
        // What:     Advance the cursor over at most one slice of rows and collect those rows per unit.
        // Why:      The cursor's advance is bounded by rows visited, whether the table holds them or not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups = this.advancePageCursor(cursor);
        // ```
        let groups = self.advance_page_cursor(&mut cursor);
        match slot {
            PageSlot::Playing => self.gain_table_fill.playing = Some(cursor),
            PageSlot::Open => self.gain_table_fill.open = Some(cursor),
        }
        // What:     Look up and record each unit group of this slice as priority rows.
        // Why:      The slice's gains enter the table before the next idle step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, rows] of groups) this.fillRows(unit, rows, true);
        // ```
        for (unit, rows) in groups {
            self.fill_rows(&unit, &rows, true);
        }
        return true;
    }

    /// Advance a page cursor by at most one slice of rows and return the rows grouped by unit.
    fn advance_page_cursor(
        &self,
        cursor: &mut PageCursor,
    ) -> Vec<(String, Vec<(String, PrivacyCacheListed)>)> {
        // What:     Sort the registered unit names so the page walk is deterministic.
        // Why:      The view map has no order of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = [...this.views.keys()].sort();
        // ```
        let mut units: Vec<String> = self.views.keys().cloned().collect();
        units.sort();
        // What:     Keep the groups collected from each unit this slice touches.
        // Why:      One batch fill per unit covers the slice's rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups: [string, Row[]][] = [];
        // ```
        let mut groups: Vec<(String, Vec<(String, PrivacyCacheListed)>)> = Vec::new();
        // What:     Visit at most `FILL_SLICE_TRACKS` page rows across sorted units.
        // Why:      Rows visited stay bounded whether the table holds them or not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = FILL_SLICE_TRACKS;
        // while (remaining > 0 && cursor.unitCursor < units.length) { ... }
        // ```
        let mut remaining: usize = FILL_SLICE_TRACKS;
        while remaining > 0 && cursor.unit_cursor < units.len() {
            let unit = &units[cursor.unit_cursor];
            let Some(view) = self.views.get(unit) else {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            };
            let Some(rows) = view.page_rows(&cursor.page) else {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            };
            if cursor.row_cursor >= rows.len() {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            }
            // What:     Take the next at-most-remaining row positions of this unit's page.
            // Why:      The slice ends at the page's end or when the slice budget is spent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = Math.min(cursor.rowCursor + remaining, rows.length);
            // ```
            let end: usize = (cursor.row_cursor + remaining).min(rows.len());
            let mut collected: Vec<(String, PrivacyCacheListed)> = Vec::with_capacity(end - cursor.row_cursor);
            for position in &rows[cursor.row_cursor..end] {
                if let (Some(uri), Some(listed)) = (view.uris.get(*position), view.listed.get(*position)) {
                    collected.push((uri.clone(), listed.clone()));
                }
                remaining -= 1;
            }
            if !collected.is_empty() {
                groups.push((unit.clone(), collected));
            }
            cursor.row_cursor = end;
            if cursor.row_cursor >= rows.len() {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
            }
        }
        // What:     Mark the cursor done when every unit was visited.
        // Why:      A done cursor stops the idle loop until a message names another page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cursor.unitCursor >= units.length) cursor.done = true;
        // ```
        if cursor.unit_cursor >= units.len() {
            cursor.done = true;
        }
        return groups;
    }

    /// Fill one bounded slice of one visible-row list.
    fn fill_visible_step(
        &mut self,
        list: VisibleList,
    ) -> bool {
        // What:     Read the list and cursor, returning false when the list is finished.
        // Why:      Only the visible rows the player sent take priority work here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addresses = list === 'page' ? this.fill.visiblePage : this.fill.visibleSearch;
        // const cursor = list === 'page' ? this.fill.visiblePageCursor : this.fill.visibleSearchCursor;
        // if (cursor >= addresses.length) return false;
        // ```
        let (addresses, cursor): (&Vec<String>, usize) = match list {
            VisibleList::Page => (
                &self.gain_table_fill.visible_page,
                self.gain_table_fill.visible_page_cursor,
            ),
            VisibleList::Search => (
                &self.gain_table_fill.visible_search,
                self.gain_table_fill.visible_search_cursor,
            ),
        };
        if cursor >= addresses.len() {
            return false;
        }
        // What:     Take up to one slice of visible addresses and advance the list's cursor.
        // Why:      A visible list is one screenful, and the slice still bounds one idle step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(cursor + FILL_SLICE_TRACKS, addresses.length);
        // const slice = addresses.slice(cursor, end);
        // list === 'page' ? this.fill.visiblePageCursor = end : this.fill.visibleSearchCursor = end;
        // ```
        let end: usize = (cursor + FILL_SLICE_TRACKS).min(addresses.len());
        let slice: Vec<String> = addresses[cursor..end].to_vec();
        match list {
            VisibleList::Page => self.gain_table_fill.visible_page_cursor = end,
            VisibleList::Search => self.gain_table_fill.visible_search_cursor = end,
        }
        // What:     Look up and record this slice's visible rows as priority rows.
        // Why:      Visible rows can start next and fill before the rest of the open page or library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fillPriorityAddresses(slice);
        // ```
        self.fill_priority_addresses(&slice);
        return true;
    }

    /// Resolve addresses to registered rows and fill their groups as priority rows.
    fn fill_priority_addresses(
        &mut self,
        addresses: &[String],
    ) {
        // What:     Group the resolved rows by unit, keeping address order.
        // Why:      One library lookup serves each unit's consecutive rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups: [string, Row[]][] = [];
        // ```
        let mut groups: Vec<(String, Vec<(String, PrivacyCacheListed)>)> = Vec::new();
        for address in addresses {
            let key = track_gain_key(address);
            if self.gain_table_reader.gain(key).is_some()
                || self.gain_table_fill.visited_priority.contains(&key)
            {
                continue;
            }
            let Some((unit, index)) = self.locate_address(address) else {
                self.gain_table_fill.visited_priority.insert(key);
                continue;
            };
            let Some(row) = self.row_at(&unit, index) else {
                self.gain_table_fill.visited_priority.insert(key);
                continue;
            };
            let existing = groups.iter_mut().find(|(name, _rows)| return *name == unit);
            match existing {
                Some((_name, rows)) => rows.push(row),
                None => groups.push((unit, vec![row])),
            }
        }
        // What:     Fill every unit group as priority rows.
        // Why:      Their gains enter the table before preload and the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, rows] of groups) this.fillRows(unit, rows, true);
        // ```
        for (unit, rows) in groups {
            self.fill_rows(&unit, &rows, true);
        }
    }

    /// Fill one bounded slice of one registered view's files for the rest-of-library walk.
    fn fill_library_slice(&mut self) {
        // What:     Sort the registered unit names so the library walk is deterministic.
        // Why:      The view map has no order of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = [...this.views.keys()].sort();
        // ```
        let mut units: Vec<String> = self.views.keys().cloned().collect();
        units.sort();
        // What:     Find the first unit with an unfilled row and keep its cursor and row count.
        // Why:      One idle step reads one slice from one view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let next: [string, number, number] | null = null;
        // for (const unit of units) { ... }
        // ```
        let mut next_unit: Option<(String, usize, usize)> = None;
        for unit in units {
            let Some(view) = self.views.get(&unit) else {
                continue;
            };
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(&unit)
                .copied()
                .unwrap_or(0);
            if cursor < view.listed.len() {
                next_unit = Some((unit, cursor, view.listed.len()));
                break;
            }
        }
        let Some((unit, start, len)) = next_unit else {
            self.gain_table_fill.library_walk_done = true;
            return;
        };
        // What:     Compute this slice's exclusive end within the chosen view.
        // Why:      The slice size bounds rows visited, lookups, and the batch write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(start + FILL_SLICE_TRACKS, len);
        // ```
        let end: usize = (start + FILL_SLICE_TRACKS).min(len);
        // What:     Collect the slice's URI and metadata rows from the registered view.
        // Why:      The lookup takes metadata while the table key comes from the track's whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = []; for (let i = start; i < end; i++) rows.push([view.uris[i], view.listed[i]]);
        // ```
        let rows: Vec<(String, PrivacyCacheListed)> = match self.views.get(&unit) {
            Some(view) => {
                let mut collected: Vec<(String, PrivacyCacheListed)> = Vec::with_capacity(end - start);
                for index in start..end {
                    if let (Some(uri), Some(listed)) = (view.uris.get(index), view.listed.get(index)) {
                        collected.push((uri.clone(), listed.clone()));
                    }
                }
                collected
            }
            None => Vec::new(),
        };
        // What:     Store the advanced cursor before the lookup and write.
        // Why:      The next idle step continues after this slice even if the lookup fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.viewCursors.set(unit, end);
        // ```
        self.gain_table_fill.view_cursors.insert(unit.clone(), end);
        if end >= len {
            self.gain_table_fill.library_walk_done = self
                .views
                .iter()
                .all(|(name, view)| {
                    if name == &unit {
                        return true;
                    }
                    return self.gain_table_fill.view_cursors.get(name).copied().unwrap_or(0) >= view.listed.len();
                });
        }
        // What:     Look up and record this slice's gains as library rows.
        // Why:      One batch write serves the slice's tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fillRows(unit, rows, false);
        // ```
        self.fill_rows(&unit, &rows, false);
    }

    /// What:
    ///     `fn fill_rows(&mut self, unit, rows, priority_marked)` looks up each row's cached decision
    ///     unless its key is already in the table,
    ///     writes every found gain in one batch,
    ///     and drops stale entries of absent records.
    /// Why:
    ///     One batch write covers a whole slice;
    ///     a row already in the table is not looked up again,
    ///     and an I/O error keeps every held gain and removes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fillRows(unit, rows, priorityMarked): void { /* skip held, dirty overlay, one lookup, recordBatch, removals */ }
    /// ```
    fn fill_rows(
        &mut self,
        unit: &str,
        rows: &[(String, PrivacyCacheListed)],
        priority_marked: bool,
    ) {
        // What:     Count the rows this slice visited, then return when the cache is locked or rows are empty.
        // Why:      The count is bounded by the slice whether rows are held or not, and no lookup runs locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.rowsVisitedCount += rows.length;
        // if (rows.length === 0 || !this.unlocked || !this.library) return;
        // ```
        #[cfg(test)]
        {
            self.gain_rows_visited += rows.len();
        }
        if rows.is_empty() || !self.unlocked || self.library.is_none() {
            return;
        }
        // What:     Hold each row's decision: None when skipped, Some(decision) for dirty or found rows.
        // Why:      The dirty overlay wins over the cache for a write not yet saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decisions: (Decision | null | undefined)[] = new Array(rows.length).fill(undefined);
        // const lookupIndices: number[] = [];
        // ```
        let mut decisions: Vec<Option<Option<truepeak_core::Decision>>> = vec![None; rows.len()];
        let mut lookup_indices: Vec<usize> = Vec::new();
        // What:     Skip held rows and visited priority rows, then classify dirty rows and lookup rows.
        // Why:      A table hit or completed priority visit is not looked up again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.forEach(([uri, listed], i) => { const key = trackGainKey(uri);
        //   if (this.gainTableReader.gain(key) !== undefined) return;
        //   if (priorityMarked && this.fill.visitedPriority.has(key)) return;
        //   const dirty = this.dirty.get(dirtyKey(listed));
        //   if (dirty && matches) decisions[i] = Some(dirty.decision); else lookupIndices.push(i); });
        // ```
        for (index, (uri, listed)) in rows.iter().enumerate() {
            let key = track_gain_key(uri);
            if self.gain_table_reader.gain(key).is_some() {
                continue;
            }
            if priority_marked && self.gain_table_fill.visited_priority.contains(&key) {
                continue;
            }
            let dirty = self.dirty.get(&dirty_key(listed));
            match dirty {
                Some((size, mtime_ns, decision))
                    if *size == listed.size && *mtime_ns == listed.mtime_ns =>
                {
                    decisions[index] = Some(*decision);
                }
                _ => lookup_indices.push(index),
            }
        }
        // What:     Look up the rows not covered by the dirty overlay or existing entries.
        // Why:      One cache lookup serves the slice's looked-up rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: (Track | null)[] = [];
        // if (lookupIndices.length > 0) { found = library.lookup(listed, clusters) ?? keepGainsOnError; }
        // ```
        let found: Vec<Option<Track>> = if lookup_indices.is_empty() {
            Vec::new()
        } else {
            let lookup_rows: Vec<PrivacyCacheListed> = lookup_indices
                .iter()
                .map(|index| return rows[*index].1.clone())
                .collect();
            let lib = self.library.as_mut().expect("library checked above");
            let clusters = lib.clusters(&lookup_rows);
            match lib.lookup(&lookup_rows, &clusters) {
                Ok(values) => values,
                Err(error) => {
                    tracing::warn!(%error, "android gain table slice lookup failed");
                    self.mark_visited_priority(rows, priority_marked);
                    return;
                }
            }
        };
        #[cfg(test)]
        {
            self.gain_rows_looked_up += lookup_indices.len();
        }
        // What:     Store each looked-up answer and report it to the registered view.
        // Why:      The view learns content IDs and fresh misses from this lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lookupIndices.forEach((rowIndex, offset) => { const track = found[offset] ?? null;
        //   this.observeLookup(unit, rows[rowIndex][1], track); decisions[rowIndex] = Some(track?.measured ?? null); });
        // ```
        for (offset, index) in lookup_indices.iter().enumerate() {
            let found_track: Option<Track> = found.get(offset).copied().flatten();
            self.observe_lookup(unit, &rows[*index].1, found_track);
            decisions[*index] = Some(found_track.and_then(track_measured));
        }
        // What:     Split answers into gains to record and keys to drop only for rows this slice classified.
        // Why:      A skipped held row or failed lookup removes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measurements = []; const removals = [];
        // rows.forEach(([uri], i) => { const d = decisions[i]; if (d === undefined) return;
        //   if (d !== null) measurements.push([trackGainKey(uri), d.gain]); else removals.push(trackGainKey(uri)); });
        // ```
        let mut measurements: Vec<(TrackGainKey, f32)> = Vec::new();
        let mut removals: Vec<TrackGainKey> = Vec::new();
        for (index, (uri, _listed)) in rows.iter().enumerate() {
            let key = track_gain_key(uri);
            match decisions[index] {
                Some(Some(decision)) => measurements.push((key, decision.gain)),
                Some(None) => removals.push(key),
                None => {}
            }
        }
        // What:     Write every found gain in one batch when any row had one.
        // Why:      The batch costs one sorted merge and one snapshot publication for the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (measurements.length > 0) this.gainTable.recordBatch(measurements);
        // ```
        if !measurements.is_empty() {
            self.gain_table.record_batch(&measurements);
        }
        // What:     Drop each stale entry whose key is still present in the table.
        // Why:      A replaced or forgotten file answers not known, and absent entries cost no snapshot write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of removals) if (this.gainTableReader.gain(key) !== undefined) this.gainTable.remove(key);
        // ```
        for key in removals {
            if self.gain_table_reader.gain(key).is_some() {
                self.gain_table.remove(key);
            }
        }
        self.mark_visited_priority(rows, priority_marked);
    }

    /// Remember every row key of a priority slice so a repeated message does not look it up again.
    fn mark_visited_priority(
        &mut self,
        rows: &[(String, PrivacyCacheListed)],
        priority_marked: bool,
    ) {
        // What:     Return when the rows are library rows rather than priority rows.
        // Why:      The library walk cursor already visits its rows once per listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!priorityMarked) return;
        // ```
        if !priority_marked {
            return;
        }
        // What:     Insert each row's table key into the visited priority set.
        // Why:      A repeated visible or page message skips visited rows, hit or miss.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [uri] of rows) this.fill.visitedPriority.add(trackGainKey(uri));
        // ```
        for (uri, _listed) in rows {
            self.gain_table_fill.visited_priority.insert(track_gain_key(uri));
        }
    }

    /// What:
    ///     `fn preload_cache_records(&mut self) -> bool` calls the opened library's one bounded preload slice
    ///     and records whether another slice remains.
    /// Why:
    ///     The cache's own records are held in memory too,
    ///     so the rest of the table and later page reads find their records there;
    ///     an I/O error keeps the held gains,
    ///     lets the library walk go on with ordinary lookups,
    ///     and retries the preload at the next save,
    ///     while a locked cache clears the table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preloadCacheRecords(): boolean {
    ///   const outcome = library.preload();
    ///   if (outcome === "moreLeft") return true;
    ///   if (outcome === "locked") { this.noteCacheLocked(); return false; }
    ///   if (outcome === "error") { log(error); return false; }
    ///   this.fill.preloadRan = true; return false;
    /// }
    /// ```
    fn preload_cache_records(&mut self) -> bool {
        // What:     Count the preload call and take the library's one bounded slice.
        // Why:      The test counts preload calls to show a message never schedules another pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.library?.preload();
        // ```
        #[cfg(test)]
        {
            self.preload_calls += 1;
        }
        let result: Option<std::io::Result<PreloadOutcome>> = self
            .library
            .as_mut()
            .map(|lib| return lib.preload());
        // What:     Handle each preload outcome: more slices, locked cache, I/O error, or finished pass.
        // Why:      Only MoreLeft keeps preload due; a locked cache empties the table, and an I/O error keeps gains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (outcome) { case "moreLeft": return true; case "locked": this.noteCacheLocked(); return false;
        //   case "allHeld": case "budgetFull": this.fill.preloadRan = true; return false; }
        // ```
        match result {
            Some(Ok(PreloadOutcome::MoreLeft)) => {
                tracing::debug!("android cache records preload slice left more records");
                self.gain_table_fill.preload_due = true;
                return true;
            }
            Some(Ok(PreloadOutcome::Locked)) => {
                self.note_cache_locked();
                return false;
            }
            Some(Ok(PreloadOutcome::AllHeld)) => {
                self.gain_table_fill.preload_ran = true;
                self.gain_table_fill.preload_due = false;
                return false;
            }
            Some(Ok(PreloadOutcome::BudgetFull)) => {
                self.gain_table_fill.preload_ran = true;
                self.gain_table_fill.preload_due = false;
                return false;
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "android cache record preload failed; keeping held gains until next save");
                // What:     Clear the due flag and mark the first preload pass as done so the library walk proceeds.
                // Why:      Ordinary lookups still fill the table after a preload error, while the next save retries
                //           preload because `note_saved_for_gain_table` sets the due flag again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.fill.preloadDue = false; this.fill.preloadRan = true;
                // ```
                self.gain_table_fill.preload_due = false;
                self.gain_table_fill.preload_ran = true;
                return false;
            }
            None => {
                self.gain_table_fill.preload_due = false;
                return false;
            }
        }
    }

    /// Note that the cache locked,
    /// emptying the table and restarting its fill after unlock.
    pub(crate) fn note_cache_locked(&mut self) {
        // What:     Mark the cache locked and clear the table.
        // Why:      A locked cache leaves the table empty and never records an unmeasured track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.unlocked = false; this.gainTable.clear();
        // ```
        self.unlocked = false;
        self.gain_table.clear();
        // What:     Restart the fill cursors so the walk runs again after unlock.
        // Why:      The walk runs again only after a listing change or a lock in between.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.visitedPriority.clear(); this.fill.viewCursors.clear(); this.fill.libraryWalkDone = false;
        // for (const page of [playing, open]) page?.restart();
        // this.fill.visiblePageCursor = 0; this.fill.visibleSearchCursor = 0;
        // this.fill.preloadRan = false; this.fill.preloadDue = this.fill.firstScreenSeen;
        // ```
        self.gain_table_fill.visited_priority.clear();
        self.gain_table_fill.view_cursors.clear();
        self.gain_table_fill.library_walk_done = false;
        if let Some(cursor) = self.gain_table_fill.playing.as_mut() {
            cursor.restart();
        }
        if let Some(cursor) = self.gain_table_fill.open.as_mut() {
            cursor.restart();
        }
        self.gain_table_fill.visible_page_cursor = 0;
        self.gain_table_fill.visible_search_cursor = 0;
        self.gain_table_fill.preload_ran = false;
        self.gain_table_fill.preload_due = self.gain_table_fill.first_screen_seen;
        // What:     Restore the startable preference from the cached keys after clearing the table.
        // Why:      Clearing drops the table's startable list, and the cached page keys need no new hashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refreshStartableKeys();
        // ```
        self.refresh_startable_keys();
    }

    /// Write the once-per-launch fill line when the pass has ended.
    fn maybe_log_table_filled(&mut self) {
        // What:     Return when the line was already written, no view is registered, or work remains.
        // Why:      The line records the track count and elapsed time once per launch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (logged || views.size === 0 || savedPending || pagesPending || visiblePending || preloadDue) return;
        // ```
        if self.gain_table_fill.logged || self.views.is_empty() {
            return;
        }
        if self.saved_pending()
            || self.page_pending(&self.gain_table_fill.playing)
            || self.page_pending(&self.gain_table_fill.open)
            || self.gain_table_fill.visible_page_cursor < self.gain_table_fill.visible_page.len()
            || self.gain_table_fill.visible_search_cursor < self.gain_table_fill.visible_search.len()
            || self.gain_table_fill.preload_due
        {
            return;
        }
        // What:     Return until preload ran and the library walk ended or the table is full.
        // Why:      The fill pass is not ended before those conditions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.fill.preloadRan) return;
        // const full = entryCount >= entryCapacity;
        // if (!full && !libraryWalkDone) return;
        // ```
        if !self.gain_table_fill.preload_ran {
            return;
        }
        let table_full: bool = self.gain_table.entry_count() >= self.gain_table.entry_capacity();
        let view_pending: bool = !table_full && self.views.iter().any(|(unit, view)| {
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(unit)
                .copied()
                .unwrap_or(0);
            return cursor < view.listed.len();
        });
        if view_pending || (!table_full && !self.gain_table_fill.library_walk_done) {
            return;
        }
        // What:     Mark the line written and log the track count and milliseconds since service start.
        // Why:      One line per launch lets the emulator check read the filled table without naming any track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.logged = true;
        // log.info(`gain table filled tracks=${tracks} since_start_ms=${elapsedMs}`);
        // ```
        self.gain_table_fill.logged = true;
        let tracks = self.gain_table.entry_count();
        let since_start_ms = self.service_started.elapsed().as_millis();
        tracing::info!("gain table filled tracks={tracks} since_start_ms={since_start_ms}");
    }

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
        // What:     Record the new gain under the key derived from the whole address.
        // Why:      A start reads this entry without waiting for the actor's next fill step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.record(trackGainKey(uri), gain);
        // ```
        self.gain_table.record(track_gain_key(&uri), gain);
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
        // What:     Remove the address's key from the table.
        // Why:      Its old gain must answer not known from now on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.remove(trackGainKey(uri));
        // ```
        self.gain_table.remove(track_gain_key(&uri));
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
                let unchanged: bool = match self.views.get(unit) {
                    Some(view) => match view.index_of_uri(old_uri) {
                        Some(now_index) => match (view.listed.get(now_index), view.page_of_index(now_index)) {
                            (Some(listed), Some(page)) => {
                                same_listed_metadata(old_listed, listed) && old_page == page
                            }
                            _ => false,
                        },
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
                    stale.push(track_gain_key(old_uri));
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
                    (0..view.listed.len()).any(|index| {
                        let (Some(uri), Some(listed), Some(page)) = (
                            view.uris.get(index),
                            view.listed.get(index),
                            view.page_of_index(index),
                        ) else {
                            return true;
                        };
                        let (Some(old_uri), Some(old_listed), Some(old_page)) = (
                            old.uris.get(index),
                            old.listed.get(index),
                            old.page_of_index(index),
                        ) else {
                            return true;
                        };
                        return uri != old_uri
                            || page != old_page
                            || !same_listed_metadata(old_listed, listed);
                    })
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
            PageSlot::Playing => self
                .gain_table_fill
                .playing
                .as_ref()
                .map(|cursor| return cursor.page.clone()),
            PageSlot::Open => self
                .gain_table_fill
                .open
                .as_ref()
                .map(|cursor| return cursor.page.clone()),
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
            PageSlot::Playing => self
                .gain_table_fill
                .playing_page_keys
                .as_ref()
                .is_some_and(|cached| return cached.page == page),
            PageSlot::Open => self
                .gain_table_fill
                .open_page_keys
                .as_ref()
                .is_some_and(|cached| return cached.page == page),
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
    fn refresh_startable_keys(&mut self) {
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
    fn locate_address(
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
    fn row_at(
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
        self.gain_table = truepeak_core::GainsOfTracksHeldInMemory::with_entry_capacity(max_entries);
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

/// Which named page cursor a fill step uses.
enum PageSlot {
    /// The folder being played.
    Playing,
    /// The open page on screen.
    Open,
}

/// Which visible-row list a fill step uses.
enum VisibleList {
    /// Visible rows of the open page.
    Page,
    /// Visible rows of Search.
    Search,
}

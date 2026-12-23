//! Fill state,
//! startable priorities and scheduling checks for the Android cache actor's in-memory gain table.
//!
//! What:
//! `GainTableFill` records how far the actor has filled the table,
//! `PageCursor` and `CachedPageKeys` hold page-walk state,
//! and the methods here record the player's startable message and report whether idle fill work remains.
//! Why:
//! A track start reads the table without waiting for the actor,
//! while other requests must still be answered between fill slices;
//! a startable message names pages instead of copying them and never restarts a filled page.

/// Import the hash map that holds each view's walk cursor and each named page's row cache state.
use std::collections::HashMap;
/// Import the set used to remember priority keys already visited in this fill round.
use std::collections::HashSet;

/// Import the table key types and key derivation shared with both music player apps.
use truepeak_core::{
    TrackGainKey,
    track_gain_key,
};

/// Import the startable message the actor receives from the player.
use crate::service::StartableRequest;
/// Import the actor state these operations extend.
use super::ActorState;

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
///     the cursor resolves its rows through the views' page indexes without the player sending the page's rows.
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
        for (unit, view) in self.views.iter() {
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(unit)
                .copied()
                .unwrap_or(0);
            if cursor < view.listed.len() {
                return true;
            }
        }
        return false;
    }

    /// Report whether the saved track still needs one priority lookup.
    pub(super) fn saved_pending(&self) -> bool {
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
    pub(super) fn page_pending(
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
}

/// Which named page cursor a fill step uses.
pub(super) enum PageSlot {
    /// The folder being played.
    Playing,
    /// The open page on screen.
    Open,
}

/// Which visible-row list a fill step uses.
pub(super) enum VisibleList {
    /// Visible rows of the open page.
    Page,
    /// Visible rows of Search.
    Search,
}

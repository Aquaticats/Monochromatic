//! Filling and keeping the in-memory gain table of the peak-cache actor.
//!
//! What:
//! The actor owns the single writer of `GainsOfTracksHeldInMemory` and fills it in the order the design names:
//! the saved track,
//! the folder being played,
//! the open page,
//! visible search results,
//! then the rest of the library in bounded slices.
//! It records every measurement a lookup or write finds,
//! drops an entry when a file changes or disappears,
//! and clears the table while the cache stays locked.
//! Why:
//! a track start must read its saved gain from memory without waiting for the cache actor,
//! and filling from the same page lookups the sweep already makes avoids a second read of the library.

/// Import the map and set used to skip scheduled pages and paths in one fill order.
use std::collections::{
    HashMap,
    HashSet,
};
/// Import the path types of the tracks the table keys.
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared gain-table writer,
/// key types,
/// and key derivation.
use truepeak_core::{
    GainsOfTracksReader,
    PreloadOutcome,
    TrackGainKey,
    track_gain_key_from_bytes,
};

/// Import the actor state these gain-table operations extend.
use super::actor::ActorState;

/// What:
///     `const GAIN_FILL_SLICE: usize = 64;` is how many track paths one gain-fill step looks up before the actor
///     answers queued requests again.
/// Why:
///     The design asks for the rest of the library in slices so other actor requests are answered in between;
///     one slice of paths keeps each lookup page-grouped and short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GAIN_FILL_SLICE = 64;
/// ```
pub(super) const GAIN_FILL_SLICE: usize = 64;

/// What:
///     `pub(super) struct StartablePreference` remembers what the last startable message built its keys from.
/// Why:
///     A scroll over the same listing,
///     current track and open page needs no second build or sort of the whole page's keys,
///     and a cleared or raised table can queue the same startable tracks again without another message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartablePreference = {
///   listingGeneration: number; current: string | null; anchorSlot: number | null;
///   pageSlots: number[]; visible: string[]; startableKeys: Uint8Array[];
/// };
/// ```
pub(super) struct StartablePreference {
    /// Catalog generation the keys were built from.
    pub(super) listing_generation: u64,
    /// Current saved or playing track the keys were built for.
    pub(super) current: Option<PathBuf>,
    /// Page slot of the open page anchor,
    /// or `None` when no page was open.
    pub(super) anchor_slot: Option<usize>,
    /// Catalog page slots whose full key lists were included.
    pub(super) page_slots: Vec<usize>,
    /// What:
    ///     `visible` holds the visible rows the keys were built from.
    /// Why:
    ///     Re-queueing the startable tracks after a table clear needs every path the preference covered,
    ///     including Search rows outside the open page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visible: string[];
    /// ```
    pub(super) visible: Vec<PathBuf>,
    /// What:
    ///     `startable_keys` holds the keys handed to the table writer for this preference.
    /// Why:
    ///     Clearing the table drops its startable key list,
    ///     and these keys restore the eviction preference without hashing the page again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startableKeys: Uint8Array[];
    /// ```
    pub(super) startable_keys: Vec<TrackGainKey>,
}

/// What:
///     `pub(super) struct GainFillState` holds the ordering,
///     cursors,
///     and idle flags of the table fill.
/// Why:
///     The actor thread owns this state beside the page catalog and gain table,
///     so fill decisions need no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GainFillState = {
///   startableReceived: boolean;
///   priorityPaths: string[];
///   priorityCursor: number;
///   firstScreenSeen: boolean;
///   preloadPending: boolean;
///   preloadRan: boolean;
///   libraryPage: number;
///   libraryRow: number;
///   libraryDone: boolean;
///   startableRequeuePending: boolean;
///   preloadPendingAfterUnlock: boolean;
/// };
/// ```
pub(super) struct GainFillState {
    /// Whether the player has sent a set of tracks that can start next since launch.
    pub(super) startable_received: bool,
    /// The pending paths of tracks that can start next that were not looked up yet.
    pub(super) priority_paths: Vec<PathBuf>,
    /// How many of `priority_paths` were already looked up for the current pending list.
    pub(super) priority_cursor: usize,
    /// Keys already scheduled for startable priority lookup or page scheduling.
    pub(super) priority_queued_keys: HashSet<TrackGainKey>,
    /// Keys of every catalog page already scheduled for startable lookup,
    /// by catalog page slot.
    pub(super) scheduled_pages: HashMap<usize, Vec<TrackGainKey>>,
    /// Whether a screen lookup already ran,
    /// which the design asks for before preloading the cache records.
    pub(super) first_screen_seen: bool,
    /// Whether an idle preload of the library's stat records is due.
    pub(super) preload_pending: bool,
    /// Whether a preload has run since launch,
    /// after which the rest of the library is filled from its cached records.
    pub(super) preload_ran: bool,
    /// Catalog page the rest-of-library fill reads next.
    pub(super) library_page: usize,
    /// Row in `library_page` the rest-of-library fill reads next.
    pub(super) library_row: usize,
    /// Whether the current catalog was already walked by the rest-of-library fill.
    pub(super) library_done: bool,
    /// What:
    ///     `startable_requeue_pending` says the remembered startable paths must be queued again for the current table.
    /// Why:
    ///     A table clear or a raised limit left the startable entries missing despite keys already queued,
    ///     so the next fill slice queues those paths before the listing walk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startableRequeuePending: boolean;
    /// ```
    pub(super) startable_requeue_pending: bool,
    /// What:
    ///     `preload_pending_after_unlock` says a limit raised while locked owes a preload when the cache unlocks.
    /// Why:
    ///     Nothing may preload against a locked cache,
    ///     and the unlock must still run the preload and walk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preloadPendingAfterUnlock: boolean;
    /// ```
    pub(super) preload_pending_after_unlock: bool,
    /// Whether a test hold pauses the idle gain fill and preload so page-read counts stay isolated.
    pub(super) paused_for_test: bool,
    /// What the last startable message built its keys from,
    /// or `None` before the first message or after a table reset.
    pub(super) startable_preference: Option<StartablePreference>,
}

/// Constructor of the empty fill state.
impl GainFillState {
    /// What:
    ///     `pub(super) fn new() -> GainFillState` builds a fill state with no startable tracks and no preload due.
    /// Why:
    ///     The actor starts with nothing scheduled until the player names the tracks that can start next.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): GainFillState {
    ///   return { startableReceived: false, priorityPaths: [], priorityCursor: 0, firstScreenSeen: false,
    ///            preloadPending: false, preloadRan: false, libraryPage: 0, libraryRow: 0, libraryDone: false,
    ///            startableRequeuePending: false, preloadPendingAfterUnlock: false };
    /// }
    /// ```
    pub(super) fn new() -> GainFillState {
        // What:     Construct every field with its empty value. Tail expression.
        // Why:      One place states the launch state of the fill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { startableReceived: false, priorityPaths: [], priorityCursor: 0, firstScreenSeen: false,
        //          preloadPending: false, preloadRan: false, libraryPage: 0, libraryRow: 0, libraryDone: false,
        //          startableRequeuePending: false, preloadPendingAfterUnlock: false };
        // ```
        return Self {
            startable_received: false,
            priority_paths: Vec::new(),
            priority_cursor: 0,
            priority_queued_keys: HashSet::new(),
            scheduled_pages: HashMap::new(),
            first_screen_seen: false,
            preload_pending: false,
            preload_ran: false,
            library_page: 0,
            library_row: 0,
            library_done: false,
            // What:     Start with no startable requeue owed. Tail field of the struct literal.
            // Why:      Nothing is cleared or raised before the first startable message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startableRequeuePending: false,
            // ```
            startable_requeue_pending: false,
            // What:     Start with no preload owed by a locked limit change. Tail field of the struct literal.
            // Why:      The cache starts locked without a limit change to replay at the unlock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // preloadPendingAfterUnlock: false,
            // ```
            preload_pending_after_unlock: false,
            paused_for_test: false,
            // What:     Start with no startable preference built yet. Tail field of the struct literal.
            // Why:      The first message has nothing to compare against and must build its keys.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startablePreference: null,
            // ```
            startable_preference: None,
        };
    }
}

/// What:
///     `fn key_of_path(path: &Path) -> TrackGainKey` derives a path's eight-byte table key.
/// Why:
///     Both the writer and reader must derive the same key from the track's own path bytes,
///     so two names that differ only in invalid bytes keep separate gains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyOfPath = (path: Uint8Array): Uint8Array => trackGainKeyFromBytes(path);
/// ```
pub(super) fn key_of_path(path: &Path) -> TrackGainKey {
    // What:     Borrow the path's own encoded bytes and hash them into the fixed key.
    // Why:      `to_string_lossy` would give two different invalid-byte names the same replacement text and key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trackGainKeyFromBytes(path.asOsStr().asEncodedBytes());
    // ```
    return track_gain_key_from_bytes(path.as_os_str().as_encoded_bytes());
}

/// What:
///     `fn queue_priority_if_missing(...)` adds one startable path to the pending lookup only when its gain is missing
///     and it was not already scheduled.
/// Why:
///     A scroll repeats most visible rows;
///     skipping held and already scheduled paths keeps added lookups to newly
///     visible rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queuePriorityIfMissing(gainFill, reader, path, key, front) {
///   if (reader.gain(key) !== undefined || !gainFill.priorityQueuedKeys.add(key)) return;
///   if (front) gainFill.priorityPaths.splice(gainFill.priorityCursor, 0, path); else gainFill.priorityPaths.push(path);
/// }
/// ```
fn queue_priority_if_missing(
    gain_fill: &mut GainFillState,
    reader: &GainsOfTracksReader,
    path: &Path,
    key: TrackGainKey,
    front: bool,
) {
    // What:     Skip a path whose gain is already held in the table.
    // Why:      Held tracks need no priority lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reader.gain(key) !== undefined) return;
    // ```
    if reader.gain(key).is_some() {
        return;
    }
    // What:     Remember the key as scheduled and treat an already scheduled key as a duplicate.
    // Why:      Scrolling must not requeue paths already scheduled for the page or an earlier message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!gainFill.priorityQueuedKeys.add(key)) return;
    // ```
    if !gain_fill.priority_queued_keys.insert(key) {
        return;
    }
    // What:     Put the current saved track at the next lookup position or append later groups at the end.
    // Why:      A newly current track must not wait behind the rest of a page's pending rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (front) gainFill.priorityPaths.splice(gainFill.priorityCursor, 0, path); else gainFill.priorityPaths.push(path);
    // ```
    if front {
        let at: usize = gain_fill
            .priority_cursor
            .min(gain_fill.priority_paths.len());
        gain_fill.priority_paths.insert(at, path.to_path_buf());
    } else {
        gain_fill.priority_paths.push(path.to_path_buf());
    }
}

/// What:
///     `impl ActorState` adds the gain-table fill and maintenance operations to the actor.
/// Why:
///     The actor is the only writer of the table,
///     so every fill,
///     record,
///     removal,
///     and clear runs on its thread.
impl ActorState {
    /// What:
    ///     `pub(super) fn set_startable_tracks(&mut self, current, page_anchor, visible)` updates the startable keys
    ///     and queues only newly needed priority lookups.
    /// Why:
    ///     The player names the current track,
    ///     the open page anchor,
    ///     and visible rows without copying a page of paths;
    ///     the actor resolves pages from its catalog and keeps prior progress on scrolls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableTracks(current, pageAnchor, visible) {
    ///   if (priorityCursor >= priorityPaths.length) { priorityPaths = []; priorityCursor = 0; }
    ///   const pageSlots = unique([pageSlotOf(current), pageSlotOf(pageAnchor)].filter(defined));
    ///   const keys = [keyOf(current), ...pageSlots.flatMap(scheduledPageKeys), ...visible.map(keyOf)];
    ///   queueCurrent(current); for (slot of pageSlots) scheduleNewPage(slot); for (p of visible) queueSearch(p);
    ///   this.gains.setStartableKeys(keys); startableReceived = true;
    /// }
    /// ```
    pub(super) fn set_startable_tracks(
        &mut self,
        current: Option<PathBuf>,
        page_anchor: Option<PathBuf>,
        visible: Vec<PathBuf>,
    ) {
        // What:     Count the path entries this compact message carried for the read-stat test.
        // Why:      A startable message must carry only the current track and visible rows, never a whole page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [cfg(test)] this.startablePathEntriesReceived += (current ? 1 : 0) + visible.length;
        // ```
        #[cfg(test)]
        {
            self.startable_path_entries_received +=
                u64::from(current.is_some()) + visible.len() as u64;
        }
        // What:     Drop a finished pending list so a new scroll starts with an empty queue.
        // Why:      No pending priority path remains after the cursor reached its end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (priorityCursor >= priorityPaths.length) { priorityPaths = []; priorityCursor = 0; }
        // ```
        if self.gain_fill.priority_cursor >= self.gain_fill.priority_paths.len() {
            self.gain_fill.priority_paths.clear();
            self.gain_fill.priority_cursor = 0;
        }
        let reader: GainsOfTracksReader = self.gains.reader();
        // What:     Resolve the playing page from the current track and the open page from its anchor path.
        // Why:      The played folder and open page may differ, and each catalog page is scheduled once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pageSlots = unique([pageSlotOf(current), pageSlotOf(pageAnchor)].filter(defined));
        // ```
        let mut page_slots: Vec<usize> = Vec::new();
        if let Some(path) = current.as_ref()
            && let Some((slot, _row)) = self.pages.row_of_path(path)
        {
            page_slots.push(slot);
        }
        // What:     The open page's slot, or `None` when no page anchor is listed.
        // Why:      The skip check below asks whether every visible row belongs to this page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const anchorSlot = pageAnchor ? rowOfPath(pageAnchor)?.[0] ?? null : null;
        // ```
        let anchor_slot: Option<usize> = page_anchor
            .as_ref()
            .and_then(|anchor| return self.pages.row_of_path(anchor))
            .map(|(slot, _row)| return slot);
        if let Some(slot) = anchor_slot
            && !page_slots.contains(&slot)
        {
            page_slots.push(slot);
        }
        // What:     True when every visible row lies on the open page the page keys already cover.
        // Why:      Such a scroll adds no key the built preference lacks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const visibleOnOpenPage = anchorSlot !== null
        //   && visible.every((path) => rowOfPath(path)?.[0] === anchorSlot);
        // ```
        let visible_on_open_page: bool = match anchor_slot {
            Some(slot) => visible.iter().all(|path| {
                return match self.pages.row_of_path(path) {
                    Some((row_slot, _row)) => row_slot == slot,
                    None => false,
                };
            }),
            None => false,
        };
        // What:     True when the last build already used this catalog, current track and page set,
        //           and every visible row is on that open page.
        // Why:      The preference is already right, so no key is hashed, collected, sorted or handed over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unchanged = preference !== null && preference.listingGeneration === pages.generation()
        //   && same(preference.current, current) && preference.anchorSlot === anchorSlot
        //   && same(preference.pageSlots, pageSlots) && visibleOnOpenPage;
        // ```
        let unchanged: bool = match self.gain_fill.startable_preference.as_ref() {
            Some(previous) => previous.listing_generation == self.pages.generation()
                && previous.current == current
                && previous.anchor_slot == anchor_slot
                && previous.page_slots == page_slots
                && visible_on_open_page,
            None => false,
        };
        // What:     Return without building anything when the preference already covers this message.
        // Why:      A scroll over the open page then costs a few catalog lookups and no page-sized sort.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unchanged) return;
        // ```
        if unchanged {
            return;
        }
        // What:     Count one rebuilt startable preference for the scroll test.
        // Why:      The test shows an unchanged scroll builds nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [test] this.startableKeysBuilt += 1;
        // ```
        #[cfg(test)]
        {
            self.startable_keys_built += 1;
        }
        // What:     Collect the keys of the current track and pages for the eviction rule.
        // Why:      The table's bound keeps every track named by these keys before the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keys: Uint8Array[] = [];
        // ```
        let mut keys: Vec<TrackGainKey> = Vec::new();
        if let Some(path) = current.as_ref() {
            let key: TrackGainKey = key_of_path(path);
            keys.push(key);
            queue_priority_if_missing(&mut self.gain_fill, &reader, path, key, true);
        }
        // What:     Schedule each new page once and reuse its cached keys on later messages.
        // Why:      A cached page is never looked up again by another scroll, and page key hashing runs once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const slot of pageSlots) { if (!scheduledPages.has(slot)) { compute and enqueue rows; } keys.push(...scheduledPages.get(slot)); }
        // ```
        // What:     Visit each page slot by copy so the slot list stays for the remembered preference. Tail loop.
        // Why:      The preference stores the same slots after the keys are built.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const slot of pageSlots) { ... }
        // ```
        for slot in page_slots.iter().copied() {
            if let Some(page_keys) = self.gain_fill.scheduled_pages.get(&slot) {
                keys.extend_from_slice(page_keys);
                continue;
            }
            let rows = &self.pages.page(slot).rows;
            let mut page_keys: Vec<TrackGainKey> = Vec::with_capacity(rows.len());
            for row in rows {
                page_keys.push(key_of_path(&row.path));
            }
            keys.extend_from_slice(&page_keys);
            for (row_index, row) in rows.iter().enumerate() {
                queue_priority_if_missing(
                    &mut self.gain_fill,
                    &reader,
                    &row.path,
                    page_keys[row_index],
                    false,
                );
            }
            self.gain_fill.scheduled_pages.insert(slot, page_keys);
        }
        // What:     Add only visible rows not already held or scheduled and include their keys.
        // Why:      A scroll adds lookups only for newly visible rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of visible) { const key = keyOf(path); keys.push(key); queuePriorityIfMissing(this.gainFill, reader, path, key, false); }
        // ```
        for path in &visible {
            let key: TrackGainKey = key_of_path(path);
            keys.push(key);
            queue_priority_if_missing(&mut self.gain_fill, &reader, path, key, false);
        }
        // What:     Hand the keys to the table writer and mark the startable order received.
        // Why:      At the bound the table keeps these entries first, and preload waits for a screen rather than a message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gains.setStartableKeys(keys); this.gainFill.startableReceived = true;
        // ```
        self.gains.set_startable_keys(&keys);
        self.gain_fill.startable_received = true;
        // What:     Clear the pending requeue because this message just queued the startable paths itself.
        // Why:      A rebuild replaces the remembered selection with the current one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startableRequeuePending = false;
        // ```
        self.gain_fill.startable_requeue_pending = false;
        // What:     Remember the catalog, current track, pages, visible rows and keys this preference was built from.
        // Why:      The next scroll that changes none of them builds nothing,
        //           and a later clear or raise can queue missing paths without another message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startablePreference = { listingGeneration: pages.generation(), current, anchorSlot, pageSlots, visible, startableKeys: keys };
        // ```
        self.gain_fill.startable_preference = Some(StartablePreference {
            listing_generation: self.pages.generation(),
            current: current.clone(),
            anchor_slot,
            page_slots,
            // What:     Keep the visible row paths the keys came from.
            // Why:      A requeue after a clear needs rows outside the scheduled pages as well.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // visible,
            // ```
            visible,
            // What:     Keep the same keys handed to the table writer.
            // Why:      Restoring the table's startable preference after a clear needs no page hashing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startableKeys: keys,
            // ```
            startable_keys: keys,
        });
    }

    /// What:
    ///     `pub(super) fn set_memory_cap(&mut self, cap, transient)` applies a new memory limit to the open cache
    ///     and the gain table:
    ///     a lower limit evicts at once and schedules no preload,
    ///     a higher limit preloads again and fills every track that fits,
    ///     and a change while locked is replayed at the unlock.
    /// Why:
    ///     The Settings page changes the limit while the app runs;
    ///     the cache library and the table must take it together in one actor turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMemoryCap(cap: number, transient: number): void {
    ///   const previous = this.memoryCap; this.memoryCap = cap;
    ///   this.library?.setCap(cap, transient);
    ///   this.gains.setBudget(split(cap).gainTable);
    ///   if (!this.unlocked) { this.clearGains(); if (cap > previous && startableReceived) pendingAfterUnlock = true; return; }
    ///   if (cap > previous) { if (startableReceived) preloadPending = true; rewindGainFillForRaise(); }
    /// }
    /// ```
    pub(super) fn set_memory_cap(
        &mut self,
        cap: usize,
        transient: usize,
    ) {
        // What:     Remember the previous cap and store the new one.
        // Why:      Whether the limit rose or fell decides whether a preload is due again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previous = this.memoryCap;
        // ```
        let previous: usize = self.memory_cap;
        self.memory_cap = cap;
        tracing::info!(previous, cap, transient, "applying the peak cache memory limit");
        // What:     Give the open library its new cap, if it exists.
        // Why:      A locked generation keeps the cap for its next opening; an open one evicts at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.library) {
        //   try { this.library.setCap(cap, transient); } catch (error) { console.warn(error); }
        // }
        // ```
        if let Some(library) = self.library.as_mut()
            && let Err(error) = library.set_cap(cap, transient)
        {
            tracing::warn!(
                %error,
                cap,
                transient,
                "a peak cache memory limit change could not save its unsaved records"
            );
        }
        // What:     Give the gain table its share of the new cap.
        // Why:      The table's entry bound follows the same split; lowering evicts non-startable entries first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gains.setBudget(split(cap).gainTable);
        // ```
        self.gains
            .set_budget(truepeak_core::cache_budget::split(cap).gain_table);
        // What:     Hold an empty table while the cache stays locked and remember what the unlock owes.
        // Why:      A locked cache has no records to preload,
        //           and a raise must still preload and walk after the unlock like an unlocked raise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) {
        //   this.clearGains();
        //   if (cap > previous && this.gainFill.startableReceived) this.gainFill.preloadPendingAfterUnlock = true;
        //   return;
        // }
        // ```
        if !self.unlocked {
            self.clear_gains();
            // What:     Remember that a raise while locked owes a preload at the unlock.
            // Why:      The locked cache cannot preload now, and the pending preload must not be dropped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cap > previous && this.gainFill.startableReceived) this.gainFill.preloadPendingAfterUnlock = true;
            // ```
            if cap > previous && self.gain_fill.startable_received {
                self.gain_fill.preload_pending_after_unlock = true;
            }
            return;
        }
        // What:     Ask for another idle preload and rebuild the fill order only when the limit rose.
        // Why:      A higher limit has room for the evicted records; a lower one evicts at once and starts no preload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cap > previous) { ... } else if (cap < previous) { ... }
        // ```
        if cap > previous {
            if self.gain_fill.startable_received {
                self.gain_fill.preload_pending = true;
            }
            // What:     Rewind the walk and arm the startable queue for the entries the lower limit evicted.
            // Why:      Everything that fits must be held again, startable tracks first, without re-looking-up held tracks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.rewindGainFillForRaise();
            // ```
            self.rewind_gain_fill_for_raise();
        }
        // What:     Keep the library walk marked done after a lower limit.
        // Why:      A lower limit cannot fit what the table already failed to fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // nothing to schedule when the limit fell
        // ```
    }

    /// What:
    ///     `pub(super) fn record_measured_gain(&mut self, path, gain)` stores one new measurement in the table.
    /// Why:
    ///     A fresh measurement replaces its entry as soon as the cache accepts it,
    ///     so the next start reads the new level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordMeasuredGain(path: string, gain: number): void { this.gains.record(keyOfPath(path), gain); }
    /// ```
    pub(super) fn record_measured_gain(
        &mut self,
        path: &Path,
        gain: f32,
    ) {
        // What:     Write the key and gain through the table's single-entry writer.
        // Why:      Recording by key replaces any earlier gain for the same track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gains.record(keyOfPath(path), gain);
        // ```
        self.gains.record(key_of_path(path), gain);
    }

    /// What:
    ///     `pub(super) fn forget_gain(&mut self, path)` drops one track's table entry.
    /// Why:
    ///     A file that was replaced or removed must miss the table instead of answering with a stale gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetGain(path: string): void { this.gains.remove(keyOfPath(path)); }
    /// ```
    pub(super) fn forget_gain(
        &mut self,
        path: &Path,
    ) {
        // What:     Remove the key from the table writer's snapshot.
        // Why:      The next read answers not-known for this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gains.remove(keyOfPath(path));
        // ```
        self.gains.remove(key_of_path(path));
    }

    /// What:
    ///     `pub(super) fn clear_gains(&mut self)` empties the table when the cache is locked or closed
    ///     and keeps the remembered startable ordering for the refill after the unlock.
    /// Why:
    ///     A locked cache leaves the table empty and never stores an "unmeasured" answer,
    ///     while the unlock still fills the tracks that can start next first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearGains(): void {
    ///   if (this.gains.entryCount() > 0) {
    ///     this.gains.clear();
    ///     if (this.gainFill.startablePreference) this.gains.setStartableKeys(this.gainFill.startablePreference.startableKeys);
    ///   }
    ///   this.gainFill.startableRequeuePending = this.gainFill.startablePreference !== null;
    ///   this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false;
    ///   this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
    /// }
    /// ```
    pub(super) fn clear_gains(&mut self) {
        // What:     Publish the empty snapshot only when something is stored.
        // Why:      A locked lookup repeats often and needs no pointer swap for an already empty table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gains.entryCount() > 0) this.gains.clear();
        // ```
        if self.gains.entry_count() > 0 {
            self.gains.clear();
            // What:     Restore the table's startable key list from the remembered preference.
            // Why:      Clearing the table dropped the list, and the eviction rule still prefers those keys.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.gainFill.startablePreference) this.gains.setStartableKeys(this.gainFill.startablePreference.startableKeys);
            // ```
            if let Some(preference) = self.gain_fill.startable_preference.as_ref() {
                self.gains.set_startable_keys(&preference.startable_keys);
            }
        }
        // What:     Remember whether missing startable paths must be queued again after the unlock.
        // Why:      The saved track and page rows can still start next, so the unlock queues them before the listing walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startableRequeuePending = this.gainFill.startablePreference !== null;
        // ```
        self.gain_fill.startable_requeue_pending =
            self.gain_fill.startable_preference.is_some();
        // What:     Rewind the rest-of-library cursor so the emptied table walks the catalog from its start.
        // Why:      The table was emptied, and the walk must reach every row once the cache answers again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false;
        // ```
        self.gain_fill.library_page = 0;
        self.gain_fill.library_row = 0;
        self.gain_fill.library_done = false;
        // What:     Clear the pending priority queue and its queued-key set for the emptied table.
        // Why:      Entries that were looked up before are missing again and must be queued anew.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
        // ```
        self.gain_fill.priority_paths.clear();
        self.gain_fill.priority_cursor = 0;
        self.gain_fill.priority_queued_keys.clear();
    }

    /// What:
    ///     `pub(super) fn mark_unlocked(&mut self)` applies the fill work a limit change owed while the cache was locked.
    /// Why:
    ///     The unlock is the first moment the store can preload again;
    ///     a limit raised while locked must still preload and walk as an unlocked raise does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// markUnlocked(): void {
    ///   if (this.gainFill.preloadPendingAfterUnlock) { this.gainFill.preloadPending = true; this.gainFill.preloadPendingAfterUnlock = false; }
    /// }
    /// ```
    pub(super) fn mark_unlocked(&mut self) {
        // What:     Turn a raise's deferred preload into an ordinary pending preload.
        // Why:      The unlocked actor's preload scheduling then runs it and the library walk after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.preloadPendingAfterUnlock) { this.gainFill.preloadPending = true; this.gainFill.preloadPendingAfterUnlock = false; }
        // ```
        if self.gain_fill.preload_pending_after_unlock {
            self.gain_fill.preload_pending = true;
            self.gain_fill.preload_pending_after_unlock = false;
        }
    }

    /// What:
    ///     `fn rewind_gain_fill_for_raise(&mut self)` restarts the walk and arms the startable requeue after a raised limit.
    /// Why:
    ///     The lower limit evicted gains and left the queued-key bookkeeping in place;
    ///     the raise replays the remembered startable tracks before the rest of the library and skips held ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rewindGainFillForRaise(): void {
    ///   this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false;
    ///   this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
    ///   const pref = this.gainFill.startablePreference;
    ///   if (pref) { this.gains.setStartableKeys(pref.startableKeys); this.gainFill.startableRequeuePending = true; }
    /// }
    /// ```
    fn rewind_gain_fill_for_raise(&mut self) {
        // What:     Rewind the rest-of-library cursor so the evicted rows are visited again.
        // Why:      The walk skipped rows already held and stopped when the lower table filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false;
        // ```
        self.gain_fill.library_page = 0;
        self.gain_fill.library_row = 0;
        self.gain_fill.library_done = false;
        // What:     Clear the priority queue and queued-key set so missing startable tracks can be queued again.
        // Why:      The queued keys belonged to the old table and stopped evicted tracks from being scheduled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
        // ```
        self.gain_fill.priority_paths.clear();
        self.gain_fill.priority_cursor = 0;
        self.gain_fill.priority_queued_keys.clear();
        // What:     Restore the table's startable keys and arm the requeue when a preference exists.
        // Why:      The request runs before the next fill slice, which then fills the startable tracks first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pref = this.gainFill.startablePreference;
        // if (pref) { this.gains.setStartableKeys(pref.startableKeys); this.gainFill.startableRequeuePending = true; }
        // ```
        let has_preference: bool = self.gain_fill.startable_preference.is_some();
        if let Some(preference) = self.gain_fill.startable_preference.as_ref() {
            self.gains.set_startable_keys(&preference.startable_keys);
        }
        self.gain_fill.startable_requeue_pending = has_preference;
    }

    /// What:
    ///     `fn requeue_startable_tracks(&mut self)` rebuilds the pending priority path list from the remembered preference.
    /// Why:
    ///     After a lock or a raised limit the page keys stay cached,
    ///     and only missing startable paths are queued in saved track,
    ///     page,
    ///     then visible order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requeueStartableTracks(): void {
    ///   this.gainFill.startableRequeuePending = false;
    ///   const pref = this.gainFill.startablePreference; if (!pref) return;
    ///   const current = pref.current; const pageSlots = pref.pageSlots.slice(); const visible = pref.visible.slice();
    ///   this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
    ///   const reader = this.gains.reader();
    ///   if (current) queuePriorityIfMissing(current, keyOf(current), true);
    ///   for (const slot of pageSlots) { const keys = cachedOrBuiltPageKeys(slot); rows(slot).forEach((row, i) => queuePriorityIfMissing(row.path, keys[i], false)); }
    ///   for (const path of visible) queuePriorityIfMissing(path, keyOf(path), false);
    /// }
    /// ```
    fn requeue_startable_tracks(&mut self) {
        // What:     Clear the pending flag so this requeue runs once.
        // Why:      The rebuilt queue is then drained by the ordinary priority fill slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startableRequeuePending = false;
        // ```
        self.gain_fill.startable_requeue_pending = false;
        // What:     Copy the remembered current path, page slots and visible rows before changing the fill state.
        // Why:      Walking the catalog and queueing paths borrow the fill state mutably.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pref = this.gainFill.startablePreference;
        // if (!pref) return;
        // const current = pref.current; const pageSlots = pref.pageSlots.slice(); const visible = pref.visible.slice();
        // ```
        let mut sources: Option<(Option<PathBuf>, Vec<usize>, Vec<PathBuf>)> =
            self.gain_fill.startable_preference.as_ref().map(|preference| {
                return (
                    preference.current.clone(),
                    preference.page_slots.clone(),
                    preference.visible.clone(),
                );
            });
        // What:     Take the copied sources, returning when no startable preference was ever built.
        // Why:      `let Some(...) else` is Rust's early exit for a missing optional value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!sources) return; const [current, pageSlots, visible] = sources;
        // ```
        let Some((current, page_slots, visible)) = sources.take() else {
            return;
        };
        let reader: GainsOfTracksReader = self.gains.reader();
        // What:     Start from an empty queue so the saved track takes the next lookup position.
        // Why:      The cleared table makes every missing startable track eligible again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
        // ```
        self.gain_fill.priority_paths.clear();
        self.gain_fill.priority_cursor = 0;
        self.gain_fill.priority_queued_keys.clear();
        // What:     Queue the current track at the front when its gain is missing.
        // Why:      The saved track is the first track that can start next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current) queuePriorityIfMissing(current, keyOf(current), true);
        // ```
        if let Some(path) = current.as_ref() {
            let key: TrackGainKey = key_of_path(path);
            queue_priority_if_missing(&mut self.gain_fill, &reader, path, key, true);
        }
        // What:     Queue every missing row of each remembered catalog page using its cached keys.
        // Why:      Cached page keys need no new hashing, and held rows are skipped by the missing check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const slot of pageSlots) { const keys = cachedOrBuiltPageKeys(slot); rows(slot).forEach((row, i) => queuePriorityIfMissing(row.path, keys[i], false)); }
        // ```
        for slot in page_slots {
            // What:     Read the cached page keys or derive them when no cache entry exists.
            // Why:      A catalog page listed before the preference kept its keys in the scheduled map.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const keys = cachedOrBuiltPageKeys(slot);
            // ```
            let page_keys: Vec<TrackGainKey> = match self.gain_fill.scheduled_pages.get(&slot) {
                Some(keys) => keys.clone(),
                None => {
                    let mut derived: Vec<TrackGainKey> = Vec::new();
                    for row in &self.pages.page(slot).rows {
                        derived.push(key_of_path(&row.path));
                    }
                    derived
                }
            };
            // What:     Visit each row of the page together with its cached key.
            // Why:      Missing rows of a previously scheduled page must be queued again after an eviction.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rows(slot).forEach((row, i) => queuePriorityIfMissing(row.path, keys[i], false));
            // ```
            let rows = &self.pages.page(slot).rows;
            for (row_index, row) in rows.iter().enumerate() {
                let key: TrackGainKey = page_keys
                    .get(row_index)
                    .copied()
                    .unwrap_or_else(|| return key_of_path(&row.path));
                queue_priority_if_missing(&mut self.gain_fill, &reader, &row.path, key, false);
            }
        }
        // What:     Queue each missing visible row after the remembered pages.
        // Why:      Visible rows outside the open page can start next too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of visible) queuePriorityIfMissing(path, keyOf(path), false);
        // ```
        for path in visible {
            let key: TrackGainKey = key_of_path(&path);
            queue_priority_if_missing(&mut self.gain_fill, &reader, &path, key, false);
        }
    }

    /// What:
    ///     `pub(super) fn record_lookup_decisions(&mut self, paths, decisions, cache_available)` mirrors one page
    ///     lookup's decisions into the table.
    /// Why:
    ///     The sweep's page lookups and visible-row lookups already read every page,
    ///     so recording their decisions fills the table without a second library read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordLookupDecisions(paths, decisions, cacheAvailable) {
    ///   if (!cacheAvailable) { this.clearGains(); return; }
    ///   const batch: [Uint8Array, number][] = [];
    ///   paths.forEach((path, i) => {
    ///     const decision = decisions[i];
    ///     if (decision) batch.push([keyOfPath(path), decision.gain]);
    ///     else this.forgetGain(path);
    ///   });
    ///   if (batch.length) this.gains.recordBatch(batch);
    /// }
    /// ```
    pub(super) fn record_lookup_decisions(
        &mut self,
        paths: &[PathBuf],
        decisions: &[Option<truepeak_core::Decision>],
        cache_available: bool,
    ) {
        // What:     Clear the whole table and stop when the cache is locked or closed.
        // Why:      An unavailable cache answers no decisions, and a locked cache must leave the table empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!cacheAvailable) { this.clearGains(); return; }
        // ```
        if !cache_available {
            self.clear_gains();
            return;
        }
        // What:     Collect the present decisions for one batch write and drop entries for paths with no decision.
        // Why:      A batch publishes one snapshot, and a missing decision after a successful lookup means the
        //           file changed or was never measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch: [Uint8Array, number][] = [];
        // ```
        let mut batch: Vec<(TrackGainKey, f32)> = Vec::new();
        for (index, path) in paths.iter().enumerate() {
            let decision: Option<truepeak_core::Decision> = decisions.get(index).copied().flatten();
            match decision {
                Some(found) => batch.push((key_of_path(path), found.gain)),
                None => self.gains.remove(key_of_path(path)),
            }
        }
        // What:     Publish every present decision in one batch write when there is one.
        // Why:      The sweep's page lookups fill many rows at once without one snapshot per row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (batch.length) this.gains.recordBatch(batch);
        // ```
        if !batch.is_empty() {
            self.gains.record_batch(&batch);
        }
    }

    /// What:
    ///     `pub(super) fn gain_fill_wants_work(&self) -> bool` reports whether an idle actor should run one fill
    ///     slice next.
    /// Why:
    ///     The actor loop asks this before parking so scheduled fill work runs between queued requests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainFillWantsWork(): boolean {
    ///   if (!this.unlocked || !this.library || !this.gainFill.startableReceived) return false;
    ///   if (this.gainFill.priorityCursor < this.gainFill.priorityPaths.length) return true;
    ///   return this.gainFill.preloadRan && !this.gainFill.libraryDone
    ///     && this.gains.entryCount() < this.gains.entryCapacity();
    /// }
    /// ```
    pub(super) fn gain_fill_wants_work(&self) -> bool {
        // What:     Keep the idle fill held while a test pauses read ahead to price page reads.
        // Why:      The hold exists only for the page-read tests; production never sets it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.pausedForTest) return false;
        // ```
        if self.gain_fill.paused_for_test {
            return false;
        }
        // What:     Wait for an unlocked library and a startable order from the player.
        // Why:      Nothing can be filled before the store opens and the player names its startable tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked || !this.library || !this.gainFill.startableReceived) return false;
        // ```
        if !self.unlocked || self.library.is_none() || !self.gain_fill.startable_received {
            return false;
        }
        // What:     Run one fill slice while a requeue of the startable tracks is owed.
        // Why:      After a clear or a raised limit the first slice rebuilds the startable queue before any lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.startableRequeuePending) return true;
        // ```
        if self.gain_fill.startable_requeue_pending {
            return true;
        }
        // What:     Run priority slices while any startable path waits, even when the table is full.
        // Why:      The design stops reading at the bound except for tracks that can start next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.priorityCursor < this.gainFill.priorityPaths.length) return true;
        // ```
        if self.gain_fill.priority_cursor < self.gain_fill.priority_paths.len() {
            return true;
        }
        // What:     Run rest-of-library slices only after preload and only while the table has room.
        // Why:      The rest is filled from preloaded records and stops once the table is full.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gainFill.preloadRan && !this.gainFill.libraryDone
        //   && this.gains.entryCount() < this.gains.entryCapacity();
        // ```
        return self.gain_fill.preload_ran
            && !self.gain_fill.library_done
            && self.gains.entry_count() < self.gains.entry_capacity();
    }

    /// What:
    ///     `pub(super) fn run_gain_fill_slice(&mut self)` looks up one bounded slice of paths and records their gains.
    /// Why:
    ///     Each actor turn answers priority tracks or the next library slice,
    ///     then returns to queued requests before the next slice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runGainFillSlice(): void {
    ///   if (this.gainFill.startableRequeuePending) this.requeueStartableTracks();
    ///   if (this.gainFill.priorityCursor < this.gainFill.priorityPaths.length) { /* take up to 64, lookupPage, advance */ return; }
    ///   /* take up to 64 missing catalog paths from the cursor, lookupPage, advance */
    /// }
    /// ```
    pub(super) fn run_gain_fill_slice(&mut self) {
        // What:     Rebuild the startable queue before the first slice after a clear or a raised limit.
        // Why:      The startable tracks must be filled before the listing walk, skipping the ones still held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.startableRequeuePending) this.requeueStartableTracks();
        // ```
        if self.gain_fill.startable_requeue_pending {
            self.requeue_startable_tracks();
        }
        // What:     Handle a priority slice while startable paths remain.
        // Why:      The saved track and the visible tracks get their entries before the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.priorityCursor < this.gainFill.priorityPaths.length) { ... return; }
        // ```
        if self.gain_fill.priority_cursor < self.gain_fill.priority_paths.len() {
            // What:     Copy the next bounded run of startable paths to look up.
            // Why:      The lookup borrows the actor mutably while the cursor advances afterwards.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = Math.min(this.gainFill.priorityCursor + 64, this.gainFill.priorityPaths.length);
            // const slice = this.gainFill.priorityPaths.slice(this.gainFill.priorityCursor, end);
            // ```
            let end: usize = (self.gain_fill.priority_cursor + GAIN_FILL_SLICE)
                .min(self.gain_fill.priority_paths.len());
            let slice: Vec<PathBuf> =
                self.gain_fill.priority_paths[self.gain_fill.priority_cursor..end].to_vec();
            // What:     Advance the priority cursor past this slice.
            // Why:      The next turn continues with the following startable paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.gainFill.priorityCursor = end;
            // ```
            self.gain_fill.priority_cursor = end;
            // What:     Drop the pending list once its last path was taken by this slice.
            // Why:      A later scroll starts a fresh pending list without replaying completed paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (priorityCursor >= priorityPaths.length) { priorityPaths = []; priorityCursor = 0; }
            // ```
            if self.gain_fill.priority_cursor >= self.gain_fill.priority_paths.len() {
                self.gain_fill.priority_paths.clear();
                self.gain_fill.priority_cursor = 0;
            }
            // What:     Count the paths this priority lookup visits for the actor read-stat test.
            // Why:      The tests assert a scroll adds only newly visible rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [cfg(test)] this.gainFillPathsLookedUp += slice.length;
            // ```
            #[cfg(test)]
            {
                self.gain_fill_paths_looked_up += slice.len() as u64;
            }
            // What:     Look up the slice as a non-screen page lookup, which records the decisions in the table.
            // Why:      One page-grouped lookup reads the cached records for the slice and fills their entries.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.lookupPage(slice, false);
            // ```
            let _ = self.lookup_page(&slice, false);
            return;
        }
        // What:     Stop the library fill once the table has reached its entry bound.
        // Why:      The design stops reading at the bound except for startable tracks, already handled above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gains.entryCount() >= this.gains.entryCapacity()) { this.gainFill.libraryDone = true; return; }
        // ```
        if self.gains.entry_count() >= self.gains.entry_capacity() {
            self.gain_fill.library_done = true;
            return;
        }
        // What:     Collect up to one slice of not-yet-stored catalog paths from the library cursor.
        // Why:      The rest of the library is read in slices from the records preload brought in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing: string[] = [];
        // ```
        let mut missing: Vec<PathBuf> = Vec::new();
        let reader = self.gains.reader();
        // What:     Count every catalog row read, held or not, so one slice stays bounded.
        // Why:      Counting only missing rows let a held table walk the whole library in one actor turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let visited = 0;
        // ```
        let mut visited: usize = 0;
        // What:     Walk the catalog from its saved cursor until one slice of rows was visited or the catalog ends.
        // Why:      Each turn advances past at most one slice and leaves the rest for later turns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (visited < 64 && !this.gainFill.libraryDone) { ... }
        // ```
        while visited < GAIN_FILL_SLICE && !self.gain_fill.library_done {
            // What:     Stop at the last page of the current catalog.
            // Why:      An empty catalog or a finished walk marks the rest-of-library fill done.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.gainFill.libraryPage >= this.pages.pageCount()) { this.gainFill.libraryDone = true; break; }
            // ```
            if self.gain_fill.library_page >= self.pages.page_count() {
                self.gain_fill.library_done = true;
                break;
            }
            // What:     Borrow the path at the cursor, or move to the next page when this page's rows ended.
            // Why:      The catalog stores rows per page and the cursor advances row by row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = this.pages.pathAt(this.gainFill.libraryPage, this.gainFill.libraryRow);
            // if (!path) { this.gainFill.libraryPage += 1; this.gainFill.libraryRow = 0; continue; }
            // ```
            let next_path: Option<PathBuf> = self
                .pages
                .path_at(self.gain_fill.library_page, self.gain_fill.library_row)
                .cloned();
            let Some(path) = next_path else {
                self.gain_fill.library_page += 1;
                self.gain_fill.library_row = 0;
                continue;
            };
            // What:     Advance the row cursor past this path and count the visited row.
            // Why:      The next turn reads the following row and the slice stays bounded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.gainFill.libraryRow += 1; visited += 1;
            // ```
            self.gain_fill.library_row += 1;
            visited += 1;
            #[cfg(test)]
            {
                self.gain_fill_rows_visited += 1;
            }
            // What:     Skip a path whose key already has an entry in the table.
            // Why:      A preloaded walk must not re-look-up tracks already filled by priority or earlier lookups.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (reader.gain(keyOfPath(path)) !== undefined) continue;
            // ```
            if reader.gain(key_of_path(&path)).is_some() {
                continue;
            }
            missing.push(path);
        }
        // What:     Look up the collected missing paths and let the lookup record their gains.
        // Why:      One page-grouped lookup per slice fills the table from the preloaded records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (missing.length > 0) this.lookupPage(missing, false);
        // ```
        if !missing.is_empty() {
            #[cfg(test)]
            {
                self.gain_fill_paths_looked_up += missing.len() as u64;
            }
            let _ = self.lookup_page(&missing, false);
        }
    }

    /// What:
    ///     `pub(super) fn preload_wants_work(&self) -> bool` reports whether the actor should preload the cache's
    ///     stat records on its next idle turn.
    /// Why:
    ///     The design calls `preload` at idle after the first screen and the startable gains are in,
    ///     and again after a save.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preloadWantsWork(): boolean {
    ///   return this.unlocked && this.library !== null && this.gainFill.startableReceived
    ///     && this.gainFill.firstScreenSeen && this.gainFill.preloadPending
    ///     && this.gainFill.priorityCursor >= this.gainFill.priorityPaths.length;
    /// }
    /// ```
    pub(super) fn preload_wants_work(&self) -> bool {
        // What:     Keep the idle preload held while a test pauses read ahead to price page reads.
        // Why:      The hold exists only for the page-read tests; production never sets it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.pausedForTest) return false;
        // ```
        if self.gain_fill.paused_for_test {
            return false;
        }
        // What:     Require an open store, a startable order, no owed requeue, a first screen, and a finished priority fill.
        // Why:      The design's idle preload follows those steps and must not delay them;
        //           an owed requeue runs the startable fill first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.unlocked && this.library !== null && this.gainFill.startableReceived
        //   && !this.gainFill.startableRequeuePending && this.gainFill.firstScreenSeen && this.gainFill.preloadPending
        //   && this.gainFill.priorityCursor >= this.gainFill.priorityPaths.length;
        // ```
        return self.unlocked
            && self.library.is_some()
            && self.gain_fill.startable_received
            && !self.gain_fill.startable_requeue_pending
            && self.gain_fill.first_screen_seen
            && (self.gain_fill.preload_pending || self.gain_fill.preload_pending_after_unlock)
            && self.gain_fill.priority_cursor >= self.gain_fill.priority_paths.len();
    }

    /// What:
    ///     `pub(super) fn run_gain_preload(&mut self)` runs one idle `Library::preload` slice and schedules the
    ///     rest-of-library fill once the preload ends.
    /// Why:
    ///     `Library::preload` reads at most one slice of the library's read size per call and says whether more
    ///     is left;
    ///     deciding from its outcome ends the preload on `AllHeld` or `BudgetFull`,
    ///     keeps asking one slice at a time on `MoreLeft`,
    ///     and stops on a locked cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runGainPreload(): void {
    ///   const result = this.library?.preload() ?? ok("locked");
    ///   if (result.error) { log; this.gainFill.preloadPending = false; return; }
    ///   if (result.value === "moreLeft") return; // preloadPending stays true
    ///   this.gainFill.preloadPending = false;
    ///   if (result.value === "locked") { this.gainFill.preloadRan = false; this.clearGains(); return; }
    ///   this.gainFill.preloadRan = true;
    /// }
    /// ```
    pub(super) fn run_gain_preload(&mut self) {
        // What:     Turn a deferred raise preload into an ordinary pending preload before calling the store.
        // Why:      A caller that unlocked the cache without the helper still runs the owed preload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.preloadPendingAfterUnlock) { this.gainFill.preloadPending = true; this.gainFill.preloadPendingAfterUnlock = false; }
        // ```
        if self.gain_fill.preload_pending_after_unlock {
            self.gain_fill.preload_pending = true;
            self.gain_fill.preload_pending_after_unlock = false;
        }
        // What:     Call the library's preload once and keep read errors separate from a locked cache.
        // Why:      A failed read must keep the held gains and retry only at the next save, not every idle turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.library?.preload() ?? ok(PreloadOutcome.Locked);
        // ```
        #[cfg(test)]
        let preload_result: std::io::Result<PreloadOutcome> = if self.preload_fails_for_test {
            self.preload_fails_for_test = false;
            Err(std::io::Error::other("test preload read failure"))
        } else {
            match self.library.as_mut() {
                Some(lib) => lib.preload(),
                None => Ok(PreloadOutcome::Locked),
            }
        };
        #[cfg(not(test))]
        let preload_result: std::io::Result<PreloadOutcome> = match self.library.as_mut() {
            Some(lib) => lib.preload(),
            None => Ok(PreloadOutcome::Locked),
        };
        let outcome: PreloadOutcome = match preload_result {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::warn!(
                    %error,
                    "peak cache preload failed; keeping held gains and retrying at the next save"
                );
                self.gain_fill.preload_pending = false;
                // What:     Drop any deferred raise preload that this failed call just consumed.
                // Why:      A read error retries only at the next save and must not leave the deferred flag set.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.gainFill.preloadPendingAfterUnlock = false;
                // ```
                self.gain_fill.preload_pending_after_unlock = false;
                return;
            }
        };
        tracing::debug!(?outcome, "peak cache preload slice ran for the gain table");
        // What:     Keep the preload pending on `MoreLeft` so the next idle turn asks for the next slice.
        // Why:      A bounded slice left records unread and the rest of the library waits for all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome === PreloadOutcome.MoreLeft) return;
        // ```
        if outcome == PreloadOutcome::MoreLeft {
            return;
        }
        // What:     End the pending preload once all records are held or the budget is full.
        // Why:      Both outcomes end the preload; the table's rest fill then runs from the records held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.preloadPending = false;
        // ```
        self.gain_fill.preload_pending = false;
        // What:     Stop with an empty table when the cache reports it is locked.
        // Why:      A locked cache has no records to fill from and never means "unmeasured".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome === PreloadOutcome.Locked) { this.gainFill.preloadRan = false; this.clearGains(); return; }
        // ```
        if outcome == PreloadOutcome::Locked {
            self.gain_fill.preload_ran = false;
            self.clear_gains();
            return;
        }
        // What:     Mark preload ended without restarting the rest-of-library cursor.
        // Why:      A later preload after a save keeps the walk's progress instead of walking the library again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.preloadRan = true;
        // ```
        self.gain_fill.preload_ran = true;
    }

    /// What:
    ///     `pub(super) fn request_gain_preload_after_save(&mut self)` marks another idle preload due after a save.
    /// Why:
    ///     The design calls preload again at idle after a save so newly saved records join the table's source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestGainPreloadAfterSave(): void { if (this.gainFill.startableReceived) { this.gainFill.preloadPending = true; } }
    /// ```
    pub(super) fn request_gain_preload_after_save(&mut self) {
        // What:     Request the preload only when the player already named startable tracks.
        // Why:      Without them the idle preload order has not begun and tests of the bare actor stay unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainFill.startableReceived) { this.gainFill.preloadPending = true; }
        // ```
        if self.gain_fill.startable_received {
            self.gain_fill.preload_pending = true;
        }
    }

    /// What:
    ///     `pub(super) fn set_gain_fill_paused_for_test(&mut self, paused)` holds or releases the idle gain fill and preload.
    /// Why:
    ///     The page-read tests price one lookup at a time and need no background slice warming the cache beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setGainFillPausedForTest(paused: boolean): void { this.gainFill.pausedForTest = paused; }
    /// ```
    #[cfg(test)]
    pub(super) fn set_gain_fill_paused_for_test(
        &mut self,
        paused: bool,
    ) {
        // What:     Store the test hold flag.
        // Why:      The scheduling questions check it before returning any idle fill or preload work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.pausedForTest = paused;
        // ```
        self.gain_fill.paused_for_test = paused;
    }

    /// What:
    ///     `pub(super) fn fail_next_preload_for_test(&mut self)` makes the next preload report a read error.
    /// Why:
    ///     The error path must be exercised without damaging the seeded cache files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failNextPreloadForTest(): void { this.preloadFailsForTest = true; }
    /// ```
    #[cfg(test)]
    pub(super) fn fail_next_preload_for_test(&mut self) {
        // What:     Set the one-shot failure flag for the next preload call.
        // Why:      The test then checks held gains stay while the preload retries only after a save.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.preloadFailsForTest = true;
        // ```
        self.preload_fails_for_test = true;
    }

    /// What:
    ///     `pub(super) fn reset_library_fill_for_new_listing(&mut self)` restarts the rest-of-library cursor when a
    ///     new folder listing clears the page catalog.
    /// Why:
    ///     Catalog page slots and rows belong to one listing,
    ///     so an old cursor cannot walk the new rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resetLibraryFillForNewListing(): void { this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false; }
    /// ```
    pub(super) fn reset_library_fill_for_new_listing(&mut self) {
        // What:     Rewind the library cursor and clear the done flag for the new catalog or cleared table.
        // Why:      The new listing's pages, or a table emptied while locked, are filled from their start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.libraryPage = 0; this.gainFill.libraryRow = 0; this.gainFill.libraryDone = false;
        // ```
        self.gain_fill.library_page = 0;
        self.gain_fill.library_row = 0;
        self.gain_fill.library_done = false;
        // What:     Clear any owed startable requeue for the old catalog.
        // Why:      The preference is forgotten below, so the old requeue must not run for the new catalog.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startableRequeuePending = false;
        // ```
        self.gain_fill.startable_requeue_pending = false;
        // What:     Forget scheduled page slots and pending priority work for the old catalog or cleared table.
        // Why:      Cached page keys and queued paths belong to the cleared catalog and table state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.scheduledPages.clear(); this.gainFill.priorityPaths = []; this.gainFill.priorityCursor = 0; this.gainFill.priorityQueuedKeys.clear();
        // ```
        self.gain_fill.scheduled_pages.clear();
        self.gain_fill.priority_paths.clear();
        self.gain_fill.priority_cursor = 0;
        self.gain_fill.priority_queued_keys.clear();
        // What:     Forget the built preference because its catalog pages or table entries are gone.
        // Why:      The next startable message must rebuild the full key list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainFill.startablePreference = null;
        // ```
        self.gain_fill.startable_preference = None;
    }
}

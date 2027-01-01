//! Fill state,
//! startable ordering,
//! and memory-cap handling of the peak-cache actor's in-memory gain table.
//!
//! What:
//! The actor's fill-order state:
//! the saved track,
//! the folder being played,
//! the open page,
//! visible search results,
//! and the rest-of-library cursor,
//! plus the startable preference and key derivation that select those tracks,
//! and the memory-cap changes that reset or requeue the fill.
//! Why:
//! a track start must read its saved gain from memory without waiting for the cache actor,
//! and the actor fills from the same page lookups the sweep already makes without a second library read.
//! Table recording,
//! preloading,
//! and bounded fill slices live in `actor_gains.rs`.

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

/// Import the shared gain-table reader,
/// key type,
/// and key derivation.
use truepeak_core::{
    GainsOfTracksReader,
    TrackGainKey,
    track_gain_key_from_bytes,
};

/// Import the actor state these gain-table operations extend.
use super::actor::ActorState;
/// Import the row-pair helper that returns a catalog page slot.
use super::actor_pages::first_slot_of_pair;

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
///     `fn copied_startable_sources(preference: &StartablePreference)` clones the remembered current track,
///     page slots and visible rows for one requeue.
/// Why:
///     a named function replaces the closure that copied these fields before the fill state is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiedStartableSources = (preference: StartablePreference) =>
///   [preference.current, [...preference.pageSlots], [...preference.visible]];
/// ```
pub(super) fn copied_startable_sources(
    preference: &StartablePreference
) -> (Option<PathBuf>, Vec<usize>, Vec<PathBuf>) {
    // What:     Clone the current path, page slots and visible rows from the remembered preference. Tail expression.
    // Why:      The requeue walks the catalog and clears the fill state, so it owns its copies first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [preference.current, [...preference.pageSlots], [...preference.visible]];
    // ```
    return (
        preference.current.clone(),
        preference.page_slots.clone(),
        preference.visible.clone(),
    );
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
///     skipping held and already scheduled paths keeps added lookups to newly visible rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queuePriorityIfMissing(gainFill, reader, path, key, front) {
///   if (reader.gain(key) !== undefined || !gainFill.priorityQueuedKeys.add(key)) return;
///   if (front) gainFill.priorityPaths.splice(gainFill.priorityCursor, 0, path); else gainFill.priorityPaths.push(path);
/// }
/// ```
pub(super) fn queue_priority_if_missing(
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
        let anchor_slot: Option<usize> = if let Some(anchor) = page_anchor.as_ref() {
            self.pages.row_of_path(anchor).map(first_slot_of_pair)
        } else {
            None
        };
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
            Some(slot) => {
                let mut all_on_page: bool = true;
                for path in &visible {
                    let on_page: bool = match self.pages.row_of_path(path) {
                        Some((row_slot, _row)) => row_slot == slot,
                        None => false,
                    };
                    if !on_page {
                        all_on_page = false;
                        break;
                    }
                }
                all_on_page
            }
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
            Some(previous) => {
                previous.listing_generation == self.pages.generation()
                    && previous.current == current
                    && previous.anchor_slot == anchor_slot
                    && previous.page_slots == page_slots
                    && visible_on_open_page
            }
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
        tracing::info!(
            previous,
            cap,
            transient,
            "applying the peak cache memory limit"
        );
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
}
